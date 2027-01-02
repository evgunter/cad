//! Certified-conservative boxes for candidate generation (M5 PR 8,
//! C10) and its siblings.
//!
//! **The contract, in one sentence: every box this module returns
//! contains the entity's whole locus, or is the poison box.** A box
//! that is not a superset silently loses whatever its door would
//! otherwise have examined; a poison box overlaps everything, which
//! is the honest answer when no cheap superset is known. No Q1
//! predicate runs on a box; classification is untouched (`reduce`
//! module docs).
//!
//! **Every box is a method on the entity's cover** ([`face_cover`],
//! [`edge_cover`]): its world box bracketed by [`Cover::aabb`], the one
//! place the bracket is taken, so a description whose coordinates are
//! brackets is enclosed by the cover's own arithmetic at that scalar.
//! So the sentence above may be cited plainly — `separation`'s door
//! does, and it is the one where a box-level non-overlap is a GRANT.
//!
//! **A box is a SUPERSET, so overlap between two of them is a MAY,
//! not a DOES.** Every door that reads non-overlap as a certificate
//! is entitled to it; no door may read overlap as evidence that two
//! loci meet. The boolean operand gate states that in its refusal
//! text, because it is the door where a reader is most likely to
//! believe otherwise.
//!
//! # Which way LOOSENESS runs is the door's property, not the box's
//!
//! A box bigger than it needs to be is free only where the box
//! PRUNES. At some doors that read a box from here, box NON-overlap is
//! the answer being sought, so a bigger box is a REFUSAL; at others it
//! is more exact work AND can be a refusal; and where a cover sizes a
//! lever, a bigger one lengthens the lever, which can only refuse more:
//!
//! - `boolean::reduce`'s C10 tree PRUNES. Loose costs a candidate
//!   pair's worth of exact work and can never change a verdict; a
//!   curved candidate the narrow phase parts is pruned behind it.
//! - `census`'s pre-filter (`census::Trees`) PRUNES on the same
//!   terms: the at-rest sweeps examine the C10 tree's candidates over
//!   these boxes, and a loose box only admits more pairs to the exact
//!   sweeps. The backstop's two classes — its reach boxes over
//!   `face_reach` and its instance extents — read the same direction
//!   through the same door (`census::Candidates::class`); they are
//!   built from `face_reach`, not from these constructors, so no
//!   reader marker stands at them. Pass 2′'s curved-edge class
//!   (`census::Trees::curved`: [`edge_box`] of each curved edge, a
//!   spline's control hull) reads the same direction: a loose box
//!   admits a vertex to `census::curved::may_rest_on`, whose walk passes
//!   a vertex every piece clears with no decision pushed. It costs that
//!   walk, and a refusal only where the walk runs past its budget, which
//!   reads the vertex as one that may rest on the span and hands it to
//!   the reading. `census::collinear_overlaps`, the edge-edge pass's
//!   candidates lifted out for ∖'s reading of coincident edges, boxes
//!   the line edges the same way ([`edge_box`]): a loose box hands the
//!   parallel screen and the overlap more pairs, which they part.
//!   Its every-face class (`census::Trees::every_face`, [`face_box`] of
//!   each face) reads the same direction for the same-solid tangent-line
//!   pass: a loose box hands that reading a pair whose carriers it parts.
//! - `validate`'s check 9 (`ring_pairs`) PRUNES the same way: two
//!   rings of one face whose hulled edge boxes clear are never handed
//!   to the contact arms, and whether two rings meet is decided by those
//!   arms through `Decide`. A bigger box costs a pair the exact arms,
//!   never an answer.
//! - `boolean::reduce`'s operand GATE grants on non-overlap: an
//!   unsupported-kind face whose box clears the other operand cannot
//!   enter a pair, so the operation runs. A bigger box refuses an
//!   operation whose faces never meet, unless the narrow phase behind
//!   the overlap (`separating`, reaches along directions that
//!   turn with the operands) parts the pair.
//! - the glue door (`boolean::glue`) only PRUNES: a face pair whose
//!   boxes clear is never asked. Whether two faces lie on one carrier is
//!   decided by the carrier ladder, and whether two that do meet each other
//!   by `census::one_carrier`, both through `Decide`. So a bigger box costs
//!   exact work there and decides nothing.
//! - `separation` GRANTS on non-overlap — `Ok(())` IS the
//!   disjointness certificate — so a bigger box refuses a placement
//!   pair that is genuinely separated.
//! - `boolean::ops`'s sphere-extent fallback refuses typed unless the
//!   ball's certified extent CLEARS the face's box (the same
//!   `FaceRow`'s), so a bigger box
//!   turns a separated sphere × approximated-face pair into
//!   `CurvedBooleanUnsupported`, and a plane face's boundary-edge box
//!   met by a section circle's box ([`circle_box`], the circle's own
//!   extent) into `FallbackExtentUnsupported` unless the narrow phase
//!   parts the edge and the circle.
//! - `boolean::ops`'s section certificate (`walk_pairs` over the boxes
//!   the operands hold, read by `section_pairs` on both
//!   paths and by `sphere_faces_apart`, the sphere-extent fallback's
//!   reading of a crossing sphere pair's faces) EXAMINES every pair
//!   whose two face boxes overlap and the narrow phase does not part,
//!   and builds from the overlap the pair's reach, which pivots and levers
//!   its angular margins (`section_cert`'s module docs). A bigger box
//!   sends a separated pair through the exact classification, which
//!   certifies it apart; and it widens the reach, which lengthens the
//!   lever, so a nearly parallel pair decides its tilt `Zero` less
//!   readily — onto the exact tilted arm where there is one, and into
//!   a REFUSAL on reach where there is not (a torus pair with a
//!   near-parallel wall). A parallel reading that survives a bigger box
//!   is bounded by the band over a region at least as large as the
//!   section's. A box TIGHTER than its face is the unsound direction:
//!   its reach could miss the section.
//! - `census`'s arm 2 clears an instance pair at its gate on a
//!   definitely negative margin against a CONTAINING box and sends
//!   every other pair to the material test, so over-width would cost
//!   a genuinely-outside instance a point-in-solid probe of its
//!   vertices. On planar-only pairs the reach box IS the vertex hull,
//!   so the cost is not reached there; a reach box a curved face
//!   inflates reaches it once arm 1 has proved that face's pairs apart
//!   (a box, direction or depth gap), and costs probes, never a wrong
//!   clear (`bool4r1_probes::probe_d`).
//! - `census::depth_gap`, arm 1's clear on a gap in depth, GRANTS: it
//!   reads each face's cover's range about an axis, a centre or a circle
//!   or off a cone's line ([`face_cover`]), and its boundary's
//!   ([`boundary_cover`](crate::cover::boundary_cover)) where a
//!   plane face's least lies on it. A cover that holds more than its
//!   face can only raise a face's greatest depth and lower its least,
//!   so a looser reading REFUSES a pair that is apart and can never
//!   clear one that meets. A cover that holds LESS than its face is the
//!   unsound direction: it could clear a pair that meets.
//! - `census::in_plane`, arm 1's clear in a plane, GRANTS: it reads an
//!   edge's carrier only to tell a straight edge, whose ends decide
//!   which side of a plane it lies on, from any other, whose cover's
//!   support must lie definitely off the plane. A looser read (a line
//!   read as curved) only asks more of the edge and REFUSES a pair that
//!   is apart; a chord named for a curved carrier is the unsound
//!   direction, reading a curve by its ends.
//! - `pieces`'s screen (`pieces::Screen`, its face boxes built by the
//!   boolean's exit in `boolean/ops.rs` and passed in) PRUNES: two
//!   shells of one result whose hulled boxes clear are never probed
//!   against each other, and where each shell stands is decided by the
//!   point-in-solid walk through `Decide`. A bigger box costs a probe
//!   (and a recorded verdict), never an answer.
//! - `boolean::carrier_touch`'s ball reading (`edge_clear_of_ball`)
//!   PRUNES: an edge whose box clears a touch's ball is clear of it,
//!   and any other is decided on a lower bound on its distance through
//!   `Decide`. A bigger box costs that bound, never an answer — except
//!   for an edge with no bound (a spline or a spiric), which is not
//!   clear, so there a bigger box REFUSES a touch the edge stays clear
//!   of: the crossing layer keeps its typed door.
//! - the held-pierce read (`vtxfac::faces_holding_pierce`, its curved
//!   faces' boxes built in `boolean/mod.rs`) PRUNES: a curved face whose
//!   box clears a pierce point is not asked whether it holds it, and any
//!   other is decided on its carrier's residual and its trim through
//!   `Decide`. A bigger box costs that read, never an answer — except
//!   for a face on the point's carrier whose trim the chart door cannot
//!   read, which is not cleared, so there a bigger box REFUSES
//!   (`HeldPierceUnbuilt`) a point the face stays clear of.
//! - `shell`'s wall-clearance gate (`footprints_may_overlap`, over each
//!   planar face's footprint from its edges' covers, [`edge_cover_linked`](crate::cover::edge_cover_linked))
//!   GRANTS on non-overlap: two faces whose grown footprints clear are
//!   never read for clearance, so a bigger footprint sends a pair that
//!   clears to the wall reading, which REFUSES (`WallClearance`) a pair
//!   whose planes stand closer than twice the offset with material
//!   between them. A footprint TIGHTER than its face is the unsound
//!   direction: it could pass walls that cross.
//! - the same gate's reading of air (`lies_outside`, a face's reach along
//!   the other's normal from the same covers) GRANTS: a face wholly outside
//!   the other's plane has no material between, and the pair is passed. A
//!   bigger reach leaves the pair to refuse as material. A reach TIGHTER
//!   than the face is the unsound direction: it could take material for air.
//! - `shell`'s moved walls (`moved_walls`, each wall's box from its
//!   edges' covers, [`edge_cover_linked`](crate::cover::edge_cover_linked)) PRUNE: two walls whose boxes
//!   are apart are never read for a crossing, and whether two walls
//!   overlap is decided along their shared line through `Decide`. A
//!   bigger box costs that reading and lengthens the extent lever it
//!   reads transversality on, so it is more exact work, never a crossing
//!   claimed on box overlap.
//! - `containment`'s loop extent (`extent_from`, each edge's
//!   [`edge_cover`] folded into a ball about the point) sizes the lever
//!   the point-in-loop decisions are read on: a bigger cover lengthens
//!   it, so a decision lands in band more readily and the walk REFUSES
//!   more, never a wrong side. A cover TIGHTER than its edge is the
//!   unsound direction: the lever could under-state a reading's reach.
//! - `ruled_region`'s reach bound (`reach_bound`, each boundary
//!   edge's [`edge_cover`]) sizes the lever of a ruled face's crossings
//!   in the same direction: a bigger cover lengthens it and can only
//!   REFUSE more, never place a crossing wrongly.
//! - `boolean::arcs`'s arcs along a tangent (`arcs_along`, each circle
//!   edge's [`edge_cover_linked`](crate::cover::edge_cover_linked) read
//!   as its farthest distance from the vertex) sizes the lever its
//!   tangent's tilt is read over, a two-sided row: a bigger cover reads
//!   a tilt as more, so it **rules out** an arc the band holds along the
//!   tangent; a cover TIGHTER than the arc is the unsound direction, which
//!   reads a departing arc as along it.
//! - the face reaches (`crate::cover::face_reach_from`,
//!   `face_range_along`, `axial_range`, `cone_region_reach`, each a
//!   read of [`face_cover`]) size the levers the split's sector rows,
//!   the section table's plane×cylinder and plane×torus arms, the
//!   split's plane×cone arm, the germ frame, the link fan and the ray's
//!   skip questions
//!   (`solid_contain::selection_ball`) are read on: a bigger cover
//!   lengthens each, so a reading lands in band more readily and
//!   REFUSES more. On a two-sided served row (the
//!   plane×cylinder rulings) a lever past the face's own reach can
//!   serve a class the band cannot tell from its neighbour
//!   (`geom_brep::Reach`'s module docs); the cover is the face's reach
//!   there to its constructions' looseness, as its boundary edges'
//!   covers are. A cover TIGHTER than its face is the unsound direction.
//! - the carrier doors' face ball (`face_balls::face_ball`, the ball
//!   of [`face_cover`]) sizes the consumed extent their tilts are
//!   levered over: a bigger ball REFUSES more, and a face with no cover
//!   refuses its pair (`PairUnread::Extent`). Two splines' nets are
//!   compared whole, over no ball.
//! - the tangent witness's span (`touch_at_rest::witness_span`, each face's
//!   cover's range along the line) bounds the overlap the glue door and
//!   the at-rest confirm read the line over: a bigger range admits a
//!   pair to the exact line reading (more exact work), and lengthens
//!   the span the witness is metered over, which can only refuse more.
//! - `chart_region`'s carrier gates (`pair_cover`) read each face's
//!   cover along the planes' normals and the cylinders' axes: a bigger
//!   cover lengthens the margin and the transfer lever, so the pair
//!   declines (`CarrierTilt`) or escalates more, never accepts a pair
//!   whose carriers part on its region.
//! - `session_box` reads a body two ways. From outside, each face's
//!   region bounded by its carrier and boundary alone
//!   (`face_cover_unproven`), and where that reaches past the box each
//!   face's own [`face_cover`], met toward each face of the box it reaches
//!   past with the face's support that way (`face_reach_along`): a looser
//!   cover refuses a body that lies
//!   in the box, and only as a limit (`SessionBoxUnshown`). A cover or
//!   support that held less than its face would admit a body past the
//!   box, since stage 2 admits on the lesser of the two: that is why the
//!   torus window reads which side of its loop the face is on, and gives
//!   a clockwise face, the complement, no rectangle
//!   (`crate::cover`'s `is_bounded_side`). From inside, points known to lie on the body: each
//!   edge's [`edge_cover`] read along the world axes (`Cover::box_in`)
//!   from below through `geom_brep::edge_coordinate_along_below`, which
//!   reads NO looseness (on a line the cover's box is its segment's, at
//!   its ends, and on a circle arc its support along each axis is the
//!   arc's own extreme, each hulled only with the edge's own end
//!   vertices; on any other carrier, and on an edge with no cover, the
//!   edge's own sampled points), and each face's extremes placed on it
//!   (`face_extreme_points`). So the box refuses as past it
//!   (`OutsideSessionBox`) only on a true lower bound of the body's
//!   largest `|coordinate|`
//!   (`line_and_arc_edges_in_the_box_read_their_exact_reach`, sweep). A
//!   line or arc arm made looser than exact would be the unsound
//!   direction: it could refuse a body that lies in the box as past it.
//!
//! So nothing here may say "loose is free" about a BOX. It is a claim
//! about a door, and the door has to be named. The doors are not
//! recited here: a reader of a public door of this module or of
//! [`crate::cover`] says at its own site what a region looser than the
//! entity does there, `// cover-reader: DIRECTION — ARGUMENT`. It
//! `prunes` (costs work, never an answer), `refuses` (more, and never
//! grants wrongly), `examines` (sends more to an exact reading) or is
//! `two-sided` (either way is another answer); at a `namesake` the name
//! is another item's. No gate asks for the comment: a new reader's is
//! looked for in review. **The direction is recited, not computed**
//! (`S234`).
//!
//! [`sweep_pad`] is the band's own tolerance, sized so the padding can
//! never lose an accepted pair at the sweep's door (its derivation
//! below). It charges no float rounding: the covers compute as
//! `[simple.conditioned]` computes every value.
//!
//! **The region an entity occupies is its cover** (DESIGN
//! `[one-way.places]`): an edge's is [`edge_cover`], whose one kind
//! match is `geom`'s `Curve3::cover_over`, and a face's is
//! [`face_cover`], its carrier's cover (`geom`'s `Surface::cover`, the
//! carrier kind match) met with the trim constraints its one arm per
//! kind proves. Every bound a door reads is a method on one of them:
//! [`face_box`] and [`edge_box`] the bracketed world box (both read
//! through [`cover_box`], as is a held cover's box), the census
//! its box in a frame (`Cover::box_in`), the narrow phase its support
//! along a direction. Where an entity has no cover, a pruning door
//! takes the poison box, which overlaps everything, and a granting door
//! refuses.
//!
//! An allowlisted [`geom_core::Bounds`] seam (ratified 2026-07-29 —
//! see geom-core `real.rs`, Bounds scope rule; the C10 tree is the
//! subdivision driver): coordinates enter as `[lo(), hi()]` brackets,
//! and poison flows to the poison box, which each door reads in its
//! own fail-loud direction — never prunes at the sweep, refuses at
//! the other three.

use bvh::Aabb;
use geom::cover::Cover;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Band, Bounds, Decide, Point3};

use crate::body::Body;
use crate::cover::{edge_cover, face_cover};
use crate::entity::{EdgeKey, FaceKey};

/// The sweep's box pad in meters — what candidate generation must add
/// so pruning can never lose an accepted pair. Derivation (each term
/// against the sweep's accept conditions in `reduce`):
///
/// - an event point classifies ON the face plane / boundary only
///   within `band.zero()` (`VertexFaceRead`, `contfp`'s
///   `bool_contact_*` sites) — one `zero` for the point-to-face gap;
/// - vertices sit on their carriers only up to attachment-time
///   certification (`Certificate::max_residual` and `limb_sup` ≤ ε, the same run
///   tolerance the linear band's `zero` is built from) — one more
///   `zero` per side for vertex-extent honesty;
/// - `band.escalate()` on top keeps a point the band leaves undecided
///   near a face, which a later read escalates, inside candidate range.
///
/// Each term is a geometric tolerance of the run's band; none charges
/// float rounding (`[simple.conditioned]`).
///
/// **For proposing pairs, and not for showing two things apart.** A new test of
/// whether two faces are apart takes off what the faces themselves can be off by
/// ([`crate::census::face_own_error`]) and not this pad, which makes it refuse
/// two that are clear (`docs/DESIGN.md`, `[verdicts.apart]`).
///
/// The sum is deliberately generous, and what that buys differs by
/// door (module docs). At the sweep's it only admits more candidate
/// pairs and never changes an answer (the differential suite pins
/// that). At `Separation`'s and at `boolean::ops`'s fallback it can
/// only make a certificate harder to obtain, never wrongly grant one
/// — the same direction, but a cost rather than a free one. The depth
/// gap (`census::depth_gap`) takes it off each face of the clearance engine's
/// root reading too
/// (`clearance`'s `parted_in_depth`, so the embedding certificate):
/// there a smaller pad parts faces a larger one would not.
pub(crate) fn sweep_pad(band: Band) -> f64 {
    sweep_pad_width(band).get()
}

/// [`sweep_pad`] as the width a scalar enters it by.
pub(crate) fn sweep_pad_width(band: Band) -> geom_core::BandWidth {
    band.escalate_width() + band.zero_width().times(geom_core::lit!(2.0))
}

/// The face's padded box: its cover's bracketed world box
/// ([`face_cover`], [`cover_box`]), or the poison box where it has no
/// cover, which every door reads in its own fail-loud direction.
///
/// # Panics
///
/// As [`face_cover`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a box builder, its cover's bracketed
// box
pub(crate) fn face_box<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    pad: f64,
    band: Band,
) -> Aabb {
    cover_box(&face_cover(body, face, band), pad)
}

/// **A held cover's padded box, the one home of the PRUNING
/// direction**: its bracketed world box ([`Cover::aabb`]), or the poison
/// box where the cover is refused, whatever the refusal. A face's, an
/// edge's and a section circle's box each read it off the cover they
/// hold.
///
/// A GRANTING reader refuses where there is no cover instead of
/// poisoning, and then refuses the box by its own test, so it reads
/// [`Cover::aabb`], the one home of a cover's box, directly rather than
/// through this door.
// sole-bounds: payload — a held cover's padded box, the one home `face_box`, `edge_box`,
// `circle_box` and the callers holding a face's cover read: its bracketed world box
// (`Cover::aabb`), or the poison box where there is no cover, and stop
pub(crate) fn cover_box<T: Bounds, E>(cover: &Result<Cover<T>, E>, pad: f64) -> Aabb {
    cover
        .as_ref()
        .map_or_else(|_| Aabb::poison(), |c| c.aabb(pad))
}

/// The padded box of a full circle ([`crate::separating::Circle`]): its
/// cover's ([`Cover::arc`] over the whole turn), so coordinate `i`
/// reaches `radius·√(u_i² + v_i²)` from the centre, the circle's own
/// extent, which turns with it. The poison box where a datum is not a
/// finite number.
// sole-bounds: payload — the extent scan's section-circle box: its cover's box (`cover_box`), and
// stop
pub(crate) fn circle_box<T: Bounds>(circle: &crate::separating::Circle<T>, pad: f64) -> Aabb {
    cover_box(&circle.cover().ok_or(()), pad)
}

/// The box of the ball about `c` of radius `r`, from their enclosures,
/// padded by `pad`.
// sole-bounds: payload — a ball's box, for the extent scan and the crossing layer's touch reading:
// a centre's and a radius's brackets into an f64 `bvh::Aabb`, padded, and stop
pub(crate) fn centred_box<T: Bounds>(c: Point3<T>, r: T, pad: f64) -> Aabb {
    let r = certified_hi(r);
    Aabb {
        min_x: certified_lo(c.x) - r,
        min_y: certified_lo(c.y) - r,
        min_z: certified_lo(c.z) - r,
        max_x: certified_hi(c.x) + r,
        max_y: certified_hi(c.y) + r,
        max_z: certified_hi(c.z) + r,
    }
    .padded(pad)
}

/// The edge's box, padded: its cover's bracketed world box
/// ([`edge_cover`], [`cover_box`]), or the poison box where it has no
/// cover.
///
/// # Panics
///
/// Where `edge`, which the caller read out of `body`, its curve or a
/// record on the way to its ends does not resolve (D2 row 4): a torn
/// curve is not an uncertified one. The bodies are at rest (the census,
/// the separation and the operand gate) or the reduction's working
/// copies, whose links hold by [`crate::live::OPERATORS_KEEP_LINKS`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a box builder, its cover's bracketed
// box
pub(crate) fn edge_box<T: Decide + Bounds>(body: &Body<T>, edge: EdgeKey, pad: f64) -> Aabb {
    cover_box(&edge_cover(body, edge), pad)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod tests {
    //! **Two contracts, and they need opposite assertions.**
    //!
    //! The **locus** rows sample the face's true locus and assert the
    //! box contains every sample. The spans are swept rather than
    //! chosen, so a rule that drops part of the bulge reds and not
    //! only one that drops all of it, and no single fixture can be
    //! the reason a row passes.
    //!
    //! **That family degrades in ONE direction only, and saying
    //! otherwise is the thing S66 exists to refute.** `holds(&b, p)`
    //! is satisfied by any bigger box, so a `face_box` returning
    //! `[-1e300, 1e300]` on every arm that has one passes every locus
    //! row here — and passes the whole `topo` lib suite. Over-width
    //! is not slower work at three of this module's four doors
    //! (module docs); it is a refusal, and therefore an answer. A
    //! suite of locus rows is **not** an adequate guard for this
    //! module, and a reader who leaves this header believing it is
    //! has been told the wrong thing.
    //!
    //! So the **ceiling** rows —
    //! `the_*_arms_box_is_exactly_the_construction_its_rule_states` —
    //! state each arm's box as a formula in the fixture's own
    //! parameters and pin it on all six faces in BOTH directions.
    //! Neither family subsumes the other: the locus rows check the
    //! rule against the geometry, the ceiling rows check the code
    //! against the rule.
    use geom_core::test_support::RawEnds as _;

    use super::*;
    use crate::cover::*;
    use geom::cover::BoxAxes;
    use geom::cover::{Cover, CoverSpan, ParamWindow};
    use geom_core::exact::Dd;
    use geom_core::{UnitVec3, Vec3};

    use crate::entity::LoopBoundary;
    use crate::euler::{FaceSurface, MefSite, MevSite};
    use geom::Curve3;
    use geom::Surface;
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    use geom_core::Point3;
    use geom_core::{Interval, Tol};

    /// The pad every row boxes with — the sweep's own, so a row that
    /// only passes because of a generous pad would have to say so.
    fn witness_band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn pad() -> f64 {
        sweep_pad(witness_band())
    }

    /// `p` is inside `b` — the containment the contract promises.
    fn holds(b: &Aabb, p: Point3<f64>) -> bool {
        p.x >= b.min_x
            && p.x <= b.max_x
            && p.y >= b.min_y
            && p.y <= b.max_y
            && p.z >= b.min_z
            && p.z <= b.max_z
    }

    fn plane_z0() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    fn cyl_r(r: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }
    }

    /// A PLANAR face whose rim is a circular arc: the sector of radius
    /// `r` spanning `[0, span]` in azimuth, closed by two radii. This
    /// is the shape the plane×cylinder lane mints as a cylinder's cap,
    /// and the shape whose locus leaves its boundary-vertex hull.
    ///
    /// Returns the body and the sector face.
    pub(crate) fn arc_sector(r: f64, span: f64) -> (Body<f64>, FaceKey) {
        arc_sector_from(r, span, 0.0)
    }

    /// [`arc_sector`] with the rim carrier's `u_ref` rotated by `phi`
    /// in the plane: the SAME circle and the same arc, named from a
    /// different reference direction, with the parameter range shifted
    /// so the endpoints are unchanged. That is not a contrivance — the
    /// split lane mints rims this way, and `cyl_wall`'s descending rim
    /// below is one — and a per-coordinate triangle bound
    /// `|û_i|·a + |v̂_i|·b` is not invariant under it; the arc cover's
    /// amplitude is.
    fn arc_sector_from(r: f64, span: f64, phi: f64) -> (Body<f64>, FaceKey) {
        circle_sector(r, 0.0, span, phi)
    }

    /// [`arc_sector_from`] at the witness band. Every sector builds at
    /// every ε: its rims, circles on the cylinder, certify through the
    /// within-band reader's first-harmonic closed form, where limb 2's
    /// enclosure alone read the seam's off-unit rounding at the arc's
    /// extent past ε 1e-12 on a radius-250 sector off the world axes.
    fn sector_at_its_band(r: f64, span: f64, phi_deg: f64) -> Option<(Body<f64>, FaceKey)> {
        match try_arc_sector_from(r, span, phi_deg.to_radians()) {
            Ok(built) => Some(built),
            Err(got) => panic!("r {r}, span {span} rad, u_ref at {phi_deg}°: {got:?}"),
        }
    }

    /// [`arc_sector_from`], answering the closing face's refusal.
    fn try_arc_sector_from(
        r: f64,
        span: f64,
        phi: f64,
    ) -> Result<(Body<f64>, FaceKey), crate::euler::EulerOpError> {
        let (sector, carrier, run, witness, corners) = circle_sector_parts(r, 0.0, span, phi);
        try_conic_sector(sector.0, sector.1, carrier, run, witness, corners)
    }

    /// [`arc_sector_from`] with the arc's world run `[start, start +
    /// span]` rather than `[0, span]`: the extrema a run crosses are
    /// chosen by where it starts, and the adopted-arm rows below need
    /// runs that cross one strictly inside.
    fn circle_sector(r: f64, start: f64, span: f64, phi: f64) -> (Body<f64>, FaceKey) {
        let (sector, carrier, run, witness, corners) = circle_sector_parts(r, start, span, phi);
        conic_sector(sector.0, sector.1, carrier, run, witness, corners)
    }

    /// [`circle_sector`]'s parts: its plane and cylinder, the rim's
    /// carrier, run and witness, and the three corners.
    #[allow(clippy::type_complexity)]
    fn circle_sector_parts(
        r: f64,
        start: f64,
        span: f64,
        phi: f64,
    ) -> (
        (Surface<f64>, Surface<f64>),
        Curve3<f64>,
        (f64, f64),
        Point3<f64>,
        (Point3<f64>, Point3<f64>, Point3<f64>),
    ) {
        let on = |t: f64| Point3::new(r * t.cos(), r * t.sin(), 0.0);
        let carrier = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::new(phi.cos(), phi.sin(), 0.0),
        );
        (
            (plane_z0(), cyl_r(r)),
            carrier,
            (start - phi, start + span - phi),
            on(start + span * 0.5),
            (on(start), on(start + span), Point3::origin()),
        )
    }

    /// A planar face whose rim is an ELLIPSE arc: the radius-`r`
    /// cylinder about `z` cut by the plane through the origin whose
    /// normal is tilted by `alpha` from `z` towards `x`. The section is
    /// the ellipse with semi-major `r / cos α` along the plane's line
    /// of steepest descent and semi-minor `r` along `y`, so the axis
    /// ratio grows without bound as `alpha → π/2` — the adversarial
    /// case for a per-coordinate amplitude. Parameters `[t0, t1]` are
    /// the eccentric anomaly; the face is closed by two chords to the
    /// origin, which lies on the plane.
    fn ellipse_sector(r: f64, alpha: f64, t0: f64, t1: f64) -> (Body<f64>, FaceKey) {
        let normal = Vec3::new(alpha.sin(), 0.0, alpha.cos());
        let u_ref = Vec3::new(alpha.cos(), 0.0, -alpha.sin());
        let carrier = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), normal, u_ref),
            geom_core::Size::fixture(r / alpha.cos()),
            geom_core::Size::fixture(r),
        ));
        let plane_surface = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), normal, u_ref),
        };
        conic_sector(
            plane_surface,
            cyl_r(r),
            carrier.clone(),
            (t0, t1),
            carrier.eval(0.5 * (t0 + t1)),
            (carrier.eval(t0), carrier.eval(t1), Point3::origin()),
        )
    }

    /// The sector body under [`circle_sector`] and [`ellipse_sector`]:
    /// one conic edge `a → b` described as the plane×cylinder
    /// intersection with the given carrier and parameter run, closed
    /// by the chords `b → c → a` on the plane.
    pub(crate) fn conic_sector(
        plane_surface: Surface<f64>,
        cyl_surface: Surface<f64>,
        carrier: Curve3<f64>,
        run: (f64, f64),
        witness: Point3<f64>,
        corners: (Point3<f64>, Point3<f64>, Point3<f64>),
    ) -> (Body<f64>, FaceKey) {
        try_conic_sector(plane_surface, cyl_surface, carrier, run, witness, corners).unwrap()
    }

    /// [`conic_sector`], answering the closing face's refusal: the rim
    /// is certified there, against both surfaces.
    fn try_conic_sector(
        plane_surface: Surface<f64>,
        cyl_surface: Surface<f64>,
        carrier: Curve3<f64>,
        (param_start, param_end): (f64, f64),
        witness: Point3<f64>,
        (a, b, c): (Point3<f64>, Point3<f64>, Point3<f64>),
    ) -> Result<(Body<f64>, FaceKey), crate::euler::EulerOpError> {
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(a, geom_brep::FaceSense::ALONG)?;
        let plane = body.add_surface(plane_surface);
        let cyl = body.add_surface(cyl_surface);
        let arc = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(plane, cyl),
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start,
            param_end,
        };
        let e_ab = body.mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            b,
            arc,
            Tol::witness(),
        )?;
        let e_bc = body.mev_line(
            MevSite::Fan {
                he1: e_ab.he_minus,
                he2: e_ab.he_minus,
            },
            c,
            Tol::witness(),
        )?;
        let he = body
            .find_half_edge(seed.face, e_bc.vertex, e_ab.vertex)
            .expect("the fan's chord closes on the arc");
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: e_ab.he_plus,
                },
                EdgeCurveSpec::line_between(c, a),
                FaceSurface::Shared {
                    key: plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                Tol::witness(),
            )?
            .face;
        Ok((body, face))
    }

    /// **The reported defect.** A planar face's rim bulges past its
    /// boundary VERTICES, so a vertex-hull box is not a superset and
    /// `Bvh::overlapping` can prune a pair the exact predicates would
    /// have accepted.
    ///
    /// The span is swept from a shallow arc to a reflex one, and the
    /// radius with it: the miss grows with the sagitta, so a rule that
    /// covers only part of the bulge fails at the larger spans while
    /// passing the small ones. A single fixture cannot be the reason
    /// this row is green.
    #[test]
    fn a_planar_faces_circular_rim_is_inside_its_box() {
        for &r in &[0.001, 1.0, 250.0] {
            for span_deg in [10.0_f64, 90.0, 179.0, 181.0, 300.0, 359.0] {
                for phi_deg in [0.0_f64, 45.0, 137.0] {
                    let span = span_deg.to_radians();
                    let Some((body, face)) = sector_at_its_band(r, span, phi_deg) else {
                        continue;
                    };
                    let b = face_box(&body, face, pad(), witness_band());
                    // The locus is the convex hull of its boundary and
                    // the box is convex, so sampling the boundary
                    // settles it.
                    for i in 0..=512 {
                        let t = span * f64::from(i) / 512.0;
                        let p = Point3::new(r * t.cos(), r * t.sin(), 0.0);
                        assert!(
                            holds(&b, p),
                            "rim point at {t} rad left the box (r = {r}, \
                             span = {span_deg}°, u_ref at {phi_deg}°): {b:?}"
                        );
                    }
                }
            }
        }
    }

    /// The same claim stated as a margin: the box must reach the arc's
    /// extreme in the direction the vertex hull cannot see. A
    /// half-turn sector's rim tops out at `y = r` while both its
    /// vertices sit at `y ≤ 0`, so a vertex-hull box misses by `r` —
    /// this row measures that gap rather than trusting a sample to
    /// land on it.
    #[test]
    fn the_boxs_reach_beyond_the_vertex_hull_is_the_whole_bulge() {
        let r = 2.0;
        let (body, face) = arc_sector(r, core::f64::consts::PI);
        let b = face_box(&body, face, pad(), witness_band());
        // Both boundary vertices and the sector's centre are at y ≤ 0;
        // the rim reaches y = r.
        assert!(
            b.max_y >= r,
            "the box must reach the rim's extreme y = {r}, got {}",
            b.max_y
        );
    }

    /// `face` re-labelled onto `surface`, its edges' descriptions as
    /// they stand.
    fn relabel(body: &mut Body<f64>, face: FaceKey, surface: Surface<f64>) {
        // Lifts RechartUnvouched: each box arm reads the surface a face
        // is labelled with, and the fixture's edges name the chart it
        // was built on.
        body.lifting_rechart_refusals_for_tests(|body| {
            body.set_face_surfaces_describing(
                vec![crate::construction::Rechart::new(
                    surface,
                    face,
                    geom_brep::FaceSense::ALONG,
                )],
                &[],
                Tol::witness(),
            )
        })
        .unwrap();
    }

    /// A cylinder WALL face: the patch `u ∈ [u0, u1] × z ∈ [z0, z1]` on
    /// the radius-`r` cylinder about the z axis, bounded below and
    /// above by circular rims and on the sides by axial lines.
    fn cyl_wall(r: f64, u0: f64, u1: f64, z0: f64, z1: f64) -> (Body<f64>, FaceKey) {
        revolved_wall(&|_| r, u0, u1, z0, z1)
    }

    /// A wall of revolution about `z`, of radius `rho(z)`, over
    /// `u ∈ [u0, u1] × z ∈ [z0, z1]`: circular rims top and bottom,
    /// generator edges at the sides. The face's own surface is the
    /// CYLINDER through the bottom rim; a caller wanting another
    /// surface of revolution through the same boundary re-labels it
    /// ([`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing)) — the boundary is
    /// genuinely on that surface whenever `rho` is the surface's own
    /// radius profile, which is what makes the re-label honest rather
    /// than a fixture trick.
    ///
    /// The rim carriers are described as the cylinder-of-that-radius
    /// cut by the plane at that height, which is the same circle
    /// whatever surface the face ends up carrying: the description
    /// certifies the CARRIER, and a cone's own rim is that circle.
    ///
    /// The face's loop runs clockwise about the chart normal and its
    /// sense is `true`, so the side its loop bounds is the sense-false
    /// one: a row that reads which points the face holds gives it a side
    /// with [`crate::test_support_fixtures::set_sheet_sense`].
    fn revolved_wall(
        rho: &dyn Fn(f64) -> f64,
        u0: f64,
        u1: f64,
        z0: f64,
        z1: f64,
    ) -> (Body<f64>, FaceKey) {
        let on = |u: f64, z: f64| Point3::new(rho(z) * u.cos(), rho(z) * u.sin(), z);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(on(u0, z0), geom_brep::FaceSense::ALONG).unwrap();
        // A rim at height `z`: the cylinder cut by the plane there.
        // The descending rim runs on the reversed axis so its own
        // parameters increase, exactly as the split lane mints them.
        let rim = |body: &mut Body<f64>, z: f64, ccw: bool| {
            let r = rho(z);
            let plane = body.add_surface(Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
            });
            let wall = body.add_surface(cyl_r(r));
            let (carrier, t0, t1) = if ccw {
                (
                    Curve3::circle(
                        Point3::new(0.0, 0.0, z),
                        Vec3::unit_z(),
                        geom_core::Size::fixture(r),
                        Vec3::unit_x(),
                    ),
                    u0,
                    u1,
                )
            } else {
                (
                    Curve3::circle(
                        Point3::new(0.0, 0.0, z),
                        Vec3::new(0.0, 0.0, -1.0),
                        geom_core::Size::fixture(r),
                        Vec3::new(u1.cos(), u1.sin(), 0.0),
                    ),
                    0.0,
                    u1 - u0,
                )
            };
            (
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(wall, plane),
                        selector: geom_brep::CurveSelector::Witness(on((u0 + u1) * 0.5, z)),
                    },
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: t0,
                    param_end: t1,
                },
                wall,
            )
        };
        let (bottom, cyl) = rim(&mut body, z0, true);
        let e_b = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                on(u1, z0),
                bottom,
                Tol::witness(),
            )
            .unwrap();
        let e_r = body
            .mev_line(
                MevSite::Fan {
                    he1: e_b.he_minus,
                    he2: e_b.he_minus,
                },
                on(u1, z1),
                Tol::witness(),
            )
            .unwrap();
        let (top, _) = rim(&mut body, z1, false);
        let e_t = body
            .mev(
                MevSite::Fan {
                    he1: e_r.he_minus,
                    he2: e_r.he_minus,
                },
                on(u0, z1),
                top,
                Tol::witness(),
            )
            .unwrap();
        let he = body
            .find_half_edge(seed.face, e_t.vertex, e_r.vertex)
            .unwrap();
        // Lifts RechartUnvouched: the top rim names the wall at its own height, which callers re-label the face onto.
        let face = body
            .lifting_rechart_refusals_for_tests(|body| {
                body.mef(
                    MefSite::Chords {
                        he1: he,
                        he2: e_b.he_plus,
                    },
                    EdgeCurveSpec::line_between(on(u0, z1), on(u0, z0)),
                    FaceSurface::Shared {
                        key: cyl,
                        sense: geom_brep::FaceSense::ALONG,
                    },
                    Tol::witness(),
                )
            })
            .unwrap()
            .face;
        (body, face)
    }

    /// The cylinder arm, against the wall it bounds. The belly bulges
    /// past every chord of the boundary, and the axial range must cover
    /// the whole patch — both swept over radii and over azimuth spans
    /// including a reflex one, so a rule that recovers the extent only
    /// for short spans goes red.
    #[test]
    fn a_cylinder_walls_locus_is_inside_its_box() {
        for &r in &[0.002, 1.0, 40.0] {
            for span_deg in [30.0_f64, 170.0, 200.0, 350.0] {
                let span = span_deg.to_radians();
                let (z0, z1) = (-0.25 * r, 0.75 * r);
                let (body, face) = cyl_wall(r, 0.0, span, z0, z1);
                let b = face_box(&body, face, pad(), witness_band());
                for i in 0..=64 {
                    let u = span * f64::from(i) / 64.0;
                    for j in 0..=8 {
                        let z = z0 + (z1 - z0) * f64::from(j) / 8.0;
                        let p = Point3::new(r * u.cos(), r * u.sin(), z);
                        assert!(
                            holds(&b, p),
                            "wall point (u = {u}, z = {z}) left the box \
                             (r = {r}, span = {span_deg}°): {b:?}"
                        );
                    }
                }
            }
        }
    }

    /// The sphere arm, against the sphere. This arm claims the WHOLE
    /// ball and reads nothing from the boundary, so the honest locus to
    /// sample is the whole sphere — every point of it, at any trim, is
    /// what the box promises to contain.
    #[test]
    fn a_spheres_whole_locus_is_inside_its_box() {
        for &r in &[0.002, 1.0, 40.0] {
            let center = Point3::new(0.3 * r, -0.2 * r, 0.1 * r);
            let (mut body, face) = arc_sector(r, core::f64::consts::PI);
            relabel(
                &mut body,
                face,
                Surface::Sphere {
                    frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                },
            );
            let b = face_box(&body, face, pad(), witness_band());
            for i in 0..=32 {
                let theta = core::f64::consts::PI * f64::from(i) / 32.0;
                for j in 0..=32 {
                    let phi = 2.0 * core::f64::consts::PI * f64::from(j) / 32.0;
                    let p = Point3::new(
                        center.x + r * theta.sin() * phi.cos(),
                        center.y + r * theta.sin() * phi.sin(),
                        center.z + r * theta.cos(),
                    );
                    assert!(holds(&b, p), "sphere point left the box (r = {r}): {b:?}");
                }
            }
        }
    }

    /// A biquadratic patch whose boundary lies entirely in `z = 0`
    /// while its centre control point lifts the surface to `z = 1/4`,
    /// carried on an arc sector's topology. Returns the body, the
    /// face, and the control net's own hull — which is the unit cube,
    /// and is what the spline arm's net claims.
    fn nurbs_bulge_face() -> (Body<f64>, FaceKey, (Point3<f64>, Point3<f64>)) {
        use geom::surfaces::nurbs::NurbsSurface;
        use geom_core::spline::KnotVector;
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::new(2).unwrap());
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 0.5, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.5, 0.0, 0.0),
            Point3::new(0.5, 0.5, 1.0),
            Point3::new(0.5, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 0.5, 0.0),
            Point3::new(1.0, 1.0, 0.0),
        ];
        let patch = NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 9]).unwrap();
        let surface = Surface::Nurbs(std::sync::Arc::new(patch));
        let (mut body, face) = arc_sector(1.0, core::f64::consts::PI);
        relabel(&mut body, face, surface);
        (
            body,
            face,
            (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0)),
        )
    }

    /// **The NURBS half of the same defect.** A patch's interior
    /// bulges past the hull of its boundary — here the biquadratic
    /// whose boundary lies entirely in `z = 0` while its centre
    /// control point lifts the surface to `z = 1/4`. The control-net
    /// hull contains it; the boundary hull does not.
    #[test]
    fn a_nurbs_patchs_interior_bulge_is_inside_its_box() {
        let (body, face, _) = nurbs_bulge_face();
        let surface = body.proven_face(face).surface().unwrap().clone();
        // The lifted interior, on the surface itself — its boundary
        // curves all lie in `z = 0`, so no hull of the BOUNDARY can
        // contain this point.
        let mid = surface.eval(0.5, 0.5);
        assert!(mid.z > 0.2, "the fixture must actually bulge, got {mid:?}");
        assert!(
            surface.eval(0.0, 0.5).z.abs() < 1e-15,
            "the fixture's boundary must lie in z = 0"
        );
        let b = face_box(&body, face, pad(), witness_band());
        assert!(
            holds(&b, mid),
            "the patch's own interior point left its box: {b:?}"
        );
    }

    /// **The ceiling side of the contract, shared by the four rows
    /// below: an arm's box is EXACTLY the construction its rule
    /// states.**
    ///
    /// Each row states its arm's box as a FORMULA in the fixture's
    /// own parameters and pins [`face_box`] to it on all six faces in
    /// **both** directions — widening beyond the stated construction
    /// reds it, and so does narrowing, which the locus rows see only
    /// once it crosses the locus. One row per arm, so a red names its
    /// arm before the message does.
    ///
    /// **Every formula below is the rule and nothing else.** No term
    /// here stands for a known over-claim: an arm that claims more
    /// than its rule states reds its row rather than acquiring a
    /// named deviation term, because a term the row tolerates is a
    /// ratification.
    ///
    /// The six faces of `got` agree with `want` to within the
    /// arithmetic's own rounding. [`Aabb::padded`] alone moves each
    /// face by an ulp, and the fixture's trigonometry by a few more;
    /// the tolerance is relative to the fixture's scale and is orders
    /// below every term it has to separate — the pad, and the radius
    /// each arm might wrongly add.
    fn agrees_with_the_rule(got: &Aabb, want: &Aabb, scale: f64, what: &str) {
        let tol = 1e-12 * (1.0 + scale);
        for (name, g, w) in [
            ("min_x", got.min_x, want.min_x),
            ("min_y", got.min_y, want.min_y),
            ("min_z", got.min_z, want.min_z),
            ("max_x", got.max_x, want.max_x),
            ("max_y", got.max_y, want.max_y),
            ("max_z", got.max_z, want.max_z),
        ] {
            assert!(
                (g - w).abs() <= tol,
                "{what}: {name} is {g}, the construction its rule states gives {w} \
                 (off by {}, tolerance {tol})",
                g - w
            );
        }
    }

    /// **`BoundaryHull`, conic-fed** — the sector's box is the hull of
    /// its rim ARC's own box and its two radius chords, which run from
    /// the centre out to the arc's ends. So it is the arc's exact
    /// extremes hulled with the ORIGIN, and it is flat in z.
    ///
    /// The arc's extremes, not the full turn's: a 10° sector no longer
    /// claims `±r` on both axes. That is the same trim-scoping the
    /// cylinder arm gets, arriving here through the boundary — a planar
    /// face bounded by arcs was paying for the whole circle exactly as
    /// a wall was.
    ///
    /// **The φ sweep is what makes this row an invariance claim**: at
    /// each start angle the answer must be the arc's own geometry, not
    /// a bound read off `u_ref`. It is what would catch a triangle
    /// inequality claiming `r√2` at 45°, and now also an arc scoping
    /// that forgot to rotate with the run.
    #[test]
    fn the_planar_arms_box_is_exactly_the_construction_its_rule_states() {
        let pad = pad();
        for &r in &[0.001, 1.0, 250.0] {
            for span_deg in [10.0_f64, 90.0, 179.0, 181.0, 300.0, 359.0] {
                for phi_deg in [0.0_f64, 45.0, 137.0] {
                    let span = span_deg.to_radians();
                    let Some((body, face)) = sector_at_its_band(r, span, phi_deg) else {
                        continue;
                    };
                    let b = face_box(&body, face, pad, witness_band());
                    // World angles, NOT `u_ref`-relative: the fixture's
                    // φ renames the carrier's reference direction and
                    // leaves the sector where it is, which is the whole
                    // point of sweeping it. The run is `[0, span]` at
                    // every φ, and so is the expectation.
                    let (cos_lo, cos_hi) = arc_extremes(span, &f64::cos, &[core::f64::consts::PI]);
                    let (sin_lo, sin_hi) = arc_extremes(
                        span,
                        &f64::sin,
                        &[
                            core::f64::consts::FRAC_PI_2,
                            3.0 * core::f64::consts::FRAC_PI_2,
                        ],
                    );
                    // The EXACT construction: the arc's own extremes,
                    // hulled with the centre the two radius chords end
                    // at. The box must contain it — that is soundness —
                    // and must not exceed it by more than the pad and
                    // outward rounding — that is the trim scoping, and
                    // the exact arm's whole claim.
                    let exact = Aabb {
                        min_x: (r * cos_lo).min(0.0),
                        min_y: (r * sin_lo).min(0.0),
                        min_z: 0.0,
                        max_x: (r * cos_hi).max(0.0),
                        max_y: (r * sin_hi).max(0.0),
                        max_z: 0.0,
                    };
                    let slack = pad + 1e-9 * r;
                    let who = format!(
                        "the planar arm (r = {r}, span = {span_deg}°, u_ref at {phi_deg}°)"
                    );
                    for (name, got, want) in [
                        ("min_x", b.min_x, exact.min_x),
                        ("min_y", b.min_y, exact.min_y),
                        ("min_z", b.min_z, exact.min_z),
                    ] {
                        assert!(
                            got <= want && got >= want - slack,
                            "{who}: {name} is {got}, outside [{}, {want}]",
                            want - slack
                        );
                    }
                    for (name, got, want) in [
                        ("max_x", b.max_x, exact.max_x),
                        ("max_y", b.max_y, exact.max_y),
                        ("max_z", b.max_z, exact.max_z),
                    ] {
                        assert!(
                            got >= want && got <= want + slack,
                            "{who}: {name} is {got}, outside [{want}, {}]",
                            want + slack
                        );
                    }
                }
            }
        }
    }

    /// **`CylinderSlab`** — the axial range is the boundary's own, and
    /// the perpendicular extent is the ring of that radius CLIPPED to
    /// the boundary's own footprint. The fixture's axis is `z`, so:
    ///
    /// - the z face is the trim's own `[z0, z1]` plus the pad and
    ///   NOTHING else — the radius does not appear there, and neither
    ///   does a second application of the pad. That is the whole of
    ///   #862's measured case (a radius-`r` cylinder over
    ///   `z ∈ [z0, z1]` claimed over `z ∈ [z0 − r, z1 + r]`), stated
    ///   as an equality this row cannot pass with the width restored.
    /// - the x and y faces are the ARC's own extremes over the trim's
    ///   azimuth run, not `±r`. A quarter-turn corner round is boxed
    ///   as a quarter ring; only a run that actually reaches an axis
    ///   crossing gets `±r` on that axis. The spans below straddle
    ///   every case: `30°` reaches neither, `170°` reaches `+y` only,
    ///   `200°` reaches `+y` and `−x`, `350°` reaches all four.
    ///
    /// The clip is taken BEFORE the pad, so the pad is restored on
    /// every face afterwards — the box keeps its tolerance slack.
    #[test]
    fn the_cylinder_arms_box_is_exactly_the_construction_its_rule_states() {
        let pad = pad();
        for &r in &[0.002, 1.0, 40.0] {
            for span_deg in [30.0_f64, 170.0, 200.0, 350.0] {
                let (z0, z1) = (-0.25 * r, 0.75 * r);
                let span = span_deg.to_radians();
                let (body, face) = cyl_wall(r, 0.0, span, z0, z1);
                let b = face_box(&body, face, pad, witness_band());
                let (cos_lo, cos_hi) = arc_extremes(span, &f64::cos, &[core::f64::consts::PI]);
                let (sin_lo, sin_hi) = arc_extremes(
                    span,
                    &f64::sin,
                    &[
                        core::f64::consts::FRAC_PI_2,
                        3.0 * core::f64::consts::FRAC_PI_2,
                    ],
                );
                // The rim arcs' own boxes are the exact extremes, so
                // the clipped ring is exactly the arc's footprint.
                agrees_with_the_rule(
                    &b,
                    &Aabb {
                        min_x: r * cos_lo - pad,
                        min_y: r * sin_lo - pad,
                        min_z: z0 - pad,
                        max_x: r * cos_hi + pad,
                        max_y: r * sin_hi + pad,
                        max_z: z1 + pad,
                    },
                    r,
                    &format!("the cylinder arm (r = {r}, span = {span_deg}°)"),
                );
            }
        }
    }

    /// **A cylinder stated with a long axis is the unit wall.** A carrier
    /// holds its frame as a rigid motion, so an axis stated as `2ẑ`
    /// enters the type as its direction (`Frame::new` squares it): the
    /// carrier stores `ẑ`, and there is no bare long axis left for the
    /// slab to read. The row pins that door and what follows from it: the
    /// stored axis is unit, and the cover and the census box the wall as
    /// the unit-axis one. An axis that is no direction squares to a
    /// poisoned frame, which proves neither the slab nor the hull: the
    /// face has no cover.
    #[test]
    fn a_cylinder_stated_with_a_long_axis_is_the_unit_wall() {
        let (z0, z1) = (-0.25, 0.75);
        let (unit, face) = cyl_wall(1.0, 0.0, 2.0, z0, z1);
        let with_axis = |axis: Vec3<f64>| {
            let mut body = unit.clone();
            let key = body.get_face(face).unwrap().surface;
            let Some(Surface::Cylinder { frame, .. }) = body.surface_mut(key) else {
                panic!("cyl_wall's face carries a cylinder")
            };
            *frame = geom::Frame::new(frame.origin(), axis, frame.u_ref());
            body
        };
        let want = face_box(&unit, face, pad(), witness_band());
        let long = with_axis(Vec3::new(0.0, 0.0, 2.0));
        let key = long.get_face(face).unwrap().surface;
        let stored = long
            .get_surface(key)
            .unwrap()
            .frame()
            .map(|f| f.axis())
            .unwrap();
        assert_eq!(
            [stored.x, stored.y, stored.z].map(f64::to_bits),
            [0.0, 0.0, 1.0].map(f64::to_bits),
            "the frame door stores the stated axis's direction"
        );
        let got = face_box(&long, face, pad(), witness_band());
        for (what, w, g) in [
            ("min z", want.min_z, got.min_z),
            ("max z", want.max_z, got.max_z),
            ("min x", want.min_x, got.min_x),
            ("max x", want.max_x, got.max_x),
        ] {
            assert!(
                (w - g).abs() <= 1e-12,
                "the bracket lane must box a 2ẑ-axis wall as the unit one ({what}): \
                 {g} vs {w}"
            );
        }
        let (lo, hi) = crate::census::face_reach(&long, face, witness_band())
            .expect("the census lane claims the 2ẑ-axis wall");
        assert!(
            (lo.z - z0).abs() <= 1e-12 && (hi.z - z1).abs() <= 1e-12,
            "the census lane must box a 2ẑ-axis wall's height as [{z0}, {z1}], got \
             [{}, {}]",
            lo.z,
            hi.z
        );
        let broken = with_axis(Vec3::new(0.0, 0.0, 0.0));
        assert!(
            face_box(&broken, face, pad(), witness_band())
                .min_x
                .is_nan(),
            "a zero cylinder axis has no cover: the poison box"
        );
        assert!(
            crate::census::face_reach(&broken, face, witness_band()).is_none(),
            "a zero cylinder axis must claim nothing in the census lane"
        );
    }

    /// **A cylinder face's box is its boundary's convex hull under any
    /// band, and never refuses.** Walls of radius 1 whose arcs bulge past
    /// their own vertices (an azimuth extremum strictly inside the arc, a
    /// near-full turn) are read under a band that puts 1 in band, then
    /// under one that decides it zero: the cover is the boundary's convex
    /// hull, its box holds the wall, and no read leaves an escalation on
    /// the log.
    #[test]
    fn a_cylinder_whose_radius_the_band_does_not_decide_boxes_by_its_boundary() {
        use geom_core::k_stats::{Bracket, Escalation};
        let (z0, z1) = (-0.25, 0.75);
        let pi = core::f64::consts::PI;
        for (u0, u1) in [
            (pi / 4.0, 3.0 * pi / 4.0),
            (0.3, 0.3 + 6.0),
            (-pi / 2.0 + 0.1, pi / 2.0 - 0.1),
        ] {
            let (body, face) = cyl_wall(1.0, u0, u1, z0, z1);
            let f = body.proven_face(face);
            assert!(
                matches!(f.surface().unwrap(), Surface::Cylinder { .. }),
                "the fixture's face carries a cylinder"
            );
            for (what, band) in [
                ("in band", Band::new(0.5, 5.0).unwrap()),
                ("decided zero", Band::new(2.0, 20.0).unwrap()),
            ] {
                let what = format!("[{u0}, {u1}] {what}");
                // Not the band's sweep pad: at these bands it is wider
                // than the bulge a vertex-only hull would miss.
                let pad = 1e-9;
                let hull = boundary_cover(&body, f).expect("the wall's boundary has a cover");
                let bracket = Bracket::open();
                let b = face_box(&body, face, pad, band);
                let c = crate::census::face_reach(&body, face, band);
                let escalated: Vec<_> = bracket
                    .finish()
                    .escalations
                    .iter()
                    .map(Escalation::predicate)
                    .collect();
                assert!(
                    escalated.is_empty(),
                    "{what}: a definite hull box left escalations on the log: {escalated:?}"
                );
                let (lo, hi) =
                    c.unwrap_or_else(|| panic!("{what}: the census must claim the wall"));
                let h = hull.aabb(pad);
                assert_eq!(
                    [b.min_x, b.min_y, b.min_z, b.max_x, b.max_y, b.max_z],
                    [h.min_x, h.min_y, h.min_z, h.max_x, h.max_y, h.max_z],
                    "{what}: the wall's box is its padded boundary hull"
                );
                let (blo, bhi) = ([b.min_x, b.min_y, b.min_z], [b.max_x, b.max_y, b.max_z]);
                let (clo, chi) = ([lo.x, lo.y, lo.z], [hi.x, hi.y, hi.z]);
                for i in 0..=64 {
                    for j in 0..=4 {
                        let u = u0 + (u1 - u0) * f64::from(i) / 64.0;
                        let z = z0 + (z1 - z0) * f64::from(j) / 4.0;
                        let p = [u.cos(), u.sin(), z];
                        for k in 0..3 {
                            assert!(
                                blo[k] <= p[k] && p[k] <= bhi[k],
                                "{what}: the bracket box must hold the wall at u {u}, z {z}"
                            );
                            assert!(
                                clo[k] <= p[k] && p[k] <= chi[k],
                                "{what}: the census reach must hold the wall at u {u}, z {z}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **A tilted wall's slab is clipped to its boundary hull on every
    /// world coordinate**, the axis-parallel one included. The wall's
    /// axis is tilted about `y`, so the slab's `z` extent carries the
    /// radius widening `r·sin θ`; the face lies in its boundary's hull
    /// (the ruled argument in [`face_cover`]'s docs). Over
    /// `u ∈ [1, 3]` a point's height is `v·cos θ − r·cos u·sin θ`, so
    /// the floor is the bottom rim's `u = 1` corner, `(1 − cos 1)·sin θ`
    /// above the slab's. Both lanes box the wall to that floor and
    /// still hold it.
    #[test]
    fn a_tilted_cylinder_walls_box_is_clipped_to_its_boundary_on_every_axis() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        let ((u0, u1), (v0, v1)) = ((1.0, 3.0), (-0.5, 1.25));
        let frame = CylFrame::tilted(1.0, 0.7);
        let mut body = Body::<f64>::new();
        let face = cyl_wall_sheet(&mut body, frame, (u0, u1), (v0, v1), Tol::witness());
        let floor = frame.at::<f64>(u0, v0).z;
        // The slab's floor sits this far below; the census lane's arc
        // reach carries its subdivision charge, far inside it.
        let gap = (1.0 - u0.cos()) * 0.7_f64.sin();
        let b = face_box(&body, face, 0.0, witness_band());
        let (lo, hi) = crate::census::face_reach(&body, face, witness_band()).unwrap();
        for (what, min_z) in [("bracket", b.min_z), ("census", lo.z)] {
            assert!(
                min_z <= floor + 1e-12 && floor - min_z <= gap / 10.0,
                "the {what} lane's z floor {min_z} is the boundary's {floor}, not the slab's \
                 {}",
                floor - gap
            );
        }
        let (blo, bhi) = ([b.min_x, b.min_y, b.min_z], [b.max_x, b.max_y, b.max_z]);
        let (clo, chi) = ([lo.x, lo.y, lo.z], [hi.x, hi.y, hi.z]);
        for i in 0..=64 {
            for j in 0..=4 {
                let u = u0 + (u1 - u0) * f64::from(i) / 64.0;
                let v = v0 + (v1 - v0) * f64::from(j) / 4.0;
                let p = frame.at::<f64>(u, v);
                let p = [p.x, p.y, p.z];
                for k in 0..3 {
                    assert!(
                        blo[k] - 1e-12 <= p[k] && p[k] <= bhi[k] + 1e-12,
                        "the bracket box must hold the wall at u {u}, v {v}"
                    );
                    assert!(
                        clo[k] - 1e-12 <= p[k] && p[k] <= chi[k] + 1e-12,
                        "the census reach must hold the wall at u {u}, v {v}"
                    );
                }
            }
        }
    }

    /// The exact range of `f` over the arc `[0, span]`: the endpoints,
    /// plus each listed critical angle the run actually reaches. Stated
    /// here rather than folded into the row so the expectation is a
    /// construction the reader can check against the unit circle, not a
    /// number copied out of a failing run.
    fn arc_extremes(span: f64, f: &dyn Fn(f64) -> f64, criticals: &[f64]) -> (f64, f64) {
        arc_extremes_from(0.0, span, f, criticals)
    }

    /// The same over `[t0, t0 + span]`: a critical angle counts when
    /// some `2π`-shift of it lands in the run.
    fn arc_extremes_from(
        t0: f64,
        span: f64,
        f: &dyn Fn(f64) -> f64,
        criticals: &[f64],
    ) -> (f64, f64) {
        let mut lo = f(t0).min(f(t0 + span));
        let mut hi = f(t0).max(f(t0 + span));
        for &c in criticals {
            for k in -2..=2 {
                let t = c + f64::from(k) * core::f64::consts::TAU;
                if t >= t0 && t <= t0 + span {
                    lo = lo.min(f(t));
                    hi = hi.max(f(t));
                }
            }
        }
        (lo, hi)
    }

    /// **The issue's own measured case, in its own numbers**: a
    /// radius-0.5 cylinder over `z ∈ [0, 1]` was claimed over
    /// `z ∈ [−0.5, 1.5]` — a 2.0-long slab where the face is 1.0
    /// long, and the containing extent `census`'s arm 2 reads, so a
    /// probe below the cylinder lost its definitely-negative margin
    /// and came back `CensusUndecidable`.
    ///
    /// Stated as the CONSUMER's question rather than as six faces:
    /// does a point that sits below the cylinder's own trim, by more
    /// than the pad and less than the radius, fall outside the box?
    /// It has to, and the whole spread between `pad` and `r` is
    /// swept, so a partial restoration of the width reds this too.
    #[test]
    fn the_measured_axial_over_claim_is_gone_at_the_issues_own_numbers() {
        let (r, z0, z1) = (0.5, 0.0, 1.0);
        let pad = pad();
        let (body, face) = cyl_wall(r, 0.0, core::f64::consts::PI, z0, z1);
        let b = face_box(&body, face, pad, witness_band());
        assert!(
            b.min_z > z0 - r && b.max_z < z1 + r,
            "the slab must not claim the radius along its own axis: {b:?}"
        );
        for k in 1..=16 {
            let below = z0 - pad - (r - pad) * f64::from(k) / 16.0;
            assert!(
                below < b.min_z,
                "a probe at z = {below}, below the trim by more than the pad, is \
                 still inside the box [{}, {}] — the axial over-claim is back",
                b.min_z,
                b.max_z
            );
        }
    }

    /// **`SphereWindow` outside the rectangle class** — `center ± r`: the
    /// fixture's boundary is a planar sector's, no chart rectangle of
    /// the sphere, so its trim must not appear in the box at all. No
    /// deviation terms: this arm claims exactly what its rule states.
    /// The rectangle itself is `sphere_rect_rows`'.
    #[test]
    fn the_sphere_arms_box_is_exactly_the_construction_its_rule_states() {
        let pad = pad();
        for &r in &[0.002, 1.0, 40.0] {
            let c = Point3::new(0.3 * r, -0.2 * r, 0.1 * r);
            let (mut body, face) = arc_sector(r, core::f64::consts::PI);
            relabel(
                &mut body,
                face,
                Surface::Sphere {
                    frame: geom::Frame::new(c, Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                },
            );
            let b = face_box(&body, face, pad, witness_band());
            agrees_with_the_rule(
                &b,
                &Aabb {
                    min_x: c.x - r - pad,
                    min_y: c.y - r - pad,
                    min_z: c.z - r - pad,
                    max_x: c.x + r + pad,
                    max_y: c.y + r + pad,
                    max_z: c.z + r + pad,
                },
                r,
                &format!("the sphere arm (r = {r})"),
            );
        }
    }

    /// **`ControlNet`** — the hull of the net and nothing else. The
    /// fixture's net spans the unit cube while its own boundary lies
    /// in `z = 0`, so a box read off the BOUNDARY would be visibly
    /// different from one read off the net. No deviation terms.
    #[test]
    fn the_nurbs_arms_box_is_exactly_the_construction_its_rule_states() {
        let pad = pad();
        let (body, face, net) = nurbs_bulge_face();
        let b = face_box(&body, face, pad, witness_band());
        agrees_with_the_rule(
            &b,
            &Aabb {
                min_x: net.0.x - pad,
                min_y: net.0.y - pad,
                min_z: net.0.z - pad,
                max_x: net.1.x + pad,
                max_y: net.1.y + pad,
                max_z: net.1.z + pad,
            },
            1.0,
            "the NURBS arm",
        );
    }

    /// **A tilted section circle is boxed by its own extent**, in both
    /// directions: coordinate `i` of [`circle_box`] spans exactly
    /// `ρ·√(1 − nᵢ²)` about the centre, and every sampled point of the
    /// circle lies inside it. A `2ρ` cube about the centre passes the
    /// locus half and reds the ceiling half on every axis at the
    /// `(1, 2, 3)` normal, which leans off all three. The oracle reads
    /// `√(1 − nᵢ²)` as `√(nⱼ² + nₖ²)`, the norm of `n`'s other two
    /// components, which does not cancel where `nᵢ → 1`: the normal a
    /// few nanoradians off `ẑ` boxes its circle a few nanometres thick
    /// in `z`, and `1 − n_z²` rounds that to nothing.
    #[test]
    fn a_tilted_circles_box_is_its_own_extent() {
        let tilted = Vec3::new(1.0, 2.0, 3.0).normalize();
        let near_z = Vec3::new(1e-9, -2e-9, 1.0).normalize();
        for (n, u) in [
            (tilted, Vec3::new(2.0, -1.0, 0.0).normalize()),
            (
                near_z,
                Vec3::new(1.0, 0.0, -near_z.x / near_z.z).normalize(),
            ),
        ] {
            let v = n.cross(u);
            let (c, rho) = (Point3::new(0.3, -0.2, 1.1), 0.7);
            let b = circle_box(
                &crate::separating::Circle {
                    frame: geom::Frame::new(c, u.cross(v), u),
                    radius: rho,
                },
                0.0,
            );
            let (lo, hi) = ([b.min_x, b.min_y, b.min_z], [b.max_x, b.max_y, b.max_z]);
            let across = [
                (n.y, n.z), // x: the norm of n's y and z
                (n.z, n.x),
                (n.x, n.y),
            ];
            for (i, (centre, (nj, nk))) in [c.x, c.y, c.z].into_iter().zip(across).enumerate() {
                let half = rho * nj.hypot(nk);
                assert!(
                    (lo[i] - (centre - half)).abs() <= 1e-15
                        && (hi[i] - (centre + half)).abs() <= 1e-15,
                    "n {n:?}, axis {i}: [{}, {}] against the circle's own [{}, {}]",
                    lo[i],
                    hi[i],
                    centre - half,
                    centre + half
                );
            }
            for k in 0..720 {
                let t = f64::from(k) * core::f64::consts::TAU / 720.0;
                let p = c + u * (rho * t.cos()) + v * (rho * t.sin());
                assert!(
                    holds(&b, p),
                    "n {n:?}: the circle at t = {t} lies outside its box"
                );
            }
        }
    }

    /// **A DISPATCH row, not a locus row.** Every surface kind has a
    /// box, and none of them claims the world: a face far from the
    /// origin must be DEFINITELY disjoint from a box out at 1e6.
    /// That is the property the boolean operand gate rests on — a
    /// kind whose box were poison would overlap everything and the
    /// gate could never admit a pair — so it is asserted per kind
    /// rather than left to the arms' individual rows.
    #[test]
    fn every_surface_kind_has_a_sound_box_and_none_claims_the_world() {
        let far = Aabb {
            min_x: 1e6,
            min_y: 1e6,
            min_z: 1e6,
            max_x: 2e6,
            max_y: 2e6,
            max_z: 2e6,
        };
        let kinds = [
            plane_z0(),
            cyl_r(1.0),
            Surface::Sphere {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(0.5),
            )),
            Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            },
        ];
        for s in kinds {
            let kind = s.kind();
            let (mut body, face) = arc_sector(1.0, core::f64::consts::PI);
            relabel(&mut body, face, s);
            let b = face_box(&body, face, pad(), witness_band());
            assert!(
                !b.min_x.is_nan(),
                "{kind:?} must have a box, got poison: {b:?}"
            );
            assert!(
                !b.overlaps(&far),
                "{kind:?}'s box reaches 1e6 away from a unit-scale face: {b:?}"
            );
        }
    }

    /// A real TORUS patch face over `u ∈ [u0, u1] × v ∈ [v0, v1]`,
    /// with the boundary the chart's own two families — parallels at
    /// `v0`/`v1` (circles ⊥ the axis, centred on it) and meridians at
    /// `u0`/`u1` (circles in a plane through the axis, centred on the
    /// spine) — and its certified pcurves minted.
    ///
    /// Both families are exactly what `geom_brep::chart_pcurve`'s
    /// torus arm has closed forms for, so the caches this fixture
    /// stores are the ones a revolve or a tube mints; the box arm
    /// reads them and nothing else.
    ///
    /// The descending sides run on a reversed carrier axis so their
    /// own parameters increase, exactly as the split lane mints them.
    pub(crate) fn torus_wall(
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        major: f64,
        minor: f64,
        us: (f64, f64),
        vs: (f64, f64),
    ) -> (Body<f64>, FaceKey) {
        torus_wall_below(0.0, center, axis, u_ref, major, minor, us, vs)
    }

    /// [`torus_wall`] with its bottom parallel's carrier parameter run
    /// `periods` whole periods below the azimuth it covers.
    #[allow(clippy::too_many_arguments)] // `torus_wall`'s, and the offset
    pub(crate) fn torus_wall_below(
        periods: f64,
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        major: f64,
        minor: f64,
        us: (f64, f64),
        vs: (f64, f64),
    ) -> (Body<f64>, FaceKey) {
        torus_wall_sensed(
            (false, false),
            periods,
            center,
            axis,
            u_ref,
            major,
            minor,
            us,
            vs,
        )
    }

    /// [`torus_wall`]'s loop under the chart's own normal (`sense: true`),
    /// which it runs CLOCKWISE: the face is then the rest of the torus,
    /// the patch's complement.
    #[allow(clippy::too_many_arguments)] // `torus_wall`'s
    pub(crate) fn torus_wall_clockwise(
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        major: f64,
        minor: f64,
        us: (f64, f64),
        vs: (f64, f64),
    ) -> (Body<f64>, FaceKey) {
        torus_wall_sensed(
            (true, false),
            0.0,
            center,
            axis,
            u_ref,
            major,
            minor,
            us,
            vs,
        )
    }

    /// [`torus_wall`]'s patch on the spindle sheet of `major < minor`:
    /// the same two families of edges, the carrier a sheet.
    #[allow(clippy::too_many_arguments)] // `torus_wall`'s
    pub(crate) fn sheet_wall(
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        major: f64,
        minor: f64,
        us: (f64, f64),
        vs: (f64, f64),
    ) -> (Body<f64>, FaceKey) {
        torus_wall_sensed(
            (false, true),
            0.0,
            center,
            axis,
            u_ref,
            major,
            minor,
            us,
            vs,
        )
    }

    /// [`sheet_wall`]'s loop under the chart's own normal: the face is
    /// the rest of the sheet, the sheet with a rectangular hole.
    #[allow(clippy::too_many_arguments)] // `torus_wall`'s
    pub(crate) fn sheet_wall_clockwise(
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        major: f64,
        minor: f64,
        us: (f64, f64),
        vs: (f64, f64),
    ) -> (Body<f64>, FaceKey) {
        torus_wall_sensed((true, true), 0.0, center, axis, u_ref, major, minor, us, vs)
    }

    /// The wall, its face carrying `sense`, on a spindle sheet where
    /// `sheet`. The `mef` leaves the face a
    /// loop that runs clockwise in the chart `(u, v)`, whose normal is the
    /// torus's outward one; under `sense: false` the face's outward normal
    /// points into the tube, the loop runs counterclockwise under it, and
    /// the face is the patch.
    #[allow(clippy::too_many_arguments)] // `torus_wall`'s, the offset and the sense
    fn torus_wall_sensed(
        (sense, sheet): (bool, bool),
        periods: f64,
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        major: f64,
        minor: f64,
        (u0, u1): (f64, f64),
        (v0, v1): (f64, f64),
    ) -> (Body<f64>, FaceKey) {
        let shift = core::f64::consts::TAU * periods;
        let v_ref = axis.cross(u_ref);
        let e = |u: f64| u_ref * u.cos() + v_ref * u.sin();
        let on =
            |u: f64, v: f64| center + e(u) * (major + minor * v.cos()) + axis * (minor * v.sin());
        let mut body = Body::<f64>::new();
        // The seed FIRST: a surface added before it has a face is
        // orphan geometry, which `mvfs`'s tier-1 postcondition
        // rejects.
        let seed = body.mvfs(on(u0, v0), geom_brep::FaceSense::ALONG).unwrap();
        let frame = geom::Frame::new(center, axis, u_ref);
        let torus = body.add_surface(if sheet {
            Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
            }
        } else {
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
            }
        });
        // A PARALLEL at `v`: the torus cut by the plane ⊥ the axis
        // there. Ascending in `u` when `up`, descending otherwise.
        let parallel = |body: &mut Body<f64>, v: f64, up: bool| {
            let c = center + axis * (minor * v.sin());
            let radius = major + minor * v.cos();
            let plane = body.add_surface(Surface::Plane {
                frame: geom::Frame::new(c, axis, u_ref),
            });
            let (carrier, t0, t1) = if up {
                (
                    Curve3::circle(c, axis, geom_core::Size::fixture(radius), u_ref),
                    u0 - shift,
                    u1 - shift,
                )
            } else {
                (
                    Curve3::circle(c, -axis, geom_core::Size::fixture(radius), e(u1)),
                    0.0,
                    u1 - u0,
                )
            };
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(torus, plane),
                    selector: geom_brep::CurveSelector::Witness(on((u0 + u1) * 0.5, v)),
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: t0,
                param_end: t1,
            }
        };
        // A MERIDIAN at `u`: the torus cut by the plane through the
        // axis at that azimuth. Ascending in `v` when `up`. The
        // descending one is the chord `mef` closes the wall with, whose
        // two faces are the seed and the wall: described as an image in
        // the torus's chart, which the wall wears, since no face wears
        // the cutting plane.
        let meridian = |body: &mut Body<f64>, u: f64, up: bool| {
            let spine = center + e(u) * major;
            let description = if up {
                EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(
                        torus,
                        body.add_surface(Surface::Plane {
                            frame: geom::Frame::new(center, axis.cross(e(u)), e(u)),
                        }),
                    ),
                    selector: geom_brep::CurveSelector::Witness(on(u, (v0 + v1) * 0.5)),
                }
            } else {
                EdgeDescriptionSpec::chart(torus)
            };
            let (carrier, t0, t1) = if up {
                (
                    Curve3::circle(
                        spine,
                        e(u).cross(axis),
                        geom_core::Size::fixture(minor),
                        e(u),
                    ),
                    v0,
                    v1,
                )
            } else {
                (
                    Curve3::circle(
                        spine,
                        axis.cross(e(u)),
                        geom_core::Size::fixture(minor),
                        e(u) * v1.cos() + axis * v1.sin(),
                    ),
                    0.0,
                    v1 - v0,
                )
            };
            EdgeCurveSpec {
                description,
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: t0,
                param_end: t1,
            }
        };
        let bottom = parallel(&mut body, v0, true);
        let e_b = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                on(u1, v0),
                bottom,
                Tol::witness(),
            )
            .unwrap();
        let right = meridian(&mut body, u1, true);
        let e_r = body
            .mev(
                MevSite::Fan {
                    he1: e_b.he_minus,
                    he2: e_b.he_minus,
                },
                on(u1, v1),
                right,
                Tol::witness(),
            )
            .unwrap();
        let top = parallel(&mut body, v1, false);
        let e_t = body
            .mev(
                MevSite::Fan {
                    he1: e_r.he_minus,
                    he2: e_r.he_minus,
                },
                on(u0, v1),
                top,
                Tol::witness(),
            )
            .unwrap();
        let he = body
            .find_half_edge(seed.face, e_t.vertex, e_r.vertex)
            .unwrap();
        let left = meridian(&mut body, u0, false);
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: e_b.he_plus,
                },
                left,
                FaceSurface::Shared {
                    key: torus,
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                },
                Tol::witness(),
            )
            .unwrap()
            .face;
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        (body, face)
    }
    /// **A cone cap's box holds its apex**: the cap bounded by its one
    /// circle at `z = 1` holds the apex inside though none of its
    /// boundary reaches it, its rim winding a whole turn about the axis.
    /// Its box runs from the apex to the rim. Red where the apex rule
    /// reads only an unread walk as winding (`cover::cone_hull_may_miss_apex`).
    #[test]
    fn a_cone_caps_box_holds_its_apex() {
        let alpha = 0.5_f64;
        let (body, face) = crate::test_support_fixtures::cone_cap(alpha, 1.0, Tol::witness());
        let b = face_box(&body, face, 0.0, witness_band());
        assert!(
            holds(&b, Point3::origin()),
            "the cap's box holds its apex: {b:?}"
        );
        assert!(
            (b.max_z - 1.0).abs() < 1e-12 && b.max_x >= alpha.tan() - 1e-12,
            "the cap's box reaches its rim: {b:?}"
        );
    }

    /// A CONE wall face: the patch `u ∈ [u0, u1] × z ∈ [z0, z1]` on
    /// the cone of half-angle `alpha` about `z` with its apex at the
    /// origin. Rims are the cone's own circles, sides its generators.
    pub(crate) fn cone_wall(
        alpha: f64,
        u0: f64,
        u1: f64,
        z0: f64,
        z1: f64,
    ) -> (Body<f64>, FaceKey) {
        let (mut body, face) = revolved_wall(&|z| z * alpha.tan(), u0, u1, z0, z1);
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(alpha),
        ));
        relabel(&mut body, face, cone);
        // The cone arm reads the wall's stored lift.
        crate::pcurves::mint_pcurves_of(&mut body, &[face], Tol::witness()).unwrap();
        (body, face)
    }

    /// The cone arm, against the wall it bounds — the same claim the
    /// cylinder's locus row makes, and it needs the same sweep: the
    /// belly bulges past every chord of the boundary, and the axial
    /// range must cover the whole patch.
    #[test]
    fn a_cone_walls_locus_is_inside_its_box() {
        for &alpha_deg in &[10.0_f64, 30.0, 70.0] {
            let alpha = alpha_deg.to_radians();
            for &scale in &[0.002, 1.0, 40.0] {
                for span_deg in [30.0_f64, 170.0, 200.0, 350.0] {
                    let span = span_deg.to_radians();
                    let (z0, z1) = (0.4 * scale, 1.0 * scale);
                    let (body, face) = cone_wall(alpha, 0.0, span, z0, z1);
                    let b = face_box(&body, face, pad(), witness_band());
                    for i in 0..=64 {
                        let u = span * f64::from(i) / 64.0;
                        for j in 0..=8 {
                            let z = z0 + (z1 - z0) * f64::from(j) / 8.0;
                            let rho = z * alpha.tan();
                            let p = Point3::new(rho * u.cos(), rho * u.sin(), z);
                            assert!(
                                holds(&b, p),
                                "cone point (u = {u}, z = {z}) left the box \
                                 (α = {alpha_deg}°, span = {span_deg}°): {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **The cone arm** — the FRUSTUM the face's axial window cuts, met
    /// with the boundary's hull. The axial coordinate takes no widening
    /// at all, and a face whose loop closes in the chart holds no apex,
    /// so the window is the rims' `[z0, z1]`; the hull clips the
    /// frustum's ring to the rims' own arcs.
    ///
    /// Both rims are circles PERPENDICULAR to the axis, so their
    /// axial image is a point and the window is exactly `[z0, z1]`
    /// whatever the azimuth span — which is what makes this row a
    /// formula in the fixture's own parameters.
    #[test]
    fn the_cone_arms_box_is_exactly_the_construction_its_rule_states() {
        let pad = pad();
        for &alpha_deg in &[10.0_f64, 30.0, 70.0] {
            let alpha = alpha_deg.to_radians();
            for &scale in &[0.002, 1.0, 40.0] {
                for span_deg in [30.0_f64, 170.0, 200.0, 350.0] {
                    let (z0, z1) = (0.4 * scale, 1.0 * scale);
                    let (r0, r1) = (z0 * alpha.tan(), z1 * alpha.tan());
                    let span = span_deg.to_radians();
                    let (body, face) = cone_wall(alpha, 0.0, span, z0, z1);
                    let b = face_box(&body, face, pad, witness_band());
                    // The frustum met with the boundary's hull: the two
                    // rims' arc extremes (the seams run between them),
                    // which the frustum's far ring holds.
                    let (cos_lo, cos_hi) = arc_extremes(span, &f64::cos, &[core::f64::consts::PI]);
                    let (sin_lo, sin_hi) = arc_extremes(
                        span,
                        &f64::sin,
                        &[
                            core::f64::consts::FRAC_PI_2,
                            3.0 * core::f64::consts::FRAC_PI_2,
                        ],
                    );
                    let (lo, hi) = (|c: f64| (r0 * c).min(r1 * c), |c: f64| (r0 * c).max(r1 * c));
                    agrees_with_the_rule(
                        &b,
                        &Aabb {
                            min_x: lo(cos_lo) - pad,
                            min_y: lo(sin_lo) - pad,
                            min_z: z0 - pad,
                            max_x: hi(cos_hi) + pad,
                            max_y: hi(sin_hi) + pad,
                            max_z: z1 + pad,
                        },
                        scale,
                        &format!("the cone arm (α = {alpha_deg}°, span = {span_deg}°)"),
                    );
                }
            }
        }
    }

    /// The torus arm, against the whole torus. Like the ball's, this
    /// arm reads nothing from the boundary, so the honest locus to
    /// sample is every point of the tube — at a TILTED axis too,
    /// which is where the perpendicular half-extent
    /// `(R + r)·√(1 − aᵢ²) + r·|aᵢ|` is doing work rather than
    /// collapsing to `R + r`.
    #[test]
    fn a_toruss_whole_locus_is_inside_its_box() {
        for &(major, minor) in &[(2.0, 0.5), (0.01, 0.004), (60.0, 12.0)] {
            for axis in [Vec3::unit_z(), Vec3::new(1.0, 2.0, 3.0).normalize()] {
                let center = Point3::new(0.3 * major, -0.2 * major, 0.1 * major);
                let (u_ref, _) = axis.orthonormal_basis();
                let v_ref = axis.cross(u_ref);
                let (mut body, face) = arc_sector(major, core::f64::consts::PI);
                relabel(
                    &mut body,
                    face,
                    Surface::Torus {
                        frame: geom::Frame::new(center, axis, u_ref),
                        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
                    },
                );
                let b = face_box(&body, face, pad(), witness_band());
                for i in 0..=48 {
                    let theta = 2.0 * core::f64::consts::PI * f64::from(i) / 48.0;
                    let radial = u_ref * theta.cos() + v_ref * theta.sin();
                    for j in 0..=48 {
                        let phi = 2.0 * core::f64::consts::PI * f64::from(j) / 48.0;
                        let p = center
                            + radial * (major + minor * phi.cos())
                            + axis * (minor * phi.sin());
                        assert!(
                            holds(&b, p),
                            "torus point (θ = {theta}, φ = {phi}) left the box \
                             (R = {major}, r = {minor}, axis {axis:?}): {b:?}"
                        );
                    }
                }
            }
        }
    }

    /// The window of a torus face's outer-loop rectangle, folded with no
    /// reading of its side: `face_box` reaches the same fold
    /// ([`face_window_steps`], [`window_over`]) through
    /// `bounded_chart_window`.
    fn read_window(
        body: &Body<f64>,
        face: FaceKey,
        major: f64,
        minor: f64,
    ) -> Option<(geom::cover::ParamWindow<f64>, geom::cover::ParamWindow<f64>)> {
        window_over(
            &face_window_steps(body, face),
            ChartChannels::ring(major, minor),
            band_allowance(),
        )
        .and_then(|w| w.rectangle())
    }

    /// The allowance the face cover's torus arm hands the window at
    /// [`witness_band`].
    fn band_allowance() -> RowAllowance<f64> {
        RowAllowance::decided_within(witness_band().zero_width())
    }

    /// **A torus face's window is widened by the band its rows were
    /// certified on, and by nothing their certificates measured.** The
    /// wall's rows are exact harmonic images, so what they measured is
    /// orders below the band: each window end is the rows' hull end moved
    /// out by `π·ε/ρ` exactly, and the face cover, which is handed the
    /// band alone, grows with it. A cover that widened by the measured
    /// envelopes would give one box at both bands.
    #[test]
    fn a_torus_faces_window_is_widened_by_the_band_and_not_by_what_its_rows_measured() {
        use core::f64::consts::PI;
        let (major, minor) = (2.0, 0.5);
        let (body, face) = torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            major,
            minor,
            (0.3, 1.9),
            (-0.7, 0.8),
        );
        let eps = witness_band().zero();
        let measured = body
            .pcurves
            .values()
            .map(|row| row.certificate().envelope)
            .fold(0.0, f64::max);
        assert!(
            measured < 1e-3 * eps,
            "the fixture's rows measured {measured}, which is not far below the band's {eps}"
        );
        let steps = face_window_steps(&body, face);
        let ring = ChartChannels::ring(major, minor);
        let (hu, hv) = window_over(&steps, ring, RowAllowance::none())
            .and_then(|w| w.rectangle())
            .expect("the wall's hull");
        let (u, v) = read_window(&body, face, major, minor).expect("the wall windows");
        let (su, sv) = (PI * eps / (major - minor), PI * eps / minor);
        for (what, got, want) in [
            ("u lo", u.lo, hu.lo - su),
            ("u hi", u.hi, hu.hi + su),
            ("v lo", v.lo, hv.lo - sv),
            ("v hi", v.hi, hv.hi + sv),
        ] {
            assert!(
                got.to_bits() == want.to_bits(),
                "the {what} window end is {got}, the hull's moved out by the band's slack {want}"
            );
        }
        // Through the cover's own door: a band of a millimetre, inside
        // the guard and far above every ε, moves the wall's box where its
        // `u = 1.9` end sets it.
        let coarse = Band::new(1e-3, 1e-2).unwrap();
        let fine = face_box(&body, face, 0.0, witness_band());
        let wide = face_box(&body, face, 0.0, coarse);
        let moved = (major + minor) * 1.9_f64.sin() * (PI * (1e-3 - eps) / (major - minor));
        assert!(
            ((fine.min_x - wide.min_x) - moved).abs() < 0.01 * moved,
            "the cover's box did not grow with the band it was handed: \
             min_x {} at ε, {} at a millimetre, where the window's slack moves it by {moved}",
            fine.min_x,
            wide.min_x
        );
    }

    /// A torus face bounded by two LONE full-meridian circles
    /// (outer + ring, no seam parallel) — **the R1 review arm's
    /// P6 fixture**, adopted as the row for the class it found; the
    /// seed takes the torus first, so each circle `mef` mints names
    /// the two faces it bounds.
    ///
    /// Both orientations give the SAME stored pcurves and the SAME
    /// hull, yet they denote complementary annuli, so that hull
    /// cannot contain both. Tier-1/2 validate and the mint accept
    /// the body; no kernel door mints one.
    fn lone_circle_annulus(forward: bool) -> (Body<f64>, FaceKey) {
        let (center, axis, u_ref, major, minor) =
            (Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), 2.0, 0.5);
        let (u0, u1) = (0.0, 22.0_f64.to_radians());
        let v_ref = axis.cross(u_ref);
        let e = |u: f64| u_ref * u.cos() + v_ref * u.sin();
        let on =
            |u: f64, v: f64| center + e(u) * (major + minor * v.cos()) + axis * (minor * v.sin());
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(on(u0, 0.0), geom_brep::FaceSense::ALONG).unwrap();
        let torus = body.add_surface(Surface::Torus {
            frame: geom::Frame::new(center, axis, u_ref),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        });
        // The seed wears the torus before any circle is minted on it:
        // each circle's description names the torus and its cap's plane,
        // the two faces `mef` gives it.
        body.set_face_surface(
            seed.face,
            FaceSurface::Shared {
                key: torus,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the seed face is the torus annulus");
        let meridian = |body: &mut Body<f64>,
                        u: f64|
         -> (EdgeCurveSpec<f64>, crate::geometry::SurfaceKey) {
            let spine = center + e(u) * major;
            let plane = Surface::Plane {
                frame: geom::Frame::new(center, axis.cross(e(u)), e(u)),
            };
            let pk = body.add_surface(plane);
            let ax = if forward {
                e(u).cross(axis)
            } else {
                axis.cross(e(u))
            };
            (
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(torus, pk),
                        selector: geom_brep::CurveSelector::Witness(on(u, core::f64::consts::PI)),
                    },
                    carrier: geom_brep::StatedCurve::new(Curve3::circle(
                        spine,
                        ax,
                        geom_core::Size::fixture(minor),
                        e(u),
                    )),
                    param_start: 0.0,
                    param_end: core::f64::consts::TAU,
                },
                pk,
            )
        };
        let (m0, cap0_plane) = meridian(&mut body, u0);
        let cap0 = body
            .mef(
                MefSite::Lone {
                    r#loop: seed.r#loop,
                },
                m0,
                FaceSurface::Shared {
                    key: cap0_plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                Tol::witness(),
            )
            .expect("mef Lone: the circular edge at u0");
        let eq_plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(center, axis, u_ref),
        });
        let strut_spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(torus, eq_plane),
                selector: geom_brep::CurveSelector::Witness(on((u0 + u1) * 0.5, 0.0)),
            },
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                center,
                axis,
                geom_core::Size::fixture(major + minor),
                u_ref,
            )),
            param_start: u0,
            param_end: u1,
        };
        let strut = body
            .mev(
                MevSite::Fan {
                    he1: cap0.he_plus,
                    he2: cap0.he_plus,
                },
                on(u1, 0.0),
                strut_spec,
                Tol::witness(),
            )
            .expect("mev strut along the outer equator to u1");
        let (m1, cap1_plane) = meridian(&mut body, u1);
        let _cap1 = body
            .mef(
                MefSite::Chords {
                    he1: strut.he_minus,
                    he2: strut.he_minus,
                },
                m1,
                FaceSurface::Shared {
                    key: cap1_plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                Tol::witness(),
            )
            .expect("mef Chords self-loop: the circular edge at u1");
        body.kemr(strut.he_plus, strut.he_minus)
            .expect("kemr: the strut dies and the u1 circle becomes a ring");
        (body, seed.face)
    }

    /// **The two guards, on the fixture that needs them.** A face of
    /// lone full circles gets NO window in either orientation, and its
    /// box is exactly the whole tube — which contains both annuli, as
    /// no windowed box could.
    ///
    /// The fixture and its measurement are the R1 review arm's (P6);
    /// what it found is that the hull `[0, 22°] × [0, 2π]` leaves 1591
    /// of 1681 sampled surface points outside the box in the
    /// complementary orientation. Both guards fire here — the face
    /// carries a RING, and each loop WRAPS the `v` channel — so either
    /// alone would close it, and the row asserts the outcome rather
    /// than which guard spoke.
    #[test]
    fn a_torus_face_of_lone_circle_loops_gets_no_window() {
        let (major, minor) = (2.0, 0.5);
        let (center, axis, u_ref) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let v_ref = axis.cross(u_ref);
        for forward in [true, false] {
            let (mut body, face) = lone_circle_annulus(forward);
            crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
            assert!(
                body.get_face(face).unwrap().rings.len() == 1,
                "the fixture's face carries the ring the guard is about"
            );
            assert!(
                read_window(&body, face, major, minor).is_none(),
                "a face of lone full circles must get no window (forward={forward})"
            );
            // **Each guard, separately.** On this face both fire, so
            // the assertion above outlives either one; these two pin
            // them one at a time, on real caches.
            let steps = face_window_steps(&body, face);
            assert!(
                window_over(
                    &[steps[0].clone()],
                    ChartChannels::ring(major, minor),
                    band_allowance()
                )
                .is_none(),
                "the WRAP guard alone must refuse the outer loop, which closes by \
                 going once round `v` (forward={forward})"
            );
            let (wall, wall_face) =
                torus_wall(center, axis, u_ref, major, minor, (0.3, 1.9), (-0.7, 0.8));
            let ok = face_window_steps(&wall, wall_face);
            assert!(
                window_over(
                    &[ok[0].clone()],
                    ChartChannels::ring(major, minor),
                    band_allowance()
                )
                .is_some(),
                "that same wall windows as ONE loop"
            );
            assert!(
                window_over(
                    &[ok[0].clone(), ok[0].clone()],
                    ChartChannels::ring(major, minor),
                    band_allowance()
                )
                .is_none(),
                "the RING guard alone must refuse it as TWO — a second loop can be \
                 pinned on another branch, and the hull would bound neither"
            );
            let b = face_box(&body, face, pad(), witness_band());
            // `|axis × ê|` off the other two components: `1 − a²` cancels
            // where the axis is near `ê`.
            let reach = |a: f64, b: f64, c: f64| (major + minor) * b.hypot(c) + minor * a.abs();
            agrees_with_the_rule(
                &b,
                &Aabb {
                    min_x: center.x - reach(axis.x, axis.y, axis.z) - pad(),
                    min_y: center.y - reach(axis.y, axis.z, axis.x) - pad(),
                    min_z: center.z - reach(axis.z, axis.x, axis.y) - pad(),
                    max_x: center.x + reach(axis.x, axis.y, axis.z) + pad(),
                    max_y: center.y + reach(axis.y, axis.z, axis.x) + pad(),
                    max_z: center.z + reach(axis.z, axis.x, axis.y) + pad(),
                },
                major,
                &format!("the lone-circle face's box (forward={forward})"),
            );
            // Both annuli, and the box holds them both — which is the
            // whole reason no window may be claimed here.
            for (lo, hi) in [
                (0.0, 22.0_f64.to_radians()),
                (22.0_f64.to_radians(), core::f64::consts::TAU),
            ] {
                for i in 0..=40 {
                    let u = lo + (hi - lo) * f64::from(i) / 40.0;
                    let radial = u_ref * u.cos() + v_ref * u.sin();
                    for j in 0..=40 {
                        let v = core::f64::consts::TAU * f64::from(j) / 40.0;
                        let p =
                            center + radial * (major + minor * v.cos()) + axis * (minor * v.sin());
                        assert!(holds(&b, p), "the whole tube must hold both annuli: {p:?}");
                    }
                }
            }
        }
    }

    /// **A face whose caches are a MIX abandons the window** rather
    /// than narrowing to the half it can read. One half-edge's cache
    /// is dropped from an otherwise fully cached fixture; the window
    /// must go, not shrink.
    #[test]
    fn a_partly_cached_torus_face_gets_no_window() {
        let (major, minor) = (2.0, 0.5);
        let (u, v) = ((0.3, 1.9), (-0.7, 0.8));
        let (mut body, face) = torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            major,
            minor,
            u,
            v,
        );
        let full = read_window(&body, face, major, minor).expect("the intact fixture windows");
        let LoopBoundary::Cycle { first } = body
            .get_loop(body.get_face(face).unwrap().outer)
            .unwrap()
            .boundary
        else {
            panic!("the fixture's face has a cycle")
        };
        let dropped = body.loop_cycle(first).unwrap()[1];
        body.pcurves.remove(dropped);
        assert!(
            read_window(&body, face, major, minor).is_none(),
            "a face with a MIX of cached and uncached half-edges must abandon the window, \
             not narrow to {full:?}"
        );
        let b = face_box(&body, face, pad(), witness_band());
        // Its axis is `ẑ`.
        let (across, along) = (major + minor, minor);
        agrees_with_the_rule(
            &b,
            &Aabb {
                min_x: -across - pad(),
                min_y: -across - pad(),
                min_z: -along - pad(),
                max_x: across + pad(),
                max_y: across + pad(),
                max_z: along + pad(),
            },
            major,
            "the partly cached face's box",
        );
    }

    /// **The window's slack, and the bound it holds under.** The
    /// slack is the chord bound, `π·a/(R − r)` in `u` and `π·a/r` in
    /// `v` at an allowance `a`, and an allowance past `r/2` or
    /// `(R − r)/2` gets NO window. At the guard's edge the slack still
    /// holds the angle a chord of `2a` spans, `2·asin(a/ρ)`, which the
    /// arc-length slack `2a/ρ` falls short of by 4.7%.
    ///
    /// The guard is unobservable on any minted fixture (a ring's radii
    /// are decided at least `K·ε`, and the allowance is at most `ε`),
    /// so the row plants the large allowance directly on the function
    /// that owns it.
    #[test]
    fn a_torus_windows_slack_is_guarded_by_the_bound_it_rests_on() {
        use core::f64::consts::PI;
        let (major, minor) = (2.0, 0.5);
        let slack = |envelope: f64, major: f64, minor: f64| {
            let ring = ChartChannels::ring(major, minor);
            Some((
                chord_slack(envelope, ring.u?)?,
                chord_slack(envelope, ring.v?)?,
            ))
        };
        let (su, sv) = slack(1e-9, major, minor).expect("a certified envelope");
        assert!((su - PI * 1e-9 / (major - minor)).abs() < 1e-24, "{su:?}");
        assert!((sv - PI * 1e-9 / minor).abs() < 1e-24, "{sv:?}");
        // At the guard's edge on both channels at once (`R − r = r`).
        let edge = 0.25 * (1.0 - 1e-12);
        let (su, sv) = slack(edge, 1.0, 0.5).expect("inside both guards");
        for (what, slack, rho) in [("u", su, 0.5), ("v", sv, 0.5)] {
            let spanned = 2.0 * (edge / rho).asin();
            assert!(
                slack >= spanned,
                "the {what} slack {slack} holds the chord's angle {spanned}"
            );
        }
        // Past the tube bound `r/2`, and past the ring bound
        // `(R − r)/2`, in turn — each alone must refuse.
        assert!(slack(minor * 0.5 + 1e-9, major, minor).is_none());
        assert!(
            slack((major - minor) * 0.5 + 1e-9, major, major - 1e-3).is_none(),
            "the ring bound refuses on its own"
        );
    }

    /// **The COMPOSED answer against ground truth** — the window read
    /// AND the extent, end to end on a real Euler-built body, checked
    /// against the face's own locus and the §Geometry oracle rather
    /// than against the read that produced it: the box holds the locus,
    /// and each side IS the oracle's extreme to within the window's
    /// slack at the band.
    ///
    /// The ceiling rows restate the construction; this one does not
    /// look at it at all.
    ///
    /// It does not guard the allowance: the fixture's rows sit `1e-15`
    /// off their carriers, so the box holds its locus at any allowance,
    /// and the row passes with the window widened by nothing and with
    /// it widened by the rows' own envelopes. The allowance is guarded
    /// by `a_torus_faces_window_is_widened_by_the_band_and_not_by_what_its_rows_measured`
    /// here and, for the clearance engine's reading, by
    /// `the_depth_gaps_cover_holds_a_torus_face_whose_rows_sit_half_an_eps_off`.
    #[test]
    fn a_real_torus_faces_box_holds_its_locus_and_stays_near_the_oracle() {
        test_utils::kernel_limit::pinned_row(
            geom_core::Tol::witness().eps(),
            &[],
            "a_real_torus_faces_box_holds_its_locus_and_stays_near_the_oracle",
            || {
                let (major, minor) = (5.0, 0.06);
                let (center, axis, u_ref) = (
                    Point3::new(-major, 0.0, 0.0),
                    Vec3::new(0.0, -1.0, 0.0),
                    Vec3::unit_x(),
                );
                let v_ref = axis.cross(u_ref);
                let (u, v) = ((0.0, 22.0_f64.to_radians()), (-1.1, 2.4));
                let (body, face) = torus_wall(center, axis, u_ref, major, minor, u, v);
                let b = face_box(&body, face, 0.0, witness_band());
                for i in 0..=80 {
                    let uu = u.0 + (u.1 - u.0) * f64::from(i) / 80.0;
                    let radial = u_ref * uu.cos() + v_ref * uu.sin();
                    for j in 0..=80 {
                        let vv = v.0 + (v.1 - v.0) * f64::from(j) / 80.0;
                        let p = center
                            + radial * (major + minor * vv.cos())
                            + axis * (minor * vv.sin());
                        assert!(
                            holds(&b, p),
                            "the face's own locus left its box at ({uu}, {vv})"
                        );
                    }
                }
                // How far the band's slack moves a point of the tube,
                // `(R + r)·π·ε/(R − r)` round the axis and `r·π·ε/r`
                // round the tube, and the extent's rounding.
                let eps = witness_band().zero();
                let tight =
                    core::f64::consts::PI * eps * ((major + minor) / (major - minor) + 1.0) + 1e-12;
                for (e, lo, hi) in [
                    (Vec3::unit_x(), b.min_x, b.max_x),
                    (Vec3::unit_y(), b.min_y, b.max_y),
                    (Vec3::unit_z(), b.min_z, b.max_z),
                ] {
                    let (o_lo, o_hi) = torus_oracle(center, axis, u_ref, major, minor, (u, v), e);
                    assert!(
                        lo <= o_lo + 1e-12 && hi >= o_hi - 1e-12,
                        "the box must contain the exact extremes along {e:?}"
                    );
                    assert!(
                        (lo - o_lo).abs() <= tight && (hi - o_hi).abs() <= tight,
                        "and be them to within {tight} along {e:?}: [{lo}, {hi}] against \
                         [{o_lo}, {o_hi}]"
                    );
                }
            },
        );
    }

    /// The chart windows the torus rows sweep: `u` spans of 22°,
    /// 100°, 200°, 350° and the full turn, against `v` spans of 60°,
    /// 200° and the full turn, each placed off the seam so no row
    /// passes by symmetry.
    fn torus_windows() -> Vec<((f64, f64), (f64, f64))> {
        let d = |x: f64| x.to_radians();
        let mut out = Vec::new();
        for us in [
            d(22.0),
            d(100.0),
            d(200.0),
            d(350.0),
            core::f64::consts::TAU,
        ] {
            for vs in [d(60.0), d(200.0), core::f64::consts::TAU] {
                out.push(((d(37.0), d(37.0) + us), (d(-71.0), d(-71.0) + vs)));
            }
        }
        out
    }

    /// The periodic distance from `x` to the window `[lo, hi]` —
    /// zero when `x` is inside it, and otherwise the shorter way round
    /// to an end. The oracle's `δ_u`, `δ_v`.
    fn dist_tau(x: f64, lo: f64, hi: f64) -> f64 {
        let tau = core::f64::consts::TAU;
        if (x - lo).rem_euclid(tau) <= hi - lo {
            return 0.0;
        }
        let to = |e: f64| {
            let d = (x - e).rem_euclid(tau);
            d.min(tau - d)
        };
        to(lo).min(to(hi))
    }

    /// **The §Geometry ORACLE**: the exact extremes of `e·S` over the
    /// chart rectangle, in closed form, spelled from the geometry
    /// rather than from the patch cover's [`Cover::support`]: what the
    /// rows measure the lanes against, and not what any lane computes.
    ///
    /// At fixed `v`, `f = e·c + (R + r cos v)·a(u) + r sin v·e_n` is
    /// affine in `a(u) = |e_⊥|·cos(u − u*)` with POSITIVE slope
    /// (`R + r cos v > 0` on a ring torus), so `max_u f` sits at
    /// `a_max = |e_⊥|·cos δ_u`; then `g(v) = R·a_max + r·A·cos(v − φ)`
    /// with `A = hypot(a_max, e_n)` and `φ = atan2(e_n, a_max)`, whose
    /// window extreme is at the `v` nearest `φ` (nearest `φ + π` for
    /// the minimum, with `a_min` in place of `a_max`).
    fn torus_oracle(
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        major: f64,
        minor: f64,
        ((u0, u1), (v0, v1)): ((f64, f64), (f64, f64)),
        e: Vec3<f64>,
    ) -> (f64, f64) {
        let v_ref = axis.cross(u_ref);
        let e_n = e.dot(axis);
        let perp = (e - axis * e_n).norm();
        let u_star = e.dot(v_ref).atan2(e.dot(u_ref));
        let base = (center - Point3::origin()).dot(e);
        let extreme = |a: f64, want_max: bool| {
            let amp = a.hypot(e_n);
            let phi = e_n.atan2(a);
            let near = if want_max {
                phi
            } else {
                phi + core::f64::consts::PI
            };
            let c = dist_tau(near, v0, v1).cos();
            if want_max {
                base + major * a + minor * amp * c
            } else {
                base + major * a - minor * amp * c
            }
        };
        let a_max = perp * dist_tau(u_star, u0, u1).cos();
        let a_min = -perp * dist_tau(u_star + core::f64::consts::PI, u0, u1).cos();
        (extreme(a_min, false), extreme(a_max, true))
    }

    /// The arm's construction over a chart window, at an `f64` point
    /// description: the chart patch met with the whole tube.
    fn window_box(
        (center, axis, u_ref): (Point3<f64>, Vec3<f64>, Vec3<f64>),
        (major, minor): (f64, f64),
        (u, v): ((f64, f64), (f64, f64)),
    ) -> Aabb {
        whole_tube((center, axis, u_ref), (major, minor))
            .meet(
                Cover::patch(
                    &geom::Frame::new(center, axis, u_ref),
                    (major, minor),
                    ParamWindow::new(u.0, u.1),
                    ParamWindow::new(v.0, v.1),
                )
                .unwrap(),
            )
            .aabb(0.0)
    }

    /// The whole tube's cover, the torus arm's carrier term.
    fn whole_tube(
        (center, axis, u_ref): (Point3<f64>, Vec3<f64>, Vec3<f64>),
        (major, minor): (f64, f64),
    ) -> Cover<f64> {
        Cover::tube(&geom::Frame::new(center, axis, u_ref), major, minor).unwrap()
    }

    /// The rounding a closed-form side may carry: a few ulps of the
    /// largest term it sums, the centre's coordinate and the two radii.
    fn rounding(center: Point3<f64>, major: f64, minor: f64) -> f64 {
        let c = center.x.abs().max(center.y.abs()).max(center.z.abs());
        16.0 * f64::EPSILON * (c + major + minor)
    }

    /// **The locus row.** Every point of a dense grid over the chart
    /// rectangle, its edges and corners included, is inside the box the
    /// arm's construction gives it, padded by rounding alone, swept
    /// over the window shapes, three `(R, r)` and two axes.
    ///
    /// The closed form IS the support, so the grid's extreme points sit
    /// on the box's faces and nothing but rounding separates them: a
    /// boundary-hull-only box (a window holding a pole of some
    /// coordinate loses the bulge), a best azimuth read at the wrong
    /// latitude, a dropped radius term or a crest read on the wrong
    /// side of a window end each put grid points outside.
    #[test]
    fn a_torus_windows_locus_is_inside_its_box() {
        for &(major, minor) in &[(2.0, 0.5), (0.01, 0.004), (60.0, 12.0)] {
            for axis in [Vec3::unit_z(), Vec3::new(1.0, 2.0, 3.0).normalize()] {
                let center = Point3::new(0.3 * major, -0.2 * major, 0.1 * major);
                let (u_ref, _) = axis.orthonormal_basis();
                let v_ref = axis.cross(u_ref);
                for (u, v) in torus_windows() {
                    let b = window_box((center, axis, u_ref), (major, minor), (u, v))
                        .padded(rounding(center, major, minor));
                    let n = 64;
                    for i in 0..=n {
                        let uu = u.0 + (u.1 - u.0) * f64::from(i) / f64::from(n);
                        let radial = u_ref * uu.cos() + v_ref * uu.sin();
                        for j in 0..=n {
                            let vv = v.0 + (v.1 - v.0) * f64::from(j) / f64::from(n);
                            let p = center
                                + radial * (major + minor * vv.cos())
                                + axis * (minor * vv.sin());
                            assert!(
                                holds(&b, p),
                                "the chart point (u = {uu}, v = {vv}) of the window \
                                 {u:?}×{v:?} left the box (R = {major}, r = {minor}, \
                                 axis {axis:?}): {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **The window is TIGHT**: each side of the box is attained, to
    /// rounding, at a chart point known to be extremal, at the lily's
    /// own numbers — the 22° arc of a 5 m ring with a 0.06 m tube about
    /// `−ŷ` with `u_ref = x̂`, so `axis × u_ref = ẑ` and
    /// `S = c + (R + r·cos v)·(cos u, 0, sin u) − r·sin v·ŷ`.
    ///
    /// Over `u ∈ [0, 22°]` and every `v`: `x` is greatest at `(0, 0)`
    /// and least at `(22°, π)`, `y` is greatest at `v = −π/2` and least
    /// at `v = π/2`, and `z` is greatest at `(22°, 0)` and least, zero,
    /// all along `u = 0`. Each side is checked against `S` at that point
    /// and against the closed-form oracle, which agree; and the whole
    /// ring's box must be metres off on two sides, or the fixture is
    /// not the one this arm exists for.
    #[test]
    fn the_torus_window_box_is_attained_at_its_extremal_points() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let (major, minor) = (5.0, 0.06);
        let center = Point3::new(-major, 0.0, 0.0);
        let axis = Vec3::new(0.0, -1.0, 0.0);
        let u_ref = Vec3::new(1.0, 0.0, 0.0);
        let v_ref = axis.cross(u_ref);
        let (u, v) = ((0.0, 22.0_f64.to_radians()), (-PI, PI));
        let b = window_box((center, axis, u_ref), (major, minor), (u, v));
        let whole = whole_tube((center, axis, u_ref), (major, minor)).aabb(0.0);
        let at = |uu: f64, vv: f64| {
            center
                + (u_ref * uu.cos() + v_ref * uu.sin()) * (major + minor * vv.cos())
                + axis * (minor * vv.sin())
        };
        let tol = rounding(center, major, minor);
        let sides = [
            ("min_x", b.min_x, at(u.1, PI).x, Vec3::unit_x(), false),
            ("max_x", b.max_x, at(0.0, 0.0).x, Vec3::unit_x(), true),
            (
                "min_y",
                b.min_y,
                at(0.0, FRAC_PI_2).y,
                Vec3::unit_y(),
                false,
            ),
            (
                "max_y",
                b.max_y,
                at(0.0, -FRAC_PI_2).y,
                Vec3::unit_y(),
                true,
            ),
            ("min_z", b.min_z, at(0.0, 1.3).z, Vec3::unit_z(), false),
            ("max_z", b.max_z, at(u.1, 0.0).z, Vec3::unit_z(), true),
        ];
        for (name, got, attained, e, max) in sides {
            let (o_lo, o_hi) = torus_oracle(center, axis, u_ref, major, minor, (u, v), e);
            let oracle = if max { o_hi } else { o_lo };
            assert!(
                (got - attained).abs() <= tol,
                "{name} is {got}, the extremal point's {attained}: off by {} (rounding {tol:e})",
                got - attained
            );
            assert!(
                (got - oracle).abs() <= tol,
                "{name} is {got}, the oracle's extreme {oracle}"
            );
        }
        assert!(
            (b.min_x - whole.min_x).abs() > 3.0 && (b.max_z - whole.max_z).abs() > 3.0,
            "the whole-ring box must be ≥ 3 m off on two sides, or this fixture is not the \
             artifact the unit exists for: {b:?} vs {whole:?}"
        );
        // The full turn of `v` as the window's own span, not by symmetry.
        let full = window_box((center, axis, u_ref), (major, minor), (u, (0.0, TAU)));
        assert!(
            (full.max_y - b.max_y).abs() <= tol && (full.min_y - b.min_y).abs() <= tol,
            "a full turn of v read from either start: {full:?} vs {b:?}"
        );
    }

    /// **The window is the EDGE'S OWN SPAN, and it is the stored rows'
    /// `chart_box` hull** — the window reads the one harmonic span box,
    /// so a 22° patch's `u` window is 22° wide and sits where the face
    /// does, and so is the hull the mint's check 5 measures the same
    /// rows by.
    #[test]
    fn the_torus_window_is_the_edges_own_span_and_its_chart_box_hull() {
        test_utils::kernel_limit::pinned_row(
            geom_core::Tol::witness().eps(),
            &[],
            "the_torus_window_is_the_edges_own_span_and_its_chart_box_hull",
            || {
                let (major, minor) = (5.0, 0.06);
                let (u0, u1) = (0.0, 22.0_f64.to_radians());
                let (v0, v1) = (-0.4, 0.9);
                let (body, face) = torus_wall(
                    Point3::origin(),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                    major,
                    minor,
                    (u0, u1),
                    (v0, v1),
                );
                let (u, v) = read_window(&body, face, major, minor)
                    .expect("every half-edge stores a certified cache and the window reads");
                let hull = face_window_steps(&body, face)
                    .into_iter()
                    .flat_map(|lp| lp.steps)
                    .map(|step| {
                        let ((t0, t1), image, _) =
                            step.expect("every half-edge stores a certified cache");
                        image.chart_box(t0, t1)
                    })
                    .reduce(geom_brep::ChartWindow::hull)
                    .expect("the face has half-edges");
                // The slack is the band's, `π·ε/(R − r)` and `π·ε/r`; the
                // images are exact, so each end sits that far past its span
                // end and its hull end, to rounding.
                let eps = witness_band().zero();
                let (su, sv) = (
                    core::f64::consts::PI * eps / (major - minor),
                    core::f64::consts::PI * eps / minor,
                );
                for (got, span_end, boxed, slack, what) in [
                    (u.lo, u0, hull.u_min, su + 1e-12, "u lo"),
                    (u.hi, u1, hull.u_max, su + 1e-12, "u hi"),
                    (v.lo, v0, hull.v_min, sv + 1e-12, "v lo"),
                    (v.hi, v1, hull.v_max, sv + 1e-12, "v hi"),
                ] {
                    assert!(
                        (got - span_end).abs() <= slack,
                        "the {what} window end is {got}, the edge's own span end {span_end}"
                    );
                    assert!(
                        (got - boxed).abs() <= slack,
                        "the {what} window end is {got}, the rows' chart_box hull end {boxed}"
                    );
                }
            },
        );
    }

    /// **`TorusWindow`**, both halves of the rule.
    ///
    /// *Windowless* — a face whose boundary stores no certified
    /// pcurve gets `(R + r)` perpendicular to the axis and `r` along
    /// it, reading nothing from the boundary, so the trim such a
    /// fixture carries must not appear in the box at all.
    ///
    /// *Windowed* — a face whose boundary DOES store them gets the
    /// chart rectangle's closed-form extremes met with that whole tube,
    /// and nothing else: the box is the construction in the fixture's
    /// own parameters, on all six faces in both directions.
    #[test]
    fn the_torus_arms_box_is_exactly_the_construction_its_rule_states() {
        test_utils::kernel_limit::pinned_row(
            geom_core::Tol::witness().eps(),
            &[],
            "the_torus_arms_box_is_exactly_the_construction_its_rule_states",
            || {
                let pad = pad();
                for &(major, minor) in &[(2.0, 0.5), (0.01, 0.004), (60.0, 12.0)] {
                    for axis in [Vec3::unit_z(), Vec3::new(1.0, 2.0, 3.0).normalize()] {
                        let c = Point3::new(0.3 * major, -0.2 * major, 0.1 * major);
                        let u_ref = axis.orthonormal_basis().0;
                        let (mut body, face) = arc_sector(major, core::f64::consts::PI);
                        relabel(
                            &mut body,
                            face,
                            Surface::Torus {
                                frame: geom::Frame::new(c, axis, u_ref),
                                ring: geom::RingTorus::fixture(
                                    major,
                                    minor,
                                    geom_core::Tol::witness(),
                                ),
                            },
                        );
                        let b = face_box(&body, face, pad, witness_band());
                        // The tube's support along a unit row: `R·|e⊥| + r`,
                        // the room off the row read as the norm of the
                        // axis's other two components, which does not
                        // cancel near a row.
                        let reach = |_: f64, j: f64, k: f64| major * j.hypot(k) + minor;
                        let (rx, ry, rz) = (
                            reach(axis.x, axis.y, axis.z),
                            reach(axis.y, axis.z, axis.x),
                            reach(axis.z, axis.x, axis.y),
                        );
                        agrees_with_the_rule(
                            &b,
                            &Aabb {
                                min_x: c.x - rx - pad,
                                min_y: c.y - ry - pad,
                                min_z: c.z - rz - pad,
                                max_x: c.x + rx + pad,
                                max_y: c.y + ry + pad,
                                max_z: c.z + rz + pad,
                            },
                            major,
                            &format!(
                                "the windowless torus arm (R = {major}, r = {minor}, axis {axis:?})"
                            ),
                        );

                        let (u, v) = ((0.3, 1.9), (-0.7, 0.8));
                        let (body, face) = torus_wall(c, axis, u_ref, major, minor, u, v);
                        let b = face_box(&body, face, pad, witness_band());
                        // The window comes from the fixture's own caches (the
                        // fidelity row is what pins it to `[u0, u1] × [v0, v1]`);
                        // the CONSTRUCTION is restated here rather than called,
                        // through the oracle's own closed form, so this row can
                        // see a term go missing. The meet with the tube is
                        // restated too but cannot bind here: at a point
                        // description the rectangle lies inside the tube, and
                        // the meet binds only where a bracket's corners leave
                        // unit norm.
                        let (wu, wv) = read_window(&body, face, major, minor).unwrap();
                        let window = ((wu.lo, wu.hi), (wv.lo, wv.hi));
                        let side =
                            |e: Vec3<f64>| torus_oracle(c, axis, u_ref, major, minor, window, e);
                        let ((xl, xh), (yl, yh), (zl, zh)) = (
                            side(Vec3::unit_x()),
                            side(Vec3::unit_y()),
                            side(Vec3::unit_z()),
                        );
                        let want = Aabb {
                            min_x: xl.max(c.x - rx),
                            min_y: yl.max(c.y - ry),
                            min_z: zl.max(c.z - rz),
                            max_x: xh.min(c.x + rx),
                            max_y: yh.min(c.y + ry),
                            max_z: zh.min(c.z + rz),
                        }
                        .padded(pad);
                        agrees_with_the_rule(
                            &b,
                            &want,
                            major,
                            &format!(
                                "the windowed torus arm (R = {major}, r = {minor}, axis {axis:?})"
                            ),
                        );
                    }
                }
            },
        );
    }

    /// **A slab face with an unclaimable boundary edge has no census
    /// reach**: a cylinder or cone wall one of whose side generators is
    /// null scaffolding (no sound box) answers `None` from
    /// [`crate::census::face_reach`], never a box with a NaN end.
    #[test]
    fn a_slab_face_with_an_unclaimable_boundary_edge_has_no_census_reach() {
        for (what, (mut body, face)) in [
            ("cylinder", cyl_wall(1.5, 0.0, 2.4, -0.5, 1.25)),
            ("cone", cone_wall(0.5, 0.0, 2.4, 0.4, 1.0)),
        ] {
            assert!(
                crate::census::face_reach(&body, face, witness_band()).is_some(),
                "{what}: the described wall claims a reach"
            );
            let (curve, he) = body
                .edges
                .iter()
                .find_map(|(_, e)| {
                    let line = matches!(
                        body.get_curve_geom(e.curve)
                            .and_then(crate::null::CurveGeom::certified)
                            .map(|c| c.carrier()),
                        Some(Curve3::Line(_))
                    );
                    line.then_some((e.curve, e.he_plus))
                })
                .unwrap_or_else(|| panic!("{what}: a wall has a straight generator"));
            let ends = crate::null::NullEdge {
                below_end: body.half_edges[he].start,
                above_end: body.half_edge_end(he).unwrap(),
            };
            body.curves[curve] =
                crate::null::CurveGeom::NoCarrier(crate::null::NoCarrier::Null(ends));
            let reach = crate::census::face_reach(&body, face, witness_band());
            assert!(
                reach.is_none(),
                "{what}: a null generator leaves the window unclaimed, got {reach:?}"
            );
        }
    }

    /// **The frustum tracks its window.** A cone face far from the
    /// apex must be boxed as the frustum that window cuts, not as the
    /// widest ring the cone reaches inside it: the radial half-extent
    /// at the near end is the NEAR radius, and pinning it at the far
    /// one is what named a germ pair for a lily tepal seam whose
    /// exact frustum cleared the carving ball.
    ///
    /// Stated as an inequality in the fixture's own numbers so it
    /// cannot pass by being loose: the box's radial half-width must
    /// not exceed the far radius, and it must be strictly less than
    /// what a constant-radius slab over the same window would claim.
    #[test]
    fn the_cone_arm_boxes_the_frustum_not_the_widest_ring() {
        let alpha = 0.4_f64;
        let pi = core::f64::consts::PI;
        for (z0, z1) in [(2.0, 2.5), (0.1, 0.2)] {
            // A half turn about `z`, `u ∈ [0, π]`: its `x` reaches the
            // far radius at `u = 0`, its `−x` at `u = π`.
            let (body, face) = cone_wall(alpha, 0.0, pi, z0, z1);
            let b = face_box(&body, face, 0.0, witness_band());
            let far = z1 * alpha.tan();
            assert!(
                (b.max_x - far).abs() <= 1e-12,
                "[{z0}, {z1}]: the widest coordinate reach is the FAR radius {far}, got {}",
                b.max_x
            );
            assert!(
                (b.min_z - z0).abs() <= 1e-12 && (b.max_z - z1).abs() <= 1e-12,
                "[{z0}, {z1}]: the axial coordinate takes no widening, and a face whose loop \
                 closes in the chart does not reach the apex: {b:?}"
            );
            assert!(
                b.min_y >= -1e-12,
                "[{z0}, {z1}]: the half turn's box is clipped to its boundary: {b:?}"
            );
        }
    }

    // ------------------------------------------------------------------
    // The adopted conic arm: `edge_box` reads the exact arc box.
    // ------------------------------------------------------------------

    /// The one conic edge of a sector body, with its certified curve.
    fn conic_edge(body: &Body<f64>) -> (EdgeKey, &geom_brep::EdgeCurve<f64>) {
        body.edges()
            .find_map(|(k, e)| {
                let c = body
                    .get_curve_geom(e.curve)
                    .and_then(crate::null::CurveGeom::certified)?;
                matches!(c.carrier(), Curve3::Circle(..) | Curve3::Ellipse(..)).then_some((k, c))
            })
            .unwrap()
    }

    /// A hand-built SPIRIC sector: one spiric arc `a → b` on the
    /// elbow's numbers (`R = 1.2`, `r = 0.225`, stand-off `d = 0.05`,
    /// the run `[0.4, 2.9]`), described as the plane × torus
    /// intersection and closed by two chords in the cap plane. The
    /// carrier is minted through the kind's deciding door.
    fn spiric_sector() -> (Body<f64>, FaceKey, EdgeKey) {
        spiric_sector_at(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            (1.2, 0.225, 0.05),
        )
    }

    /// [`spiric_sector`] about `center`, on the torus of `axis` whose
    /// cutting plane stands `d` off along `u_ref`.
    fn spiric_sector_at(
        center: Point3<f64>,
        axis: Vec3<f64>,
        u_ref: Vec3<f64>,
        (big_r, r, d): (f64, f64, f64),
    ) -> (Body<f64>, FaceKey, EdgeKey) {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let carrier = Curve3::spiric(
            center,
            axis,
            u_ref,
            geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
            d,
            band,
        )
        .unwrap();
        let foot = center + u_ref * d;
        let plane_surface = Surface::Plane {
            frame: geom::Frame::new(foot, u_ref, axis.cross(u_ref)),
        };
        let torus_surface = Surface::Torus {
            frame: geom::Frame::new(center, axis, u_ref),
            ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
        };
        let (t0, t1) = (0.4, 2.9);
        let (body, face) = conic_sector(
            plane_surface,
            torus_surface,
            carrier.clone(),
            (t0, t1),
            carrier.eval(0.5 * (t0 + t1)),
            (carrier.eval(t0), carrier.eval(t1), foot),
        );
        let edge = body
            .edges()
            .find_map(|(k, e)| {
                let c = body
                    .get_curve_geom(e.curve)
                    .and_then(crate::null::CurveGeom::certified)?;
                matches!(c.carrier(), Curve3::Spiric { .. }).then_some(k)
            })
            .unwrap();
        (body, face, edge)
    }

    /// A spiric's `f = √(ρ² − d²)` at `ρ = R + r·cos_v`, in
    /// double-double ([`Dd`]) with the radicand
    /// factored as `(ρ − d)·(ρ + d)`: accurate far below an ulp of `f`.
    /// The reference the spiric rows hold the boxes to, because it does
    /// not round the radicand the way `Curve3::eval` and the box
    /// construction both do — near the fold that rounding moves `f` by
    /// far more than an ulp.
    fn spiric_f_dd(big_r: f64, r: f64, d: f64, cos_v: f64) -> Dd {
        let rho = Dd::of(big_r) + Dd::of(r) * Dd::of(cos_v);
        ((rho - Dd::of(d)) * (rho + Dd::of(d))).sqrt()
    }

    /// [`spiric_f_dd`] rounded to `f64`.
    fn spiric_f_reference(big_r: f64, r: f64, d: f64, cos_v: f64) -> f64 {
        spiric_f_dd(big_r, r, d, cos_v).hi()
    }

    /// **An edge's cover holds its end vertices where they stand off its
    /// carrier.** A vertex sits on its edge's carrier only to the edge's
    /// certification residual, so a straight edge's region is the segment
    /// between its two ends, and a curved one's its carrier's cover over its
    /// span hulled with them ([`edge_cover_of`]).
    /// Here the ends of a unit segment and of a quarter circle stand
    /// `3e-11` off their carriers, across their plane: the box read off
    /// the edge's cover holds both, where the carrier's cover alone
    /// ([`arc_cover`]) holds neither.
    #[test]
    fn an_edges_cover_holds_its_vertices_off_its_carrier() {
        let off = 3e-11;
        let n = Vec3::new(0.0, 0.0, 1.0);
        let at = Point3::new(1.0, 2.0, 3.0);
        let line = Curve3::Line(geom::Line {
            origin: at,
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        });
        let circle = Curve3::circle(
            at,
            n,
            geom_core::Size::fixture(2.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        for (what, carrier, span) in [
            ("the segment", line, (0.0, 1.0)),
            (
                "the quarter circle",
                circle,
                (0.0, core::f64::consts::FRAC_PI_2),
            ),
        ] {
            let ends = (
                carrier.eval(span.0) + n * off,
                carrier.eval(span.1) - n * off,
            );
            let inside = |b: &Aabb, p: Point3<f64>| {
                (b.min_x..=b.max_x).contains(&p.x)
                    && (b.min_y..=b.max_y).contains(&p.y)
                    && (b.min_z..=b.max_z).contains(&p.z)
            };
            let edge = edge_cover_over(&carrier, ParamWindow::new(span.0, span.1), ends)
                .unwrap()
                .aabb(0.0);
            let bare = arc_cover(&carrier, span).unwrap().aabb(0.0);
            for p in [ends.0, ends.1] {
                assert!(
                    inside(&edge, p),
                    "{what}: the edge's box {edge:?} misses its end {p:?}"
                );
                assert!(
                    !inside(&bare, p),
                    "{what}: the carrier's box holds {p:?} already"
                );
            }
        }
    }

    /// **The spiric arm of `edge_box`, and the census's reach twin,
    /// contain the arc** — the two readers of a spiric edge's cover,
    /// each executed on the hand-built sector over its window
    /// `[0.4, 2.9]`, which is what the cover claims, with no slack on
    /// either: each sample is the elbow's point
    /// `(d, f(v), r·sin v)` with `f` from [`spiric_f_reference`], not
    /// `Curve3::eval`, whose rounding of the radicand is the box's own.
    #[test]
    fn the_spiric_edge_box_and_reach_contain_a_dense_sample() {
        let (body, face, edge) = spiric_sector();
        let (big_r, r, d) = (1.2, 0.225, 0.05);
        let b = edge_box(&body, edge, 0.0);
        let (lo, hi) = crate::census::face_reach(&body, face, witness_band()).unwrap();
        let (t0, t1) = (0.4, 2.9);
        for i in 0..=20_000 {
            let t = t0 + (t1 - t0) * f64::from(i) / 20_000.0;
            let (sin, cos) = t.sin_cos();
            let p = Point3::new(d, spiric_f_reference(big_r, r, d, cos), r * sin);
            assert!(
                p.x >= b.min_x
                    && p.x <= b.max_x
                    && p.y >= b.min_y
                    && p.y <= b.max_y
                    && p.z >= b.min_z
                    && p.z <= b.max_z,
                "the spiric point at v = {t} ({p:?}) left the edge box {b:?}"
            );
            assert!(
                p.x >= lo.x
                    && p.x <= hi.x
                    && p.y >= lo.y
                    && p.y <= hi.y
                    && p.z >= lo.z
                    && p.z <= hi.z,
                "the spiric point at v = {t} ({p:?}) left the face reach {lo:?}..{hi:?}"
            );
        }
    }

    /// The admitted spirics the near-fold rows box: the elbow, the
    /// review's fold and its fat torus (`r/R = 0.9` at `R = 10⁴`), and a
    /// grid at scales 10 and 100 m, `r/R` from 0.02 to the fat 0.5 and
    /// 0.9, whose inner
    /// equator stands `k·escalate` inside the cutting plane for `k` from
    /// just past the deciding door's floor up to far from it. Each as
    /// `(what, R, r, d)`, on the torus of axis `ẑ` about the origin cut
    /// along `x̂`, so the exact box is `x = d`, `y ∈ [f_min, f_max]`,
    /// `z ∈ [−r, r]`. A grid point the door does not admit at this ε is
    /// left out; the row that reads this asserts how many are left.
    fn admitted_spirics(band: Band) -> Vec<(String, f64, f64, f64)> {
        let mut out = vec![
            ("the elbow".to_string(), 1.2, 0.225, 0.05),
            (
                "the review's fold".to_string(),
                788.172_981_855_614_4,
                5.350_502_372_890_727,
                782.822_479_472_187_4,
            ),
            ("the review's fat torus".to_string(), 1e4, 9e3, 1e3 - 1e-8),
        ];
        for &scale in &[10.0, 100.0] {
            for &ratio in &[0.02, 0.3, 0.5, 0.9] {
                for &k in &[1.01, 1.1, 2.0, 1e2, 1e4] {
                    let (big_r, r) = (scale, scale * ratio);
                    let d = big_r - r - k * band.escalate();
                    out.push((format!("R = {scale}, r = {r}, k = {k}"), big_r, r, d));
                }
            }
        }
        out.into_iter()
            .filter(|&(_, big_r, r, d)| {
                Curve3::spiric(
                    Point3::origin(),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                    geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
                    d,
                    band,
                )
                .is_ok()
            })
            .collect()
    }

    /// **The spiric box is its exact extremes at every admitted spiric,
    /// near the fold included, on both lanes and in `geom`'s door.** The
    /// edge's cover ([`edge_cover_of`]) read as the box lane reads it
    /// ([`Cover::aabb`]), as the census reads it ([`Cover::box_in`]), and
    /// `geom::curves::boxes::spiric_arc_aabb` are each held, with no pad,
    /// to the exact box of [`admitted_spirics`] (`f` from
    /// [`spiric_f_reference`]) within a few ulps either way
    /// (`[simple.conditioned]`: the `f64` box is the real-number box): the
    /// two cover lanes to the edge's window's box, a window holding the
    /// fold's `v = π` and the far side's `v = 0`, and `geom`'s door, which boxes the whole period, to the
    /// period's. A root of the inner radicand spelled as a difference of
    /// squares, or of `fl(R − r) − |d|`, misses `f_min` near the fold by
    /// far more.
    #[test]
    fn the_spiric_box_is_its_exact_extremes_near_the_fold() {
        let band = witness_band();
        let fixtures = admitted_spirics(band);
        let near = fixtures
            .iter()
            .filter(|(_, big_r, r, d)| big_r - r - d < 3.0 * band.escalate())
            .count();
        assert!(
            near >= 5,
            "at least five admitted spirics stand within 3·escalate of the fold, got {near}"
        );
        let u = f64::EPSILON / 2.0;
        for (what, big_r, r, d) in fixtures {
            let carrier = Curve3::spiric(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
                d,
                band,
            )
            .unwrap();
            let (t0, t1) = (-0.3, 3.3);
            let ends = (carrier.eval(t0), carrier.eval(t1));
            let cover = edge_cover_over(&carrier, ParamWindow::new(t0, t1), ends).unwrap();
            let bracketed = cover.aabb(0.0);
            let (lo, hi) = cover.box_in(&geom::cover::BoxAxes::World);
            let census = Aabb {
                min_x: lo.x,
                min_y: lo.y,
                min_z: lo.z,
                max_x: hi.x,
                max_y: hi.y,
                max_z: hi.z,
            };
            let door = geom::curves::boxes::spiric_arc_aabb(&carrier, ends.0, ends.1).unwrap();

            // The window `[−0.3, 3.3]` holds `v = 0`, `π/2` and `π`, so
            // `f` turns at its crests inside it, not at an end, whose point
            // `Curve3::eval` reads with its own rounding of the radicand:
            // `cos v` runs over `[−1, 1]` and `sin v` from `sin(−0.3)` to
            // 1. Over the period, `[−1, 1]` each.
            let f = |cos: f64| spiric_f_reference(big_r, r, d, cos);
            let window = [d, f(-1.0), r * t0.sin(), d, f(1.0), r];
            let period = [d, f(-1.0), -r, d, f(1.0), r];
            for (lane, b, exact) in [
                ("the box lane", bracketed, window),
                ("the census lane", census, window),
                ("geom's door", door, period),
            ] {
                let got = [b.min_x, b.min_y, b.min_z, b.max_x, b.max_y, b.max_z];
                for k in 0..6 {
                    let out = if k < 3 {
                        exact[k] - got[k]
                    } else {
                        got[k] - exact[k]
                    };
                    let slop = 4.0 * u * exact[k].abs();
                    assert!(
                        out.abs() <= slop,
                        "{what}, {lane}, end {k}: the box is the exact extreme {:e} to a few \
                         ulps, got {:e} ({out:e} outside)",
                        exact[k],
                        got[k]
                    );
                }
            }
        }
    }

    /// **In an aimed frame, about a centre far from the origin, the
    /// spiric box holds the arc at `Interval` and is its support to a few
    /// ulps at `f64`.** The census lane reads an edge's cover in the frame
    /// it boxes in ([`Cover::box_in`]); this row runs that read at `f64`
    /// and with `Interval` rows and data (the frame's turn enclosed rather
    /// than rounded), on tori placed `|c| ≈ 10³–10⁴` m out, near the fold
    /// and fat, under two aims that lean off every world axis. Each
    /// coordinate is held, with no pad, to the arc's own support along
    /// that row: the point `c + (d, f(v), r·sin v)` (axis `ẑ`, cut along
    /// `x̂`) dotted with the row in double-double over a dense run of `v`
    /// across the edge's window and the one extremal angle in it
    /// (`v = π`), `f` from [`spiric_f_dd`].
    /// The `Interval` box contains each; the `f64` box falls short of
    /// none by more than a few ulps of the row's scale
    /// (`[simple.conditioned]`). A construction fed the world centre
    /// rather than the frame's reds this row by the centre's whole offset.
    #[test]
    fn the_spiric_box_holds_the_arc_in_an_aimed_frame_about_a_placed_centre() {
        let band = witness_band();
        let esc = band.escalate();
        let centres = [
            Point3::new(1234.5, -2718.25, 3141.0),
            Point3::new(-9000.125, 4000.5, 7500.75),
        ];
        let aims = [Vec3::new(1.0, 2.0, 3.0), Vec3::new(-0.3, 0.8, 0.52)];
        let tori = [
            (10.0, 3.0, 7.0 - 1.01 * esc),
            (100.0, 50.0, 30.0),
            (1e3, 900.0, 100.0 - 1.1 * esc),
            (1.2, 0.225, 0.05),
        ];
        let iv = |x: f64| Interval::from_bounds(x, x);
        let ivp = |p: Point3<f64>| Point3::new(iv(p.x), iv(p.y), iv(p.z));
        let ivv = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
        let mut boxed = 0;
        for &c in &centres {
            for &aim in &aims {
                let frame = BoxAxes::aimed(
                    UnitVec3::new(aim, geom_core::test_support::StandIn::Reading, band).unwrap(),
                );
                let rows = frame.rows();
                let iframe: BoxAxes<Interval> =
                    BoxAxes::Rows([ivv(rows[0]), ivv(rows[1]), ivv(rows[2])]);
                for &(big_r, r, d) in &tori {
                    let Ok(carrier) = Curve3::spiric(
                        c,
                        Vec3::unit_z(),
                        Vec3::unit_x(),
                        geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
                        d,
                        band,
                    ) else {
                        continue;
                    };
                    boxed += 1;
                    let (t0, t1) = (2.0, 4.2);
                    let ends = (carrier.eval(t0), carrier.eval(t1));
                    let (lo, hi) = edge_cover_over(&carrier, ParamWindow::new(t0, t1), ends)
                        .unwrap()
                        .box_in(&frame);
                    let at_f64 = Aabb {
                        min_x: lo.x,
                        min_y: lo.y,
                        min_z: lo.z,
                        max_x: hi.x,
                        max_y: hi.y,
                        max_z: hi.z,
                    };
                    let icarrier = carrier.fixture_at(geom_core::lift::Stated(iv));
                    let (lo, hi) = edge_cover_over(
                        &icarrier,
                        ParamWindow::new(iv(t0), iv(t1)),
                        (ivp(ends.0), ivp(ends.1)),
                    )
                    .unwrap()
                    .box_in(&iframe);
                    let at_interval = Aabb {
                        min_x: lo.x.lo(),
                        min_y: lo.y.lo(),
                        min_z: lo.z.lo(),
                        max_x: hi.x.hi(),
                        max_y: hi.y.hi(),
                        max_z: hi.z.hi(),
                    };
                    let scale = (c - Point3::origin()).norm() + big_r + r;
                    let ulps = 16.0 * f64::EPSILON * scale;
                    let n = 4096;
                    let angles = (0..=n)
                        .map(|k| {
                            let (sin, cos) =
                                (t0 + (t1 - t0) * f64::from(k) / f64::from(n)).sin_cos();
                            (cos, sin)
                        })
                        .chain([(-1.0, 0.0)]);
                    for (cos, sin) in angles {
                        let f = spiric_f_dd(big_r, r, d, cos);
                        let p = [
                            Dd::of(c.x) + Dd::of(d),
                            Dd::of(c.y) + f,
                            Dd::of(c.z) + Dd::of(r) * Dd::of(sin),
                        ];
                        let along = |row: Vec3<f64>| {
                            (Dd::of(row.x) * p[0] + Dd::of(row.y) * p[1] + Dd::of(row.z) * p[2])
                                .hi()
                        };
                        let q = [along(rows[0]), along(rows[1]), along(rows[2])];
                        for (lane, b, slop) in
                            [("f64", at_f64, ulps), ("Interval", at_interval, 0.0)]
                        {
                            let (lo, hi) =
                                ([b.min_x, b.min_y, b.min_z], [b.max_x, b.max_y, b.max_z]);
                            for i in 0..3 {
                                assert!(
                                    lo[i] - slop <= q[i] && q[i] <= hi[i] + slop,
                                    "c = {c:?}, aim {aim:?}, torus ({big_r}, {r}, {d}), \
                                     {lane}: the arc's point at cos v = {cos} reads {:e} along \
                                     row {i}, outside the box's [{:e}, {:e}]",
                                    q[i],
                                    lo[i],
                                    hi[i]
                                );
                            }
                        }
                    }
                }
            }
        }
        assert!(
            boxed >= 12,
            "at least 12 placed, aimed spirics are boxed, got {boxed}"
        );
    }

    /// **The box lane's spiric box holds the arc near the fold, and so
    /// does `geom`'s door.** `f_min = √(ρ_min² − d²)` is the root of a
    /// radicand that vanishes at the fold. Spelled as a difference of
    /// squares, its rounding at `ρ²` scale reaches `f_min` amplified by
    /// `ρ²·u / (2·f_min)`, far more than any pad; posed as the product
    /// `(ρ − |d|)·(ρ + |d|)` with `ρ` carried as the unevaluated two-sum
    /// of `R − r` (so `s − |d|` is exact by Sterbenz), it keeps its
    /// digits. On a spiric the deciding door admits (`ρ_min − |d|` is
    /// 1.05·`escalate` at the default ε, far above it at 1e-12; every
    /// coordinate inside the session box), the arc's inner-equator point
    /// `center + u_ref·d + m·f_min` (`v = π`, inside the run) lies inside
    /// the box of the edge's cover padded by the sweep pad
    /// ([`edge_cover_over`], the construction [`edge_box`] reads: a
    /// near-fold sector does not certify), and `geom`'s unpadded door,
    /// which boxes the whole period, reaches it to a few ulps.
    ///
    /// The reference `f_min` is [`spiric_f_reference`]'s.
    #[test]
    fn the_spiric_box_holds_the_arc_near_the_fold() {
        let (big_r, r, d) = (
            788.172_981_855_614_4,
            5.350_502_372_890_727,
            782.822_479_472_187_4,
        );
        let band = witness_band();
        // Its fold margin is 1.054·escalate at the default ε: at a
        // coarser ε (the 1e-6 row) the deciding door refuses it as not
        // two ovals, and there is no spiric to box.
        let carrier = match Curve3::spiric(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
            d,
            band,
        ) {
            Ok(carrier) => carrier,
            Err(refusal) => {
                assert!(
                    matches!(refusal, geom::SpiricInvalid::NotTwoOvals)
                        && big_r - r - d < 1.1 * band.escalate(),
                    "only the fold margin may refuse the review's spiric, got {refusal:?}"
                );
                test_utils::vacuity::stood_down(
                    "review fold refused at this ε",
                    "the near-fold box at this ε (the_spiric_box_is_its_exact_extremes_\
                     near_the_fold grids its folds from this ε's escalate)",
                );
                return;
            }
        };
        let (t0, t1) = (2.0, 4.2);
        let ends = (carrier.eval(t0), carrier.eval(t1));
        let boxed = edge_cover_over(&carrier, ParamWindow::new(t0, t1), ends)
            .unwrap()
            .aabb(pad());

        let f_min = spiric_f_reference(big_r, r, d, -1.0);

        let door = geom::curves::boxes::spiric_arc_aabb(&carrier, ends.0, ends.1).unwrap();
        assert!(
            door.min_y <= f_min * (1.0 + 4.0 * f64::EPSILON),
            "geom's door reaches the arc's inner equator to a few ulps: {:e} vs {f_min:e}",
            door.min_y
        );
        assert!(
            boxed.min_y <= f_min,
            "edge_box(…, sweep_pad) must hold the arc's inner-equator point (v = π, y = \
             {f_min:e}); its min_y is {:e}, {:e} m inside it (sweep_pad {:e})",
            boxed.min_y,
            boxed.min_y - f_min,
            pad()
        );
    }

    /// The conic's frame as `(centre, a·û, b·v̂)`: coordinate `i` of a
    /// point at parameter `t` is `centre_i + (a·û)_i·cos t + (b·v̂)_i·sin t`.
    fn conic_frame(carrier: &Curve3<f64>) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
        match carrier {
            Curve3::Circle(circle) => {
                let (center, axis, u_ref) = (
                    circle.frame().origin(),
                    circle.frame().axis(),
                    circle.frame().u_ref(),
                );
                let radius = circle.radius();
                (center, u_ref * radius, axis.cross(u_ref) * radius)
            }
            Curve3::Ellipse(ellipse) => {
                let (center, axis, u_ref) = (
                    ellipse.frame().origin(),
                    ellipse.frame().axis(),
                    ellipse.frame().u_ref(),
                );
                let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                (center, u_ref * semi_u, axis.cross(u_ref) * semi_v)
            }
            other => panic!("a conic sector's rim is a conic, got {other:?}"),
        }
    }

    /// The exact range of `c + p·cos t + q·sin t` over `[t0, t1]`: the
    /// endpoints plus the extremal angle `atan2(q, p)` and its
    /// antipode wherever a `2π`-shift of one lands in the run.
    fn conic_coordinate_extremes(c: f64, p: f64, q: f64, t0: f64, t1: f64) -> (f64, f64) {
        let phi = q.atan2(p);
        arc_extremes_from(
            t0,
            t1 - t0,
            &|t: f64| c + p * t.cos() + q * t.sin(),
            &[phi, phi + core::f64::consts::PI],
        )
    }

    /// **The adversarial conic edges**: circles whose run crosses one
    /// extremal angle strictly mid-run, a near-full turn at an odd
    /// phase, a degenerate run, every one at a swept `u_ref`; and
    /// ellipses of axis ratio up to `1 / cos 89° ≈ 57` in a tilted
    /// plane, with runs crossing one, two and all four extrema. Each
    /// with the scale its tolerance is read at.
    fn adversarial_conic_sectors() -> Vec<(String, Body<f64>, f64)> {
        let tau = core::f64::consts::TAU;
        let deg = f64::to_radians;
        let mut out = Vec::new();
        for &r in &[0.001, 1.0, 250.0] {
            for &(what, start, span) in &[
                ("short", 0.0, deg(10.0)),
                // Short of a full turn by 0.02 rad: the span-winding
                // certificate's margin is `r` times the shortfall, and at
                // r = 0.001 that must clear the widest escalate band the
                // suite runs (1e-5 at ε = 1e-6) — 2e-5 does. The fixture
                // refuses from ε ≈ 3e-6 (escalate 3e-5), the decade in
                // which three of this module's older rows refuse too.
                ("near-full turn", 0.1, tau - 0.02),
                ("crosses +y mid-run", 1.4, 0.35),
                ("crosses -x mid-run", 2.9, 0.5),
                ("crosses -y mid-run", 4.5, 0.4),
                ("reflex", 0.7, deg(300.0)),
            ] {
                for phi_deg in [0.0_f64, 45.0, 137.0, 200.0] {
                    let (body, _) = circle_sector(r, start, span, deg(phi_deg));
                    out.push((format!("circle r={r} {what} u_ref at {phi_deg}°"), body, r));
                }
            }
        }
        // A degenerate run: a chord well above the band at every ε row
        // the suite runs, and an arc that moves by its sagitta only.
        for &r in &[1.0, 250.0] {
            let (body, _) = circle_sector(r, 0.3, 1e-4, deg(45.0));
            out.push((format!("circle r={r} degenerate run"), body, r));
        }
        for alpha_deg in [20.0_f64, 60.0, 80.0, 89.0] {
            let alpha = deg(alpha_deg);
            let scale = 1.0 / alpha.cos();
            for &(what, t0, t1) in &[
                ("no extremum", 0.2, 1.4),
                ("crosses +y and -x", 1.0, 4.0),
                ("crosses all four", 0.1, 6.2),
                ("degenerate run", 3.0, 3.0002),
            ] {
                let (body, _) = ellipse_sector(1.0, alpha, t0, t1);
                out.push((format!("ellipse alpha={alpha_deg}° {what}"), body, scale));
            }
        }
        out
    }

    /// **The adopted arm, soundness.** Every one of 20 000 samples of
    /// each adversarial arc lies inside its `edge_box` at zero pad, to
    /// a slack that is rounding and nothing else. This is the row a
    /// too-tight box fails, and a too-tight edge box is a soundness
    /// hole in every door that prunes on one.
    #[test]
    fn the_conic_edge_box_contains_a_dense_sample_of_adversarial_arcs() {
        test_utils::kernel_limit::pinned_row(
            geom_core::Tol::witness().eps(),
            &[],
            "the_conic_edge_box_contains_a_dense_sample_of_adversarial_arcs",
            || {
                for (what, body, scale) in adversarial_conic_sectors() {
                    let (edge, curve) = conic_edge(&body);
                    let b = edge_box(&body, edge, 0.0);
                    let (t0, t1) = curve.params();
                    let slack = 1e-12 * (1.0 + scale);
                    for i in 0..=20_000 {
                        let t = t0 + (t1 - t0) * f64::from(i) / 20_000.0;
                        let p = curve.carrier().eval(t);
                        assert!(
                            p.x >= b.min_x - slack
                                && p.x <= b.max_x + slack
                                && p.y >= b.min_y - slack
                                && p.y <= b.max_y + slack
                                && p.z >= b.min_z - slack
                                && p.z <= b.max_z + slack,
                            "{what}: the arc point at t = {t} ({p:?}) left the edge box {b:?}"
                        );
                    }
                }
            },
        );
    }

    /// **The adopted arm, ceiling.** The edge box at zero pad IS the
    /// exact extremal construction, per coordinate and per side: the
    /// endpoints, plus the coordinate's own extremum `c_i ± A_i`
    /// exactly when its angle lies in the run. No subdivision charge,
    /// no full-turn amplitude, no triangle bound — a box wider than
    /// this by more than rounding is a refusal at three of the four
    /// doors that read it.
    #[test]
    fn the_conic_edge_box_is_the_exact_extremal_construction() {
        test_utils::kernel_limit::pinned_row(
            geom_core::Tol::witness().eps(),
            &[],
            "the_conic_edge_box_is_the_exact_extremal_construction",
            || {
                for (what, body, scale) in adversarial_conic_sectors() {
                    let (edge, curve) = conic_edge(&body);
                    let b = edge_box(&body, edge, 0.0);
                    let (t0, t1) = curve.params();
                    let (c, p, q) = conic_frame(curve.carrier());
                    let tol = 1e-12 * (1.0 + scale);
                    for (name, got_lo, got_hi, ci, pi, qi) in [
                        ("x", b.min_x, b.max_x, c.x, p.x, q.x),
                        ("y", b.min_y, b.max_y, c.y, p.y, q.y),
                        ("z", b.min_z, b.max_z, c.z, p.z, q.z),
                    ] {
                        let (lo, hi) = conic_coordinate_extremes(ci, pi, qi, t0, t1);
                        assert!(
                            (got_lo - lo).abs() <= tol && (got_hi - hi).abs() <= tol,
                            "{what}: {name} is [{got_lo}, {got_hi}], the exact construction gives \
                         [{lo}, {hi}] (tolerance {tol})"
                        );
                    }
                }
            },
        );
    }

    // ------------------------------------------------------------------
    // Blinded-review probe rows (VERBS-CYLCYL PR-B, ordinal 80) — probe
    // branch only. An adversarial containment attack on the boundary
    // clip's wrap case.
    // ------------------------------------------------------------------

    /// **The clip's wrap case.** A wall window crossing azimuth 0
    /// (`u ∈ [5.9, 6.7]`, through `2π`): the boundary rims' arc boxes
    /// and the clipped face box must still contain the whole wall —
    /// the azimuth chart coordinate wraps here, which is the exact
    /// posture the "no interior extremum" argument has to survive. The
    /// census lane must agree face-for-face at the same window
    /// (pad = 0), and the box must actually BE clipped: the window
    /// reaches `+x` (cos hits 1 at `t = 2π`) but not `−x`/`±y` fully,
    /// so `min_x` must sit near `r·cos(5.9)`… clipped, not at `−r`.
    #[test]
    fn probe_wrap_window_wall_clip_is_sound_and_tight() {
        let (r, u0, u1, z0, z1) = (2.0, 5.9, 6.7, -0.25, 0.75);
        let (body, face) = cyl_wall(r, u0, u1, z0, z1);
        let pad = pad();
        let b = face_box(&body, face, pad, witness_band());
        // Soundness: dense wall samples inside.
        for i in 0..=400 {
            for j in 0..=40 {
                let u = u0 + (u1 - u0) * f64::from(i) / 400.0;
                let z = z0 + (z1 - z0) * f64::from(j) / 40.0;
                let p = Point3::new(r * u.cos(), r * u.sin(), z);
                assert!(
                    holds(&b, p),
                    "wall point (u = {u}, z = {z}) left the box: {b:?}"
                );
            }
        }
        // Tightness: the window never reaches −x (cos min there is
        // cos(5.9) ≈ 0.927), so a clip that silently kept the slab
        // (min_x = −r) fails here — and the rims' boxes are exact, so
        // the clipped face is the arc's own footprint to rounding.
        assert!(
            b.min_x >= r * (u0.cos().min(u1.cos())) - pad - 1e-9,
            "min_x {} is looser than the clipped construction",
            b.min_x
        );
        // The census mirror at the same wrap window reads the same
        // closed form for its rims, so it is this lane's box to
        // rounding (the two-lanes row's contract).
        let (lo, hi) =
            crate::census::face_reach(&body, face, witness_band()).expect("census claims the wall");
        let b0 = face_box(&body, face, 0.0, witness_band());
        for (name, gap, scale) in [
            ("min_x", b0.min_x - lo.x, lo.x),
            ("min_y", b0.min_y - lo.y, lo.y),
            ("min_z", b0.min_z - lo.z, lo.z),
            ("max_x", hi.x - b0.max_x, hi.x),
            ("max_y", hi.y - b0.max_y, hi.y),
            ("max_z", hi.z - b0.max_z, hi.z),
        ] {
            // A crest `c ± A` rounds at the scale of its terms,
            // `|c| + A ≤ |coordinate| + 2r`.
            let tol = 4.0 * f64::EPSILON * (scale.abs() + 2.0 * r);
            assert!(
                gap >= -tol && gap <= tol,
                "wrap window: the census box must be this lane's box to rounding at {name}, \
                 gap {gap}"
            );
        }
    }

    /// **An axis near a row keeps its perpendicular room.** A
    /// cylinder slab, a cone frustum or a torus (whole, or over a full
    /// chart window) whose axis is `t` off `ẑ` reaches `radius·sin t`
    /// along `z` from its axis point: the room a unit direction
    /// perpendicular to the axis has along `ẑ`. Spelled `√(1 − a_z²)`,
    /// the room cancels and is exactly zero below `t ≈ 1e-8`, so a slab
    /// of radius `1e3` at `t = 1e-8` would sit `1e-5` inside its circle
    /// along `z`: the arms' pieces read the room as a cross product's
    /// norm, or a norm of components, which does not cancel.
    #[test]
    fn an_axis_near_a_row_keeps_its_perpendicular_room() {
        let r = 1e3;
        let origin = Point3::origin();
        let band = witness_band();
        for t in [1e-12f64, 1e-9, 1e-8, 1e-7, 1e-4, 1e-2] {
            let tilted = Vec3::new(t.sin(), 0.0, t.cos());
            let unit =
                UnitVec3::new(tilted, geom_core::test_support::StandIn::Reading, band).unwrap();
            let (u_ref, _) = tilted.orthonormal_basis();
            let room = r * t.sin();
            let z = Vec3::unit_z();
            let slab = Cover::slab(origin, unit, r, ParamWindow::new(0.0, 0.0)).unwrap();
            // The cone's axis point at `h = r` is `r·cos t` up, read to
            // an ulp of `r`.
            let cone = Cover::frustum(
                origin,
                unit,
                geom::ConeSlope::fixture(1.0),
                ParamWindow::new(r, r),
            )
            .unwrap();
            let frame = geom::Frame::new(origin, tilted, u_ref);
            let tube = Cover::tube(&frame, r, 0.0).unwrap();
            let patch = Cover::patch(&frame, (r, 0.0), CoverSpan::Whole, CoverSpan::Whole).unwrap();
            for (what, reach, slack) in [
                ("the slab", slab.support(z), 0.0),
                (
                    "the frustum",
                    cone.support(z) - r * t.cos(),
                    2.0 * r * f64::EPSILON,
                ),
                ("the tube", tube.support(z), 0.0),
                ("the chart patch", patch.support(z), 0.0),
            ] {
                assert!(
                    reach >= room * (1.0 - 4.0 * f64::EPSILON) - slack,
                    "{what}, tilt {t:e}: reaches {reach:e} along z from its axis point, short \
                     of the room {room:e}"
                );
            }
        }
    }

    /// **The spiric edge's reach turns with the frame**: read in frames
    /// aimed off every world axis, the first coordinate of
    /// the edge's cover's box holds `n·p` for a dense sample of the
    /// spiric edge over its span — the arm the split gate reads a spiric edge through. A
    /// world-frame row cannot see a component left unrotated here.
    #[test]
    fn the_spiric_edge_reach_holds_the_curve_in_an_aimed_frame() {
        let (body, _, edge) = spiric_sector();
        let curve = body
            .get_curve_geom(body.get_edge(edge).unwrap().curve)
            .and_then(crate::null::CurveGeom::certified)
            .unwrap();
        let band = witness_band();
        for aim in [
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.3, -0.4, 0.87),
            Vec3::new(-0.8, 0.2, 0.55),
            Vec3::new(0.6, 0.7, -0.4),
        ] {
            let n = UnitVec3::new(aim, geom_core::test_support::StandIn::Reading, band).unwrap();
            let (lo, hi) = edge_cover(&body, edge).unwrap().box_in(&BoxAxes::aimed(n));
            let (t0, t1) = curve.params();
            for i in 0..=20_000 {
                let t = t0 + (t1 - t0) * f64::from(i) / 20_000.0;
                let p = curve.carrier().eval(t);
                let along = n.get().dot(Vec3::new(p.x, p.y, p.z));
                assert!(
                    along >= lo.x - 1e-15 && along <= hi.x + 1e-15,
                    "along {aim:?}, the spiric point at v = {t} reads {along}, \
                     outside the reach [{}, {}]",
                    lo.x,
                    hi.x
                );
            }
        }
    }

    /// **The census's conic edge reach is the arc's extent in an aimed
    /// frame**: along each of a [`BoxAxes::aimed`] frame's rows, its cover's box
    /// contains 40 001 samples of the arc and sits within their spacing's
    /// bulge of them, for runs short of a half-turn to nearly a full
    /// one, from several reference directions.
    #[test]
    fn the_census_conic_edge_reach_is_the_arc_in_an_aimed_frame() {
        let band = witness_band();
        for (start, span, phi) in [
            (0.3, 2.3, 0.0),
            (-1.0, 3.0, 0.7),
            (2.0, 4.5, -1.3),
            (0.1, 6.0, 2.0),
        ] {
            let (body, _) = circle_sector(1.7, start, span, phi);
            let (edge, curve) = conic_edge(&body);
            let (t0, t1) = curve.params();
            for aim in [
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.3, -0.4, 0.87),
                Vec3::new(-0.8, 0.2, 0.55),
                Vec3::new(0.6, 0.7, -0.4),
                Vec3::new(1.0, 0.0, 0.0),
            ] {
                let n =
                    UnitVec3::new(aim, geom_core::test_support::StandIn::Reading, band).unwrap();
                let frame = BoxAxes::aimed(n);
                let rows = frame.rows();
                let (lo, hi) = edge_cover(&body, edge).unwrap().box_in(&frame);
                let (lo, hi) = ([lo.x, lo.y, lo.z], [hi.x, hi.y, hi.z]);
                let mut slo = [f64::INFINITY; 3];
                let mut shi = [f64::NEG_INFINITY; 3];
                for i in 0..=40_000 {
                    let t = t0 + (t1 - t0) * f64::from(i) / 40_000.0;
                    let p = curve.carrier().eval(t);
                    for k in 0..3 {
                        let a = rows[k].dot(Vec3::new(p.x, p.y, p.z));
                        slo[k] = slo[k].min(a);
                        shi[k] = shi[k].max(a);
                    }
                }
                for k in 0..3 {
                    assert!(
                        lo[k] <= slo[k] + 1e-14 && hi[k] >= shi[k] - 1e-14,
                        "[{start},{span},{phi}] aim {aim:?} row {k}: [{}, {}] vs samples [{}, {}]",
                        lo[k],
                        hi[k],
                        slo[k],
                        shi[k]
                    );
                    assert!(
                        slo[k] - lo[k] <= 1e-8 && hi[k] - shi[k] <= 1e-8,
                        "[{start},{span},{phi}] aim {aim:?} row {k}: loose [{}, {}] vs samples [{}, {}]",
                        lo[k],
                        hi[k],
                        slo[k],
                        shi[k]
                    );
                }
            }
        }
    }
}

/// **The chart patches the sphere and torus arms meet are their
/// rectangles' supports** ([`Cover::patch`]) on a ring torus and on a
/// sphere (`R = 0`), each against a dense grid of the rectangle's own
/// points.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rect_extent_rows {
    use core::f64::consts::PI;

    use geom::cover::{Cover, ParamWindow};
    use geom_core::{Point3, Vec3};

    /// The greatest and least of `f` over an `n × n` grid of
    /// `[a0, a1] × [b0, b1]`.
    fn sampled(
        n: usize,
        (a0, a1): (f64, f64),
        (b0, b1): (f64, f64),
        f: impl Fn(f64, f64) -> f64,
    ) -> (f64, f64) {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..=n {
            for j in 0..=n {
                let x = f(
                    a0 + (a1 - a0) * i as f64 / n as f64,
                    b0 + (b1 - b0) * j as f64 / n as f64,
                );
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        (lo, hi)
    }

    /// The patch about the origin, axis `ŷ`, `u_ref = x̂`, read either
    /// way along `e`.
    fn point_extent(
        e: Vec3<f64>,
        (major, minor): (f64, f64),
        ((u0, u1), (v0, v1)): ((f64, f64), (f64, f64)),
    ) -> (f64, f64) {
        let patch = Cover::patch(
            &geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
            (major, minor),
            ParamWindow::new(u0, u1),
            ParamWindow::new(v0, v1),
        )
        .unwrap();
        (-patch.support(-e), patch.support(e))
    }

    /// `(lo, hi)` encloses the sampled `(slo, shi)` and exceeds it by no
    /// more than the grid's own chord error `slack`.
    fn assert_support(what: &str, (lo, hi): (f64, f64), (slo, shi): (f64, f64), slack: f64) {
        assert!(
            lo <= slo + 1e-12 && hi >= shi - 1e-12,
            "{what}: [{lo}, {hi}] must enclose the samples [{slo}, {shi}]"
        );
        assert!(
            slo - lo <= slack && hi - shi <= slack,
            "{what}: [{lo}, {hi}] is looser than the samples [{slo}, {shi}] by more than {slack}"
        );
    }

    /// **A sphere's chart rectangle has its own extent along a
    /// direction**: the patch with `R = 0`, against a dense
    /// grid of the rectangle's own points, for azimuth windows from a
    /// sliver to a full turn and across the seam's period, and latitude
    /// windows that reach a pole, hold the equator, and miss it on
    /// either side, along directions from the axis to across it.
    #[test]
    fn the_sphere_rect_extent_is_the_rectangles_support_along_every_direction() {
        let r = 1.25;
        // Axis `ŷ`, `u_ref = x̂`, so `axis × u_ref = −ẑ`.
        let point =
            |u: f64, v: f64| Vec3::new(r * v.cos() * u.cos(), r * v.sin(), -r * v.cos() * u.sin());
        for u in [
            (0.0, 2.0 * PI),
            (0.2, 1.4),
            (5.5, 7.0),
            (2.0, 2.05),
            (-1.0, 3.0),
        ] {
            for v in [
                (0.6435, PI / 2.0),
                (-PI / 2.0, -0.3),
                (-0.4, 0.9),
                (0.2, 0.5),
            ] {
                for e in [
                    Vec3::new(0.0, 1.0, 0.0),
                    Vec3::new(0.3, 0.9, -0.2),
                    Vec3::new(-0.8, 0.1, 0.5),
                    Vec3::new(0.2, -0.7, 0.6),
                    Vec3::new(0.0, 0.0, -1.0),
                ] {
                    let e = e * (1.0 / e.norm());
                    let samples = sampled(300, u, v, |a, b| e.dot(point(a, b)));
                    let got = point_extent(e, (0.0, r), (u, v));
                    assert_support(
                        &format!("window {u:?} × {v:?}, e = {e:?}"),
                        got,
                        samples,
                        1e-4,
                    );
                }
            }
        }
    }

    /// **A ring torus's chart rectangle has its own extent along a
    /// direction**: against a dense grid of the rectangle's own points,
    /// for a full turn, a window that holds no crest, one across the
    /// seam's period and one wider than a turn, along tilted directions
    /// on both sides of the axis.
    #[test]
    fn the_torus_rect_extent_is_the_rectangles_support_along_every_direction() {
        let (major, minor) = (0.75, 0.25);
        // Axis `ŷ`, `u_ref = x̂`, so `axis × u_ref = −ẑ`.
        let point = |u: f64, v: f64| {
            let rho = major + minor * v.cos();
            Vec3::new(rho * u.cos(), minor * v.sin(), -rho * u.sin())
        };
        for (u, v) in [
            ((0.0, 2.0 * PI), (0.0, PI / 2.0)),
            ((1.0, 2.5), (-0.5, 2.0)),
            ((5.5, 7.0), (3.0, 4.0)),
            ((-1.0, 6.0), (2.5, 9.0)),
        ] {
            for e in [
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.3, 0.9, -0.2),
                Vec3::new(-0.8, 0.1, 0.5),
                Vec3::new(0.2, -0.7, 0.6),
                Vec3::new(0.0, 0.0, -1.0),
            ] {
                let e = e * (1.0 / e.norm());
                let samples = sampled(600, u, v, |a, b| e.dot(point(a, b)));
                let got = point_extent(e, (major, minor), (u, v));
                assert_support(
                    &format!("window {u:?} × {v:?}, e = {e:?}"),
                    got,
                    samples,
                    1e-4,
                );
            }
        }
    }
}

/// **A sphere face's box is its chart rectangle's support**, read
/// alike by both box lanes, and **a torn record under it is a torn
/// body**, on a sphere zone sheet whose boundary certifies a side.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod sphere_rect_rows {
    use geom::{Curve3, Surface};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{face_box, face_cover};
    use crate::body::Body;
    use crate::construction::{FaceSurface, MefSite, MevSite};
    use crate::entity::{EntityId, FaceKey, LoopBoundary};
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
    use geom::cover::BoxAxes;

    /// The unit sphere's zone over azimuths `[u0, u1]` and heights
    /// `[h0, h1]`: two latitude rims and two meridian arcs, each on its
    /// exact circle, described as the sphere cut by the circle's plane.
    pub(crate) fn sphere_zone_sheet(
        (u0, u1): (f64, f64),
        (h0, h1): (f64, f64),
        tol: Tol,
    ) -> (Body<f64>, FaceKey) {
        let radial = |u: f64| Vec3::new(u.cos(), u.sin(), 0.0);
        let at = |u: f64, h: f64| {
            let rho = (1.0 - h * h).sqrt();
            Point3::origin() + radial(u) * rho + Vec3::unit_z() * h
        };
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(u0, h0), geom_brep::FaceSense::ALONG).unwrap();
        let sphere = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: Surface::Sphere {
                        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let arc = |body: &mut Body<f64>, carrier: Curve3<f64>, (t0, t1): (f64, f64)| {
            let Curve3::Circle(the_circle @ geom::Circle { .. }) = carrier else {
                unreachable!("a sheet edge is a circle");
            };
            let carrier_frame = the_circle.frame();
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            let plane = body.add_surface(Surface::Plane {
                frame: geom::Frame::new(
                    center,
                    axis,
                    if axis.z.abs() > 0.5 {
                        Vec3::unit_x()
                    } else {
                        Vec3::unit_z()
                    },
                ),
            });
            let witness = carrier.mid_point(t0, t1);
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(sphere, plane),
                    selector: geom_brep::CurveSelector::Witness(witness),
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: t0,
                param_end: t1,
            }
        };
        let rim = |h: f64, ascending: bool| {
            let rho = (1.0 - h * h).sqrt();
            let centre = Point3::new(0.0, 0.0, h);
            if ascending {
                let c = Curve3::circle(
                    centre,
                    Vec3::unit_z(),
                    geom_core::Size::fixture(rho),
                    Vec3::unit_x(),
                );
                (c, (u0, u1))
            } else {
                let c = Curve3::circle(
                    centre,
                    -Vec3::unit_z(),
                    geom_core::Size::fixture(rho),
                    radial(u1),
                );
                (c, (0.0, u1 - u0))
            }
        };
        // A meridian at azimuth `u`, rising (its parameter is the
        // latitude) or falling (the negated latitude).
        let meridian = |u: f64, rising: bool| {
            let up = radial(u).cross(Vec3::unit_z());
            if rising {
                let c = Curve3::circle(
                    Point3::origin(),
                    up,
                    geom_core::Size::fixture(1.0),
                    radial(u),
                );
                (c, (h0.asin(), h1.asin()))
            } else {
                let c = Curve3::circle(
                    Point3::origin(),
                    -up,
                    geom_core::Size::fixture(1.0),
                    radial(u),
                );
                (c, (-h1.asin(), -h0.asin()))
            }
        };
        let (c, t) = rim(h0, true);
        let bottom = arc(&mut body, c, t);
        let e_b = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                at(u1, h0),
                bottom,
                tol,
            )
            .unwrap();
        let (c, t) = meridian(u1, true);
        let right = arc(&mut body, c, t);
        let e_r = body
            .mev(
                MevSite::Fan {
                    he1: e_b.he_minus,
                    he2: e_b.he_minus,
                },
                at(u1, h1),
                right,
                tol,
            )
            .unwrap();
        let (c, t) = rim(h1, false);
        let top = arc(&mut body, c, t);
        let e_t = body
            .mev(
                MevSite::Fan {
                    he1: e_r.he_minus,
                    he2: e_r.he_minus,
                },
                at(u0, h1),
                top,
                tol,
            )
            .unwrap();
        let he = body
            .find_half_edge(seed.face, e_t.vertex, e_r.vertex)
            .unwrap();
        let (c, t) = meridian(u0, false);
        let left = arc(&mut body, c, t);
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: e_b.he_plus,
                },
                left,
                FaceSurface::Shared {
                    key: sphere,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap()
            .face;
        // The boundary runs clockwise about the outward normal, so the
        // face's side of it is the sense-false one.
        body.set_face_sense(face, geom_brep::FaceSense::AGAINST)
            .unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, face)
    }

    /// The unit sphere's cap corner over azimuths `[u0, u1]` above the
    /// height `h0`: a latitude rim and two meridian arcs meeting at the
    /// north pole, each on its exact circle, described as the sphere cut
    /// by the circle's plane. The face holds the pole as a vertex at a
    /// corner, as a vertex blend's ball does.
    pub(crate) fn sphere_pole_sheet(
        (u0, u1): (f64, f64),
        h0: f64,
        tol: Tol,
    ) -> (Body<f64>, FaceKey) {
        let radial = |u: f64| Vec3::new(u.cos(), u.sin(), 0.0);
        let at = |u: f64, h: f64| {
            let rho = (1.0 - h * h).sqrt();
            Point3::origin() + radial(u) * rho + Vec3::unit_z() * h
        };
        let north = Point3::new(0.0, 0.0, 1.0);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(u0, h0), geom_brep::FaceSense::ALONG).unwrap();
        let sphere = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: Surface::Sphere {
                        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let arc = |body: &mut Body<f64>, carrier: Curve3<f64>, (t0, t1): (f64, f64)| {
            let Curve3::Circle(the_circle @ geom::Circle { .. }) = carrier else {
                unreachable!("a sheet edge is a circle");
            };
            let carrier_frame = the_circle.frame();
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            let plane = body.add_surface(Surface::Plane {
                frame: geom::Frame::new(
                    center,
                    axis,
                    if axis.z.abs() > 0.5 {
                        Vec3::unit_x()
                    } else {
                        Vec3::unit_z()
                    },
                ),
            });
            let witness = carrier.mid_point(t0, t1);
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(sphere, plane),
                    selector: geom_brep::CurveSelector::Witness(witness),
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: t0,
                param_end: t1,
            }
        };
        let rho = (1.0 - h0 * h0).sqrt();
        let rim = Curve3::circle(
            Point3::new(0.0, 0.0, h0),
            Vec3::unit_z(),
            geom_core::Size::fixture(rho),
            Vec3::unit_x(),
        );
        let bottom = arc(&mut body, rim, (u0, u1));
        let e_b = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                at(u1, h0),
                bottom,
                tol,
            )
            .unwrap();
        let meridian = |u: f64, rising: bool| {
            let up = radial(u).cross(Vec3::unit_z());
            let c = Curve3::circle(
                Point3::origin(),
                if rising { up } else { -up },
                geom_core::Size::fixture(1.0),
                radial(u),
            );
            let half = core::f64::consts::FRAC_PI_2;
            (
                c,
                if rising {
                    (h0.asin(), half)
                } else {
                    (-half, -h0.asin())
                },
            )
        };
        let (c, t) = meridian(u1, true);
        let right = arc(&mut body, c, t);
        let e_r = body
            .mev(
                MevSite::Fan {
                    he1: e_b.he_minus,
                    he2: e_b.he_minus,
                },
                north,
                right,
                tol,
            )
            .unwrap();
        let he = body
            .find_half_edge(seed.face, e_r.vertex, e_b.vertex)
            .unwrap();
        let (c, t) = meridian(u0, false);
        let left = arc(&mut body, c, t);
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: e_b.he_plus,
                },
                left,
                FaceSurface::Shared {
                    key: sphere,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap()
            .face;
        // The boundary runs clockwise about the outward normal, as the
        // zone's does, so the face's side of it is the sense-false one.
        body.set_face_sense(face, geom_brep::FaceSense::AGAINST)
            .unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, face)
    }

    /// The unit sphere's lune over azimuths `[u0, u1]`: two meridian
    /// arcs from pole to pole, each on its exact circle, described as the
    /// sphere cut by the circle's plane. The face holds both poles as
    /// vertices; the rest of the sphere is the sheet's second face.
    pub(crate) fn sphere_lune_sheet(u: (f64, f64), tol: Tol) -> (Body<f64>, FaceKey) {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        sphere_lune_sheet_on(frame, u, tol)
    }

    /// [`sphere_lune_sheet`]'s lune, its meridians about `ẑ` as there, on
    /// the unit sphere charted in `frame`: where `frame`'s axis is not
    /// `ẑ`, the chart's poles are not the lune's, and its rows are not
    /// coordinate lines.
    pub(crate) fn sphere_lune_sheet_on(
        frame: geom::Frame<f64>,
        (u0, u1): (f64, f64),
        tol: Tol,
    ) -> (Body<f64>, FaceKey) {
        let radial = |u: f64| Vec3::new(u.cos(), u.sin(), 0.0);
        let (south, north) = (Point3::new(0.0, 0.0, -1.0), Point3::new(0.0, 0.0, 1.0));
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(south, geom_brep::FaceSense::ALONG).unwrap();
        let sphere = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: Surface::Sphere {
                        frame,
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        // A meridian at azimuth `u`, rising (its parameter is the
        // latitude) or falling (the negated latitude), described as the
        // sphere cut by its plane.
        let meridian = |body: &mut Body<f64>, u: f64, rising: bool| {
            let up = radial(u).cross(Vec3::unit_z());
            let axis = if rising { up } else { -up };
            let carrier = Curve3::circle(
                Point3::origin(),
                axis,
                geom_core::Size::fixture(1.0),
                radial(u),
            );
            let plane = body.add_surface(Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_z()),
            });
            let half = core::f64::consts::FRAC_PI_2;
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(sphere, plane),
                    selector: geom_brep::CurveSelector::Witness(carrier.mid_point(-half, half)),
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: -half,
                param_end: half,
            }
        };
        let right = meridian(&mut body, u1, true);
        let e_r = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                north,
                right,
                tol,
            )
            .unwrap();
        let he = body
            .find_half_edge(seed.face, e_r.vertex, seed.vertex)
            .unwrap();
        let left = meridian(&mut body, u0, false);
        let face = body
            .mef(
                MefSite::Chords {
                    he1: he,
                    he2: e_r.he_plus,
                },
                left,
                FaceSurface::Shared {
                    key: sphere,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap()
            .face;
        // The boundary runs clockwise about the outward normal, as the
        // zone's does, so the face's side of it is the sense-false one.
        body.set_face_sense(face, geom_brep::FaceSense::AGAINST)
            .unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, face)
    }

    /// The sheet's support along unit `e`, by a dense grid of its own
    /// points: the unit sphere about the origin, polar axis `ẑ`,
    /// `u_ref = x̂`, over `u ∈ [u0, u1]` and `z ∈ [h0, h1]`.
    fn sampled_support((u0, u1): (f64, f64), (h0, h1): (f64, f64), e: Vec3<f64>) -> (f64, f64) {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        let n = 600;
        for i in 0..=n {
            let u = u0 + (u1 - u0) * f64::from(i) / f64::from(n);
            for j in 0..=n {
                let v = h0.asin() + (h1.asin() - h0.asin()) * f64::from(j) / f64::from(n);
                let x = e.dot(Vec3::new(v.cos() * u.cos(), v.cos() * u.sin(), v.sin()));
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        (lo, hi)
    }

    /// **The sheet's box is its rectangle's own support, in both
    /// lanes and in a turned frame**: along each world axis (the
    /// boolean lane's box, at no pad, and the census's reach) and along
    /// tilted aims (the census's reach in the aimed frame), the box
    /// encloses a dense grid of the sheet and exceeds it by no more than
    /// the grid's chord error. The ring of the sheet's latitudes, which
    /// the zone alone would claim, reaches `x = −ρ` and `y = −ρ`, about
    /// `0.95` past the sheet's least `x` and `y`.
    #[test]
    fn a_sphere_faces_box_is_its_chart_rectangles_support() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (u, h) = ((0.2, 1.4), (-0.3, 0.4));
        let (body, face) = sphere_zone_sheet(u, h, tol);
        let close = |what: &str, (lo, hi): (f64, f64), e: Vec3<f64>| {
            let (slo, shi) = sampled_support(u, h, e);
            assert!(
                lo <= slo + 1e-12 && hi >= shi - 1e-12,
                "{what}: [{lo}, {hi}] must enclose the sheet's [{slo}, {shi}]"
            );
            assert!(
                slo - lo <= 1e-5 && hi - shi <= 1e-5,
                "{what}: [{lo}, {hi}] is looser than the sheet's [{slo}, {shi}]"
            );
        };
        let boxed = face_box(&body, face, 0.0, band);
        let (lo, hi) = crate::census::face_reach(&body, face, band).unwrap();
        for (k, e) in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
            .into_iter()
            .enumerate()
        {
            let pick = |p: Point3<f64>| [p.x, p.y, p.z][k];
            let b = [
                (boxed.min_x, boxed.max_x),
                (boxed.min_y, boxed.max_y),
                (boxed.min_z, boxed.max_z),
            ][k];
            close(&format!("the boolean lane's box, axis {k}"), b, e);
            close(
                &format!("the census lane's reach, axis {k}"),
                (pick(lo), pick(hi)),
                e,
            );
        }
        for aim in [
            Vec3::new(0.3, 0.9, -0.2),
            Vec3::new(-0.8, 0.1, 0.5),
            Vec3::new(0.2, -0.7, 0.6),
        ] {
            let aim = aim * (1.0 / aim.norm());
            let frame = BoxAxes::aimed(
                geom_core::UnitVec3::new(aim, geom_core::test_support::StandIn::Reading, band)
                    .unwrap(),
            );
            let (lo, _) = face_cover(&body, face, band).unwrap().box_in(&frame);
            let (_, hi) = crate::census::face_reach_in(&body, face, band, &frame).unwrap();
            close(&format!("the reach along {aim:?}"), (lo.x, hi.x), aim);
        }
    }

    /// The unit ball cut by the rim `z = h0` into a north cap and a
    /// south remainder, the north cap carrying a strut meridian at
    /// azimuth 0 from the rim up to `z = hc`, each face on `senses`'
    /// side. `(body, north, south)`, or the mint's refusal.
    fn strut_cap_ball(
        h0: f64,
        hc: f64,
        senses: (bool, bool),
    ) -> Result<(Body<f64>, FaceKey, FaceKey), crate::pcurves::PcurveMintError> {
        let world = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let (mut body, north, south) = strut_cap_unminted(
            Point3::origin(),
            1.0,
            world,
            (h0, hc),
            senses,
            false,
            Tol::witness(),
        );
        crate::pcurves::mint_pcurves(&mut body, Tol::witness())?;
        Ok((body, north, south))
    }

    /// [`strut_cap_unminted`], minted.
    fn strut_cap(
        c: Point3<f64>,
        r: f64,
        frame: (Vec3<f64>, Vec3<f64>, Vec3<f64>),
        heights: (f64, f64),
        senses: (bool, bool),
        zone: bool,
        tol: Tol,
    ) -> (Body<f64>, FaceKey, FaceKey) {
        let (mut body, north, south) = strut_cap_unminted(c, r, frame, heights, senses, zone, tol);
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, north, south)
    }

    /// [`strut_cap_ball`] on the sphere of radius `r` about `c`, in the
    /// right-handed orthonormal `frame` `(x̂, ŷ, ẑ)`: the polar axis is
    /// `ẑ`, the seam `x̂`, and the heights `(h0, hc)` are latitude
    /// sines. The seed face carries the strut; which side of the rim it
    /// is, is `senses`' and the boundary's to say.
    ///
    /// `zone` closes the strut's tip with a second rim at `hc`: the
    /// seed face is then the zone `[h0, hc]` on its seam, sensed from its
    /// base rim's stored traversal, and a third face caps the tip's rim.
    fn strut_cap_unminted(
        c: Point3<f64>,
        r: f64,
        (x, y, z): (Vec3<f64>, Vec3<f64>, Vec3<f64>),
        (h0, hc): (f64, f64),
        senses: (bool, bool),
        zone: bool,
        tol: Tol,
    ) -> (Body<f64>, FaceKey, FaceKey) {
        let at = |h: f64| c + x * (r * (1.0 - h * h).sqrt()) + z * (r * h);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(h0), geom_brep::FaceSense::ALONG).unwrap();
        let sphere = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: Surface::Sphere {
                        frame: geom::Frame::new(c, z, x),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        // A rim's plane is normal to the axis and takes the seam as its
        // reference; the strut's contains the axis and takes it.
        let arc =
            |body: &mut Body<f64>, carrier: Curve3<f64>, u_ref: Vec3<f64>, (t0, t1): (f64, f64)| {
                let Curve3::Circle(the_circle @ geom::Circle { .. }) = carrier else {
                    unreachable!("a cap edge is a circle");
                };
                let carrier_frame = the_circle.frame();
                let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let plane = body.add_surface(Surface::Plane {
                    frame: geom::Frame::new(center, axis, u_ref),
                });
                let witness = carrier.mid_point(t0, t1);
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: geom_brep::SurfacePair::new(sphere, plane),
                        selector: geom_brep::CurveSelector::Witness(witness),
                    },
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: t0,
                    param_end: t1,
                }
            };
        // The strut runs from the rim to `hc`: about `−ŷ` its parameter
        // is the latitude, about `ŷ` the negated one, so either way the
        // span ascends from the rim's end.
        let (s0, s1) = (h0.asin(), hc.asin());
        let (axis, span) = if hc >= h0 {
            (-y, (s0, s1))
        } else {
            (y, (-s0, -s1))
        };
        let meridian = Curve3::circle(c, axis, geom_core::Size::fixture(r), x);
        let strut = arc(&mut body, meridian, z, span);
        let e_s = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                at(hc),
                strut,
                tol,
            )
            .unwrap();
        let rim = Curve3::circle(
            c + z * (r * h0),
            z,
            geom_core::Size::fixture(r * (1.0 - h0 * h0).sqrt()),
            x,
        );
        let rim = arc(&mut body, rim, x, (0.0, core::f64::consts::TAU));
        let made = body
            .mef(
                MefSite::Chords {
                    he1: e_s.he_plus,
                    he2: e_s.he_plus,
                },
                rim,
                FaceSurface::Shared {
                    key: sphere,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap();
        let (north, south) = (seed.face, made.face);
        body.set_face_sense(north, geom_brep::FaceSense::of_same_sense(senses.0))
            .unwrap();
        body.set_face_sense(south, geom_brep::FaceSense::of_same_sense(senses.1))
            .unwrap();
        if zone {
            // Against the base rim's direction, so the seed's loop runs
            // round the zone once.
            let tip = Curve3::circle(
                c + z * (r * hc),
                -z,
                geom_core::Size::fixture(r * (1.0 - hc * hc).sqrt()),
                x,
            );
            let tip = arc(&mut body, tip, x, (0.0, core::f64::consts::TAU));
            let cap = |sense| FaceSurface::Shared { key: sphere, sense };
            let site = MefSite::Chords {
                he1: e_s.he_minus,
                he2: e_s.he_minus,
            };
            match body.mef(site, tip.clone(), cap(geom_brep::FaceSense::ALONG), tol) {
                Ok(_) => {}
                Err(crate::EulerOpError::SenseContradictsChart { derived, .. }) => {
                    body.mef(
                        site,
                        tip,
                        cap(geom_brep::FaceSense::of_same_sense(derived)),
                        tol,
                    )
                    .unwrap();
                }
                Err(e) => panic!("the tip's rim: {e:?}"),
            }
            // The zone lies on the side of the base rim toward the tip,
            // which is left of the rim's traversal under the chart normal
            // exactly when the rim runs about `+ẑ` and the tip is above
            // it, or about `−ẑ` and below: set from the stored traversal,
            // not from the side reader these rows test.
            let (outer, _) = crate::props::loop_edges(
                body.cycle_loop(body.faces[north].outer)
                    .expect("a cycle loop"),
            )
            .unwrap();
            let base = outer
                .iter()
                .find(|e| matches!(e.carrier, Curve3::Circle(circle_2 @ geom::Circle { .. }) if circle_2.frame().axis().dot(z) > 0.5))
                .expect("the base rim runs about +ẑ");
            body.set_face_sense(
                north,
                geom_brep::FaceSense::of_same_sense(base.forward == (hc > h0)),
            )
            .unwrap();
        }
        (body, north, south)
    }

    /// **A zone on two seamless rims reads both loops**: its cover holds
    /// it from rim to rim, and stops there.
    ///
    /// *Breaks if* the latitudes, or the turns the poles are read off, are
    /// the first loop's alone.
    #[test]
    fn a_seamless_zone_lies_between_its_two_rims() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let world = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        for (h0, hc) in [(-0.5, 0.3), (0.3, 0.8), (0.4, -0.7), (-0.2, -0.9)] {
            let (mut body, zone, _) = strut_cap_unminted(
                Point3::origin(),
                1.0,
                world,
                (h0, hc),
                (true, true),
                true,
                tol,
            );
            let strut = body
                .edges()
                .find(|(_, e)| {
                    body.get_curve_geom(e.curve)
                        .and_then(|c| c.certified())
                        .is_some_and(|c| matches!(c.carrier(), Curve3::Circle(c) if c.frame().axis().z.abs() < 0.5))
                })
                .map(|(_, e)| (e.he_plus, e.he_minus))
                .expect("the strut");
            body.kemr(strut.0, strut.1).unwrap();
            crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
            assert_eq!(body.face(zone).unwrap().record().rings.len(), 1);
            let (lo, hi) = face_cover(&body, zone, band)
                .unwrap()
                .box_in(&BoxAxes::World);
            let (want_lo, want_hi) = (f64::min(h0, hc), f64::max(h0, hc));
            let slack = 1e-12 + 8.0 * tol.eps();
            assert!(
                (want_lo - slack..=want_lo).contains(&lo.z)
                    && (want_hi..=want_hi + slack).contains(&hi.z),
                "zone {h0}..{hc}: the cover spans [{}, {}]",
                lo.z,
                hi.z
            );
        }
    }

    /// **A face's window is its outer loop's, whatever ring it has**: a
    /// patch with a smaller one cut from its middle covers what the whole
    /// patch does. The ring is the smaller patch's far face's loop, hung
    /// on the larger face as `kfmrh` would hang it.
    ///
    /// *Breaks if* the ring is folded, or is read as the outer loop.
    #[test]
    fn a_ringed_patch_is_covered_as_its_outer_loop_is() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (mut body, patch) = sphere_zone_sheet((0.2, 1.4), (-0.3, 0.4), tol);
        let (hole, middle) = sphere_zone_sheet((0.6, 0.9), (-0.1, 0.1), tol);
        let of = |body: &Body<f64>, face| {
            let (lo, hi) = face_cover(body, face, band)
                .unwrap()
                .box_in(&BoxAxes::World);
            [lo.x, lo.y, lo.z, hi.x, hi.y, hi.z]
        };
        let whole = of(&body, patch);
        let around = hole
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k != middle)
            .expect("the far face");
        let keys = crate::instance::graft_disjoint_all_keyed(&mut body, &hole).unwrap();
        let ring = body.faces[keys.face(around).unwrap()].outer;
        body.faces[patch].rings.push(ring);
        body.loops[ring].face = patch;
        assert_eq!(of(&body, patch), whole);
        // The control: the ring's own patch is narrower.
        let inner = of(&hole, middle);
        assert!(whole[0] < inner[0] && inner[3] < whole[3], "{inner:?}");
    }

    /// **The complement of a patch off both poles reads no window**: its
    /// one loop closes in the chart as the patch's does, and the face holds
    /// both poles and the patch's antipode.
    ///
    /// *Breaks if* the loop's area is read without the face's sense.
    #[test]
    fn the_rest_of_a_sphere_about_a_patch_covers_the_ball() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (mut body, patch) = sphere_zone_sheet((0.2, 1.4), (-0.3, 0.4), tol);
        // The sheet's two faces are the patch from either side; the first,
        // sensed the other way, is what the patch leaves of the sphere.
        let rest = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k != patch)
            .expect("the rest");
        body.set_face_sense(rest, geom_brep::FaceSense::AGAINST)
            .unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        let (lo, hi) = face_cover(&body, rest, band)
            .unwrap()
            .box_in(&BoxAxes::World);
        assert!(
            lo.x <= -1.0
                && lo.y <= -1.0
                && lo.z <= -1.0
                && hi.x >= 1.0
                && hi.y >= 1.0
                && hi.z >= 1.0,
            "the rest of the sphere, read as {lo:?}..{hi:?}"
        );
    }

    /// **A strut never stands in for a rim.** A cap that wraps the
    /// azimuth alone is bounded by its one rim, `z = −0.5`; a strut
    /// meridian it carries up to `z = 0.3` is a point set of the face,
    /// not a bound on it, and the face reaches the pole `z = 1`. Read
    /// as a level, the strut's tip would end the latitude window at
    /// `z = 0.3`. Every lane's box reaches the pole, under every sense.
    /// The rim winds the chart's axis once, so the face holds the one pole
    /// on its side of it, and every lane reads the zone from the
    /// boundary's far latitude to that pole: `z ∈ [−0.5, 1]` for the
    /// north cap, and for the face its flipped bit states, the south
    /// remainder with the strut standing off it, `z ∈ [−1, 0.3]`. The
    /// box is the ball's in `x` and `y`.
    ///
    /// A strut whose tip is the pole itself is the cap's wrap edge, a
    /// full revolve's seam, and the zone is the north cap's. It turns at the
    /// pole on the face's side, so the cap's bit has to agree with its
    /// winding: stated the other way the strut is outside the face, the
    /// turn is the complement's, and the mint refuses the loop as not
    /// closed.
    #[test]
    fn a_caps_strut_does_not_bound_its_latitude_window() {
        let band = Band::linear(Tol::witness()).unwrap();
        for hc in [0.3, 1.0] {
            for senses in [(true, true), (true, false), (false, true), (false, false)] {
                let (body, north, _) = match strut_cap_ball(-0.5, hc, senses) {
                    Ok(built) => built,
                    Err(refusal) => {
                        assert!(
                            hc == 1.0
                                && !senses.0
                                && matches!(
                                    refusal,
                                    crate::pcurves::PcurveMintError::LoopNotClosed { .. }
                                ),
                            "strut tip z = {hc}, senses {senses:?}: only a pole strut \
                             outside its cap refuses, as a loop that does not close: {refusal:?}"
                        );
                        continue;
                    }
                };
                let (lo, hi) = face_cover(&body, north, band)
                    .unwrap()
                    .box_in(&BoxAxes::World);
                let boxed = face_box(&body, north, 0.0, band);
                let (clo, chi) = crate::census::face_reach(&body, north, band).unwrap();
                // A window read off the wrong side of the rim `z = −0.5`
                // stops short of the face's pole, and a seam's azimuth
                // window short of `x = −1` or of `y = ±1`.
                let (floor, top) = if senses.0 { (-0.5, 1.0) } else { (-1.0, hc) };
                let slack = 1e-12 + 8.0 * Tol::witness().eps();
                for (lane, lo, hi) in [
                    ("face_cover", [lo.x, lo.y, lo.z], [hi.x, hi.y, hi.z]),
                    (
                        "face_box",
                        [boxed.min_x, boxed.min_y, boxed.min_z],
                        [boxed.max_x, boxed.max_y, boxed.max_z],
                    ),
                    (
                        "census::face_reach",
                        [clo.x, clo.y, clo.z],
                        [chi.x, chi.y, chi.z],
                    ),
                ] {
                    assert!(
                        lo[..2].iter().all(|&l| l <= -1.0)
                            && hi[..2].iter().all(|&h| h >= 1.0)
                            && (floor - slack..=floor).contains(&lo[2])
                            && (top..=top + slack).contains(&hi[2]),
                        "strut tip z = {hc}, senses {senses:?}: {lane}'s box {lo:?}..{hi:?} \
                         is not the face's zone over z ∈ [{floor}, {top}]"
                    );
                }
            }
        }
    }

    /// The right-handed orthonormal frame whose `ẑ` is `axis`: `x̂` is
    /// the world row least along `axis`, made square to it.
    fn frame_about(axis: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>) {
        let z = axis * (1.0 / axis.norm());
        let rows = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
        let least = rows
            .into_iter()
            .min_by(|a, b| a.dot(z).abs().total_cmp(&b.dot(z).abs()))
            .unwrap();
        let x = least - z * least.dot(z);
        let x = x * (1.0 / x.norm());
        (x, z.cross(x), z)
    }

    /// **The exact support of a latitude zone** `[s_lo, s_hi]` (latitude
    /// sines) of the sphere `(c, r)` with polar axis `z`, along world
    /// row `k`: `c_k ± r·max cos(v − β)` over the zone, `β` the row's
    /// latitude (`±β` for the two ends). Its cosine is the norm of the
    /// axis's other two components, which carries it without
    /// cancellation, as the reach under test must.
    fn zone_support(
        c: Point3<f64>,
        r: f64,
        z: Vec3<f64>,
        (s_lo, s_hi): (f64, f64),
        k: usize,
    ) -> (f64, f64) {
        let z = z * (1.0 / z.norm());
        let comps = [z.x, z.y, z.z];
        let sin_b = comps[k];
        let cos_b = comps[(k + 1) % 3].hypot(comps[(k + 2) % 3]);
        let best = |sin_b: f64| {
            let (lo, hi) = (s_lo.asin(), s_hi.asin());
            let b = sin_b.atan2(cos_b);
            if (lo..=hi).contains(&b) {
                1.0
            } else {
                let s = if b < lo { s_lo } else { s_hi };
                (1.0 - s * s).sqrt() * cos_b + s * sin_b
            }
        };
        let ck = [c.x, c.y, c.z][k];
        (ck - r * best(-sin_b), ck + r * best(sin_b))
    }

    /// **A zone whose axis nears a box row keeps its radial share**
    /// (the verifier's repro). The zone below the rim `h0 = −0.3` of a
    /// sphere of radius `800`, down to `−0.9` on its seam, wraps the
    /// azimuth alone, so the reach reads its latitude zone. Its axis is
    /// `t` off `ẑ`, and its top along `z` is on the rim,
    /// `c_z + r·(sin v₀·cos t + cos v₀·sin t)`. The share `√(1 − a_z²)`
    /// of the axis's normal plane cancelled to exactly zero below
    /// `t ≈ 1e-8`, so the box dropped `r·t·cos v₀`: at `ε = 1e-9` it
    /// sat ~1e-5 m inside the face, hundreds of times the pad its readers
    /// take. The sphere reaches 920 m, inside the session box. The box,
    /// padded as its readers pad it, must reach the rim at every tilt at ε
    /// 1e-9 and 1e-6; at 1e-12 the row is pinned to the pcurve mint's
    /// envelope escalation, which still stops it on the 800 m zone (read
    /// so on PR 7272's head).
    #[test]
    fn a_zone_axis_near_a_box_row_keeps_its_radial_share() {
        // Pinned at ε = 1e-12 to the pcurve mint's envelope escalation on the
        // zone (1 km when pinned; 800 m since PR 7272 placed it in the box)
        // (`work/pcert/a-km-sphere-zones-pcurve-envelope-escalates-its-radius-term-at-1e-12.md`).
        test_utils::pinned_red::row(
            geom_core::Tol::witness().eps(),
            &[test_utils::least_eps()],
            "a_zone_axis_near_a_box_row_keeps_its_radial_share",
            &[
                geom_brep::EnvelopeRead::Envelope.key(),
                "EnvelopeTerm(Radius)",
            ],
            || {
                let tol = Tol::witness();
                let band = Band::linear(tol).unwrap();
                let (r, h0) = (8e2, -0.3);
                let c = Point3::new(120.0, -40.0, 75.0);
                for t in [1e-9f64, 1e-8, 1e-7, 1e-4, 1e-3] {
                    let axis = Vec3::new(t.sin(), 0.0, t.cos());
                    let (body, cap, _) = strut_cap(
                        c,
                        r,
                        frame_about(axis),
                        (h0, -0.9),
                        (false, true),
                        true,
                        tol,
                    );
                    let boxed = face_box(&body, cap, super::sweep_pad(band), band);
                    let top = c.z + r * (h0 * t.cos() + (1.0 - h0 * h0).sqrt() * t.sin());
                    assert!(
                        boxed.max_z >= top,
                        "tilt {t:e}: the padded box's top {} is {:e} m inside the cap's rim {top}",
                        boxed.max_z,
                        top - boxed.max_z
                    );
                    // The window was read: the box is the zone, not the ball.
                    assert!(
                        boxed.max_z < c.z,
                        "tilt {t:e}: the cap's box {} reads the ball, not its zone",
                        boxed.max_z
                    );
                }
            },
        );
    }

    /// **The zone's support is well-posed near a box row, measured**
    /// (`[simple.conditioned]`: no charge, and no step that cancels).
    /// Random zones on a seam (the zone arm), with axes within `10⁻¹⁰`
    /// to `10⁻¹` of a random box row, at scales `1e-3`, `1` and `1e3`
    /// (those the run's ε resolves, inside the session box), read at pad 0
    /// along every row,
    /// against the exact support ([`zone_support`]): each reading falls
    /// short of it by no more than the 4 ulps of `|c_k| + r` measured.
    /// A share read as `√(1 − a²)` loses the share outright with the
    /// axis `1e-8` off a row, which no ulp count bounds.
    #[test]
    fn a_zones_support_near_a_box_row_is_within_rounding_of_the_exact_one() {
        // Measured under 2.5 at every ε (12 000 faces at effort 20) with
        // the old window read; a step that starts to cancel shows here.
        const MEASURED_WORST_ULPS: f64 = 4.0;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut rng = test_utils::fuzz::start(
            "a_zones_support_near_a_box_row_is_within_rounding_of_the_exact_one",
        );
        let rows = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
        let (mut faces, mut worst) = (0usize, 0.0f64);
        let mut at_scale = [0usize; 3];
        let wanted = test_utils::fuzz::scaled(300).max(250);
        let scales = [1e-3, 1.0, 1e3];
        while faces < wanted {
            let i = rng.below(3);
            let s = scales[i];
            // At `1e3` the ball and its centre are drawn inside the box:
            // a radius to 900 m and a centre within the room it leaves.
            let r = s * rng.range(0.5, 2.0f64.min(900.0 / s));
            // A body the run's ε cannot resolve is not built: one under
            // `10⁴ ε`, or one whose coordinates' rounding (64 ulps of the
            // farthest point) reaches ε, which the pcurve envelopes then
            // refuse to certify.
            if r < 1e4 * tol.eps() || (4.0 * s + r) * 64.0 * f64::EPSILON > tol.eps() {
                continue;
            }
            let half = (2.0 * s).min(950.0 - r);
            let c = Point3::new(
                rng.range(-half, half),
                rng.range(-half, half),
                rng.range(-half, half),
            );
            // Nor is one past the session box, which certification refuses.
            if (c - Point3::origin()).norm_inf() + r >= geom_core::tolerance::SESSION_BOX_EXTENT {
                continue;
            }
            let row = rows[rng.below(3)];
            let (side, _, _) = frame_about(row);
            let side = {
                let phi = rng.range(0.0, core::f64::consts::TAU);
                side * phi.cos() + row.cross(side) * phi.sin()
            };
            let t = 10f64.powf(rng.range(-10.0, -1.0));
            let sign = if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let axis = row * (sign * t.cos()) + side * t.sin();
            let h0 = rng.range(-0.9, 0.9);
            let pole = if rng.below(2) == 0 { -1.0 } else { 1.0 };
            let hc = h0 + (pole - h0) * rng.range(0.2, 0.9);
            let window = if hc < h0 { (hc, h0) } else { (h0, hc) };
            let frame = frame_about(axis);
            let (body, cap, _) = strut_cap(c, r, frame, (h0, hc), (true, true), true, tol);
            let (lo, hi) = face_cover(&body, cap, band)
                .unwrap()
                .box_in(&BoxAxes::World);
            let boxed = face_box(&body, cap, 0.0, band);
            let (clo, chi) = crate::census::face_reach(&body, cap, band).unwrap();
            assert!(
                hi.x - lo.x < 2.0 * r || hi.y - lo.y < 2.0 * r || hi.z - lo.z < 2.0 * r,
                "a zone on its seam reads its zone, not the ball"
            );
            for k in 0..3 {
                let (slo, shi) = zone_support(c, r, frame.2, window, k);
                let pick = |p: Point3<f64>| [p.x, p.y, p.z][k];
                let b = [
                    (boxed.min_x, boxed.max_x),
                    (boxed.min_y, boxed.max_y),
                    (boxed.min_z, boxed.max_z),
                ][k];
                let ulp = (pick(c).abs() + r) * f64::EPSILON;
                for (lane, (l, h)) in [
                    ("face_cover", (pick(lo), pick(hi))),
                    ("face_box", b),
                    ("census::face_reach", (pick(clo), pick(chi))),
                ] {
                    let short = (l - slo).max(shi - h) / ulp;
                    worst = worst.max(short);
                    assert!(
                        short <= MEASURED_WORST_ULPS,
                        "{lane}, row {k}, axis {axis:?}, c {c:?}, r {r}, window {window:?}: \
                         [{l}, {h}] falls {short} ulps short of the face's [{slo}, {shi}]; {}",
                        test_utils::fuzz::replay()
                    );
                }
            }
            faces += 1;
            at_scale[i] += 1;
        }
        eprintln!("{faces} faces: the support falls short by at most {worst:.2} ulps of |c| + r");
        // Each scale the run's ε resolves is read, a tenth of the faces at
        // least, so none is carried by the others.
        for (i, s) in scales.into_iter().enumerate() {
            let resolved = 0.5 * s >= 1e4 * tol.eps()
                && (4.0 * s + 0.5 * s) * 64.0 * f64::EPSILON <= tol.eps();
            assert!(
                !resolved || at_scale[i] * 10 >= wanted,
                "scale {s:e}: {} of {wanted} faces read; {}",
                at_scale[i],
                test_utils::fuzz::replay()
            );
        }
    }

    #[test]
    fn a_torn_link_under_the_sphere_rect_panics() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let frame = BoxAxes::World;
        let (body, face) = sphere_zone_sheet((0.2, 1.4), (-0.3, 0.4), tol);
        let reach = |b: &Body<f64>| face_cover(b, face, band).unwrap().box_in(&frame);
        let (lo, hi) = reach(&body);
        let slack = 1e-12 + 8.0 * tol.eps();
        assert!(
            (lo.z + 0.3).abs() < slack && (hi.z - 0.4).abs() < slack,
            "the sound sheet's reach along its axis is its latitude window, not the ball: \
             [{}, {}]",
            lo.z,
            hi.z
        );
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the zone's outer loop is a cycle");
        };

        // The window's walk: a member's edge.
        let mut torn = body.clone();
        let edge = torn.get_half_edge(first).unwrap().edge;
        torn.edges.remove(edge);
        let named = format!(
            "{}'s edge names {}",
            EntityId::HalfEdge(first),
            EntityId::Edge(edge)
        );
        assert_torn_op_panics(
            "face_cover (the window's walk)",
            &mut torn,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| reach(b),
        );
    }

    /// **A cone window's at-apex reach holds the door's pad**: the cone
    /// pairs read a cover's window end as at the apex within
    /// `geom_brep::cone_window_apex_reach` of it, and the door meets a
    /// pair's face covers padded by [`sweep_pad_width`], so where the faces
    /// reach the apex the end stands up to that pad past it. The reach is
    /// twice the escalation edge and the pad the edge and two zeros, so the
    /// reach exceeds the pad by `K − 2` zeros wherever `K` stands above
    /// `geom_core::tolerance::K_FLOOR`: read here down to `K` a millionth past the
    /// floor, at the default ε, `1e-6` and the least ε. Red where either
    /// widens past the other.
    #[test]
    fn a_cone_windows_apex_reach_holds_the_doors_pad() {
        for zero in [1e-6, 1e-9, test_utils::least_eps()] {
            for k in [geom_core::tolerance::K_FLOOR * (1.0 + 1e-6), 3.0, 10.0, 1e3] {
                let band = Band::new(zero, k * zero).unwrap();
                let (reach, pad) = (
                    geom_brep::cone_window_apex_reach(band).get(),
                    crate::boxes::sweep_pad(band),
                );
                assert!(
                    reach > pad,
                    "zero {zero:e}, K {k}: the reach {reach:e} holds the pad {pad:e}"
                );
            }
        }
    }
}
