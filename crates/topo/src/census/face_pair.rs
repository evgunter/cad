//! **The one reading of a face pair behind a box overlap**
//! ([`faces_stand_apart`], [`faces_apart`]): whether two faces, each of its
//! own body and both in one frame, are certainly apart. The census, the
//! separation doors ([`crate::Separation`], [`crate::SolidSeparation`]) and
//! the boolean's operand gate read it; it reads the census's depth and in-plane gaps ([`super::depth_gap`],
//! [`super::in_plane`]) and the narrow phase's directions
//! ([`crate::separating`]). What a gap is less is its reader's: the reach
//! boxes' pad, or for the census and the separation doors the faces' own error ([`faces_stand_apart`]).

use geom_core::{Band, BandWidth};

use super::{depth_gap, elliptic_gap, in_plane};
use crate::body::Body;
use crate::entity::FaceKey;

/// **Whether two faces, each of its own body and both in one frame, are
/// certainly apart** behind a box overlap: the one reading of a face
/// pair that the census and the separation doors ([`crate::Separation`],
/// [`crate::SolidSeparation`]), by [`faces_stand_apart`], and the boolean's
/// operand gate share. It proves two faces' LOCI
/// disjoint, and nothing about the material either bounds: a door that
/// grants two solids disjoint reads their containment besides. Each step
/// is read only where the one before it leaves the pair:
///
/// - a gap along either face's own normal where it is planar, along one
///   of the caller's `axes`, or along the axis between the two faces'
///   anchors, each face read by its plain cover
///   ([`crate::separating::apart`]);
/// - a gap along every direction the pair's own geometry aims
///   ([`depth_gap::proposed`]: the offset from an axis or centre either
///   face proposes to the other's nearest boundary segment point, either
///   face's arc chords' normals, the line between the two carriers' axes
///   or centres), each face's cover met with its own range along the
///   direction ([`crate::separating::parted_by`],
///   [`crate::cover::face_cover_toward`]). The aimed cover differs from
///   the plain one only on a sphere, torus, spindle or spline face, so the first
///   step's normals and axes are read again only where a face is one; the
///   anchor axis,
///   which [`crate::separating::parted_by`] always reads, is read again on
///   every pair;
/// - a gap in depth about an axis, a centre or a circle, or off a cone's
///   line, either face proposes ([`depth_gap::apart_in_depth`]), which clears a nested
///   pair no direction separates;
/// - where one of the two lies on an elliptic cylinder, a gap about its
///   wall ([`elliptic_gap::apart_from_a_wall`]): the wall goes round the
///   other face, or stands off it, whole or in slabs along a rim;
/// - for two planar faces, a gap where one meets the other's plane
///   ([`in_plane::apart_in_plane`]);
/// - a gap along a direction read off the two faces' own supports
///   ([`crate::separating::parted_between`]), for two that pass each other
///   along a way that no face of theirs looks.
///
/// The direction gaps are less `pad` on each face; the depth and
/// in-plane gaps less each face's [`crate::boxes::sweep_pad`]. Each
/// clears only where it is decided definitely positive at this lane's
/// scalar, and each cover holds its face's locus, so any one of them
/// proves the loci disjoint, whatever the ones before it said, and they are
/// attempts at one question ([`crate::separating::any_parts`]). A direction
/// is only aimed along: one that its reading leaves undecided is not tried, which
/// can lose a proof and turns no answer. Every reading is of the two faces alone, so
/// the verdict does not depend on how the pair is turned. A face with no
/// cover is never apart.
///
/// The aimed range places a carrier's crest in a face through its region
/// ([`crate::contain::curved_face_placement`]), and narrows only on a
/// definite `Out`. That is the door the boolean's curved sweep arm
/// places its pierce and end points by on the same bodies mid-operation
/// (`boolean::reduce::curved_face_arm`), so a body the boolean's doors
/// read here is one the operation already trusts that door on.
///
/// # Panics
///
/// As [`crate::cover::face_cover`]: each face is one the caller read
/// out of its body.
pub(crate) fn faces_apart<T: geom_brep::ScalarLanes>(
    (x, fa): (&Body<T>, FaceKey),
    (y, fb): (&Body<T>, FaceKey),
    axes: &[geom_core::UnitVec3<T>],
    pad: f64,
    band: Band,
) -> bool {
    faces_parted((x, fa), (y, fb), axes, pad, band) == Some(true)
}

/// [`faces_apart`], and where it proves nothing whether a reading refused:
/// `Some(false)` where each was taken and none parts the two (a margin in
/// band leaves its escalation), `None` where a face has no cover, or a
/// placement or a boundary in the planes' own reading was refused.
///
/// # Panics
///
/// As [`faces_apart`].
pub(crate) fn faces_parted<T: geom_brep::ScalarLanes>(
    x: (&Body<T>, FaceKey),
    y: (&Body<T>, FaceKey),
    axes: &[geom_core::UnitVec3<T>],
    pad: f64,
    band: Band,
) -> Option<bool> {
    parted_allowing(x, y, axes, (pad, depth_gap::swept(band)), band)
}

/// **[`faces_parted`], a gap less the two faces' own error and no more**
/// ([`face_own_error`]): `[verdicts.apart]`'s reading of a face pair. A pair of
/// which one face's error is not derived is read as [`faces_parted`] reads it,
/// at the reach boxes' pad.
///
/// # Panics
///
/// As [`faces_apart`].
pub(crate) fn faces_stand_apart<T: geom_brep::ScalarLanes>(
    x: (&Body<T>, FaceKey),
    y: (&Body<T>, FaceKey),
    axes: &[geom_core::UnitVec3<T>],
    band: Band,
) -> Option<bool> {
    let Some(pair) = pair_own_error(x, y, band) else {
        return faces_parted(x, y, axes, crate::boxes::sweep_pad(band), band);
    };
    // The direction gaps take one width a face, the depth gaps the pair's.
    let each = pair.times(geom_core::lit!(0.5)).get();
    parted_allowing(x, y, axes, (each, pair), band)
}

/// **Both faces' own error** ([`face_own_error`]), or `None` where either's is
/// not derived.
pub(crate) fn pair_own_error<T: geom_brep::ScalarLanes>(
    (x, fa): (&Body<T>, FaceKey),
    (y, fb): (&Body<T>, FaceKey),
    band: Band,
) -> Option<BandWidth> {
    let (a, b) = face_own_error(x, fa, band).zip(face_own_error(y, fb, band))?;
    Some(a + b)
}

/// **How far a face can stand past what its cover's readings say of it**: 2ε
/// for a plane, a cylinder, a sphere or a torus, and `None` for a kind of
/// which it is not derived.
///
/// **Whose ε.** The run's, which is one number: [`geom_core::Tol`] has one
/// inhabitant, every certificate is decided on `Band::linear` of it, and so is
/// the band that each reader (the separation doors, the split) builds from the
/// `Tol` it is handed. The
/// allowance is that band's zero, so `band` here is such a band and no other. A
/// caller with a band of its own must not read this
/// (`work/scalar/the-band-a-face-cover-is-handed-is-the-rows-band-by-convention-only.md`).
///
/// **The claim.** Let `m` be a length of a point that changes by no more than
/// the point moves: a coordinate along a unit direction, or a distance from a
/// line, a point or a circle. A reading of the face's cover
/// ([`crate::cover::face_cover`], [`crate::cover::face_cover_toward`], and
/// [`crate::cover::face_nearest`] where it reads the boundary) that bounds `m`
/// bounds it over the face to within 2ε.
///
/// **The face** is what its record says
/// (`[geom-brep.face-anchored.closed]`, `.strip`). It is its surface out to the
/// feet of its boundary, and the strip from each foot to its boundary point.
/// The boundary runs along each edge's carrier, and by a straight segment from
/// each end of the carrier's span to the vertex's stored point.
///
/// **What it rests on**, of a body that passes tier 3's local checks (its
/// certificates, incidence and envelopes; no reading of one solid against
/// another is among them, so the census may read this): each carrier is within ε
/// of the surface over its span, by the envelope of its row on a curved face and
/// by check 5 on a plane; each end of the span is within ε of its vertex, by the
/// edge's certificate; and each row's image is within ε of the carrier. A bound
/// that a certificate takes at samples can be passed between them. On a conic
/// that check 5 reads on a plane that is about a thousandth of ε, and no width is
/// added for it here: what a certificate misses is the certificate's to mend
/// (`work/pcert/a-closed-conics-and-a-spline-nets-incidence-on-an-analytic-chart-is-sampled.md`).
///
/// **Every boundary point is near the cover's boundary, by what its foot
/// leaves.** The cover's boundary ([`crate::cover::boundary_cover`]) holds each
/// vertex, a curved edge's carrier over its span, and the segment between a
/// straight edge's vertices. Let `b` be a boundary point and `f` its foot. Some
/// point `q` of the cover's boundary has `|b − q| + |f − b| ≤ 2ε`:
/// - on a curved edge `q` is `b`, and `|f − b| ≤ ε`;
/// - on a straight edge the carrier over its span ends within ε of the two
///   vertices, so it lies within ε of the segment between them, and
///   `|f − b| ≤ ε`;
/// - from the carrier's end `c` to the vertex `v`, `q` is `v`. The surface is
///   within `ε + |b − c|` of `b`, and `|b − c| + |b − v| = |c − v| ≤ ε`.
///
/// **One set at a time.** The cover is a meet of sets, and each reading of it
/// is the tightest of its readings of each. Where every point of the face is
/// within 2ε of a set, a bound on `m` over the set bounds it over the face to
/// 2ε. That holds whatever the set's shape, so neither a wall nor a torus needs
/// to be convex. A ball is convex, so a strip's segment from `f` to `b` is that
/// near where one point of the set has both within 2ε.
///
/// - **The boundary's hull** (a plane, a cylinder). `q` has the strip. A
///   distance from a convex set is convex, so a point between two others is no
///   farther than they are. That has a plane's region inside its feet, and a
///   cylinder's, each point of which is on a ruling between two feet.
/// - **The boundary**, where a plane face's nearest is read off it. `q` has the
///   strip. The region inside the feet has its least at a foot, or at the
///   plane's own least point. That point is read only where it is placed
///   definitely out of the face, past Kε from a boundary that the feet are
///   within 2ε of, so it is not in the region.
/// - **A cylinder's wall over the heights of that hull**. A foot is at its
///   boundary point's height, which is past the heights by at most `|b − q|`.
///   That is at most ε, so the region is within ε of the wall. For the strip
///   take `f′`, the foot brought back to the heights along its ruling, square
///   to `f − b`. Then `|f′ − f| ≤ |b − q|`, and `|f′ − b|` is at most
///   `√(|f − b|² + |b − q|²)`, both within 2ε.
/// - **The whole sphere or torus, and its chart window.** `f` has the strip. A
///   foot is within 2ε of its row's image on the surface, but for the little by
///   which bringing a point inside the surface out to it stretches. The window
///   is widened by `π/2` times that ([`crate::cover::chord_slack`]), so it holds
///   the feet, and the region.
/// - **The slab that an aimed cover adds**, between the face's supports along
///   the aim and as wide as its carrier's ball. The supports are the cover's
///   boundary's and those of the carrier's crests, less each crest placed
///   definitely out of the face. A crest inside the feet is never placed out.
///   A sphere's and a torus's region answer *outside* only of a point past Kε
///   from every edge (one in the band of an edge refuses), and by a path on the
///   surface whose every decision is definite ([`crate::ray_walk`],
///   `sphere_region`, `torus_region`: `contains`). The feet are within 2ε of the
///   edges, so moving the boundary to them does not cross the point, and leaves
///   its side as it was. So the region's greatest is at a crest that the supports hold or at a
///   foot, past them by at most 2ε. `b` is within the supports on a curved edge.
///   The foot brought back to them along the aim is then no farther from `b`
///   than `f` is. On a straight edge, which certifies on a curved surface only as
///   a short chord (on a sphere under about `√(16rε)`), `b` is within
///   `|b − q|` of the supports, and that foot is within `√2·ε` of it.
///
/// **A copy moved by a rigid motion has the same error.** The motion keeps every
/// distance, and `transform_rigid` carries the certificates as data, so each
/// width above is the same number for the copy. [`geom_core::RigidMotion`]
/// is a rotation and a translation by its type, and two of them compose to one,
/// so the motion adds its rounding and nothing else (`[simple.conditioned]`).
///
/// **What this does not say.** ε is a geometric tolerance. `f64`'s rounding is
/// no part of it (`[simple.conditioned]`), and what is left of a gap is still
/// held against the band. A cone's two lines are read off two lengths together
/// (`depth_gap`'s `least_on`), which is no `m`, and only a cone proposes them.
///
/// **`None`** for a cone, whose region near its apex this does not bound, for a
/// spindle, a spheroid, an elliptic cylinder and a net, for which no one has
/// argued it, and for a
/// fit, which stands a further ε off what it describes
/// (`work/ciw/the-solids-separation-keeps-the-sweeps-pad-on-a-cone-and-three-other-kinds.md`).
pub(crate) fn face_own_error<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<BandWidth> {
    // kind-literal: a list of the kinds the argument above is made for
    match body.proven_face(face).surface().ok()?.kind() {
        geom::SurfaceKind::Plane
        | geom::SurfaceKind::Cylinder
        | geom::SurfaceKind::Sphere
        | geom::SurfaceKind::Torus => Some(band.zero_width().times(geom_core::lit!(2.0))),
        geom::SurfaceKind::EllipticCylinder
        | geom::SurfaceKind::Cone
        | geom::SurfaceKind::Spheroid
        | geom::SurfaceKind::Spindle
        | geom::SurfaceKind::Nurbs
        | geom::SurfaceKind::Approx => None,
    }
}

/// [`faces_parted`], each direction gap less `pad` a face and each depth gap
/// less `allowed` the pair. The planes' own reading keeps the pad it is argued
/// for ([`in_plane`]).
fn parted_allowing<T: geom_brep::ScalarLanes>(
    (x, fa): (&Body<T>, FaceKey),
    (y, fb): (&Body<T>, FaceKey),
    axes: &[geom_core::UnitVec3<T>],
    (pad, allowed): (f64, BandWidth),
    band: Band,
) -> Option<bool> {
    use crate::separating::{Item, any_parts, apart, parted_between, parted_by, planar_axis};
    use core::cell::LazyCell;
    use geom_core::k_stats::{Undecided, step, undecided_in};
    /// One proof that the pair is apart.
    enum Test {
        Plain,
        Aimed,
        Depth,
        Wall,
        Plane,
        Between,
    }
    let (xi, yi) = ((x, Item::Face(fa)), (y, Item::Face(fb)));
    let kind = |body: &Body<T>, f| body.proven_face(f).surface().ok().map(geom::Surface::kind);
    // The aimed cover differs from the plain one only where an aim
    // narrows it, so the directions the first test tried are read again
    // only where it narrows one of the two.
    let narrows = |body: &Body<T>, f| {
        let view = body.proven_face(f);
        // cover-reader: examines — whether an aim can narrow a face's cover, which only picks the directions read again: a kind left out would part fewer pairs, never clear one wrongly
        view.surface().is_ok_and(crate::cover::aim_narrows)
    };
    let planar = |body: &Body<T>, f| kind(body, f) == Some(geom::SurfaceKind::Plane);
    let toward = |body: &Body<T>, f, aim| {
        // cover-reader: refuses — the one face-pair reading (the census backstop, the separation doors, the boolean's pair doors) reads each face's aimed cover along the pair's directions: a looser cover closes a gap that parts the pair, so it refuses a grant, never a wrong clear
        crate::cover::face_cover_toward(body, f, band, aim).ok()
    };
    let (of_x, of_y) = (|aim| toward(x, fa, aim), |aim| toward(y, fb, aim));
    // What a test aims along is made off the record, once, where it is first
    // asked for. What the making leaves undecided stands beside a test that
    // fails without it.
    let proposals = || {
        let own = [(x, fa), (y, fb)].into_iter();
        let mut dirs: Vec<_> = own
            .filter_map(|(body, f)| planar_axis(body, f, band))
            .collect();
        dirs.extend_from_slice(axes);
        dirs
    };
    let why = "a direction proposes, and the gap along it is the proof; one left undecided stands \
               beside the test that lacked it";
    let normals = LazyCell::new(|| step(why, || undecided_in(proposals), |_| true));
    // Both faces are read once for their depths, which aim the offset
    // directions and bound the depth gap.
    let aims = LazyCell::new(|| {
        let read = || {
            let reads = depth_gap::face_read(x, fa, band).zip(depth_gap::face_read(y, fb, band));
            let aims = (reads.as_ref()).map(|(rx, ry)| depth_gap::proposed(rx, ry, band));
            (reads, aims.unwrap_or_default())
        };
        step(why, || undecided_in(read), |_| true)
    });
    let tests = [
        Test::Plain,
        Test::Aimed,
        Test::Depth,
        Test::Wall,
        Test::Plane,
        Test::Between,
    ];
    any_parts(tests, |test| {
        let (parts, lacked): (Option<bool>, Option<&Undecided>) = match test {
            Test::Plain => {
                let (dirs, lacked) = &*normals;
                (Some(apart(xi, yi, dirs, pad, band)), lacked.as_ref())
            }
            Test::Aimed => {
                let ((_, aims), lacked) = &*aims;
                let mut dirs = Vec::new();
                if narrows(x, fa) || narrows(y, fb) {
                    dirs.extend_from_slice(&normals.0);
                }
                dirs.extend_from_slice(aims);
                // A face with no cover is the depth's to name.
                let parts = parted_by(xi, yi, &dirs, pad, band, (&of_x, &of_y));
                (Some(parts == Some(true)), lacked.as_ref())
            }
            Test::Depth => {
                let ((reads, _), _) = &*aims;
                let parts = reads.as_ref().map(|(rx, ry)| {
                    depth_gap::apart_in_depth((x, fa, rx), (y, fb, ry), allowed, band)
                });
                (parts, None)
            }
            // A face with no cover is the depth's to name here too.
            Test::Wall => {
                let ((reads, _), _) = &*aims;
                let surfaces = (x.proven_face(fa).surface(), y.proven_face(fb).surface());
                let parts = match (reads, surfaces) {
                    (Some((rx, ry)), (Ok(sx), Ok(sy))) => {
                        elliptic_gap::apart_from_a_wall((sx, rx), (sy, ry), band)
                    }
                    _ => false,
                };
                (Some(parts), None)
            }
            Test::Plane => {
                let ((reads, aims), _) = &*aims;
                let parts = if reads.is_some() && planar(x, fa) && planar(y, fb) {
                    in_plane::apart_in_plane((x, fa), (y, fb), aims, band)
                } else {
                    Some(false)
                };
                (parts, None)
            }
            // A face with no cover is the depth's to name here too.
            Test::Between => {
                let ((reads, _), _) = &*aims;
                let parts = reads.as_ref().and_then(|(rx, ry)| {
                    let held = (rx.cover(), ry.cover());
                    parted_between(xi, yi, held, pad, band, (&of_x, &of_y))
                });
                (Some(parts == Some(true)), None)
            }
        };
        if parts != Some(true)
            && let Some(lacked) = lacked
        {
            lacked.stand();
        }
        parts
    })
}

#[cfg(test)]
#[path = "face_error_rows.rs"]
mod face_error_rows;

#[cfg(test)]
#[path = "face_parted_rows.rs"]
mod face_parted_rows;
