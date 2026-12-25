//! **The one reading of a face pair behind a box overlap**
//! ([`faces_apart`]): whether two faces, each of its own body and both in
//! one frame, are certainly apart. Arm 1 of the census's cross-solid
//! backstop, the separation doors ([`crate::Separation`],
//! [`crate::SolidSeparation`]) and the boolean's operand gate read it;
//! it reads the census's depth and in-plane gaps ([`super::depth_gap`],
//! [`super::in_plane`]) and the narrow phase's directions
//! ([`crate::separating`]).

use geom_core::Band;

use super::{depth_gap, elliptic_gap, in_plane};
use crate::body::Body;
use crate::entity::FaceKey;

/// **Whether two faces, each of its own body and both in one frame, are
/// certainly apart** behind a box overlap: the one reading of a face
/// pair that arm 1 of [`super::sweep_cross_solid_backstop`], the
/// separation doors ([`crate::Separation`], [`crate::SolidSeparation`])
/// and the boolean's operand gate share. It proves two faces' LOCI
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
///   the plain one only on a sphere, torus or spindle face, so the first
///   step's normals and axes are read again only where a face is one; the
///   anchor axis,
///   which [`crate::separating::parted_by`] always reads, is read again on
///   every pair;
/// - a gap in depth about an axis, a centre or a circle either face
///   proposes ([`depth_gap::apart_in_depth`]), which clears a nested
///   pair no direction separates;
/// - where one of the two lies on an elliptic cylinder, a gap about its
///   wall ([`elliptic_gap::apart_from_a_wall`]): the wall goes round the
///   other face, or stands off it, whole or in slabs along a rim;
/// - for two planar faces, a gap where one meets the other's plane
///   ([`in_plane::apart_in_plane`]).
///
/// The direction gaps are less `pad` on each face; the depth and
/// in-plane gaps less each face's [`crate::boxes::sweep_pad`]. Each
/// clears only where it is decided definitely positive at this lane's
/// scalar, and each cover holds its face's locus, so any one of them
/// proves the loci disjoint. Every reading is of the two faces alone, so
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
    (x, fa): (&Body<T>, FaceKey),
    (y, fb): (&Body<T>, FaceKey),
    axes: &[geom_core::UnitVec3<T>],
    pad: f64,
    band: Band,
) -> Option<bool> {
    use crate::separating::{Item, apart, parted_by, planar_axis};
    let (xi, yi) = ((x, Item::Face(fa)), (y, Item::Face(fb)));
    let mut dirs: Vec<_> = [(x, fa), (y, fb)]
        .into_iter()
        .filter_map(|(body, f)| planar_axis(body, f, band))
        .collect();
    dirs.extend_from_slice(axes);
    if apart(xi, yi, &dirs, pad, band) {
        return Some(true);
    }
    // Both faces are read once for their depths, which aim the offset
    // directions and bound the depth gap.
    let reads = depth_gap::face_read(x, fa, band).zip(depth_gap::face_read(y, fb, band));
    let proposed = reads
        .as_ref()
        .map_or_else(Vec::new, |(rx, ry)| depth_gap::proposed(rx, ry, band));
    let kind = |body: &Body<T>, f| body.proven_face(f).surface().ok().map(geom::Surface::kind);
    // The aimed cover differs from the plain one only where an aim
    // narrows it, so the directions the first read tried are read again
    // only where it narrows one of the two.
    let narrows = |body: &Body<T>, f| {
        let view = body.proven_face(f);
        // cover-reader: examines — whether an aim can narrow a face's cover, which only picks the directions read again: a kind left out would part fewer pairs, never clear one wrongly
        view.surface().is_ok_and(crate::cover::aim_narrows)
    };
    if !narrows(x, fa) && !narrows(y, fb) {
        dirs.clear();
    }
    dirs.extend(proposed.iter().copied());
    let planar = |body: &Body<T>, f| kind(body, f) == Some(geom::SurfaceKind::Plane);
    let toward = |body: &Body<T>, f, aim| {
        // cover-reader: refuses — the one face-pair reading (the census backstop, the separation doors, the boolean's pair doors) reads each face's aimed cover along the pair's directions: a looser cover closes a gap that parts the pair, so it refuses a grant, never a wrong clear
        crate::cover::face_cover_toward(body, f, band, aim).ok()
    };
    let (of_x, of_y) = (|aim| toward(x, fa, aim), |aim| toward(y, fb, aim));
    let along = parted_by(xi, yi, &dirs, pad, band, (&of_x, &of_y));
    if along == Some(true) {
        return along;
    }
    // A face with no cover was read along no direction.
    let (rx, ry) = reads.as_ref()?;
    if depth_gap::apart_in_depth((x, fa, rx), (y, fb, ry), band) {
        return Some(true);
    }
    if let (Ok(sx), Ok(sy)) = (x.proven_face(fa).surface(), y.proven_face(fb).surface())
        && elliptic_gap::apart_from_a_wall((sx, rx), (sy, ry), band)
    {
        return Some(true);
    }
    let within = if planar(x, fa) && planar(y, fb) {
        in_plane::apart_in_plane((x, fa), (y, fb), &proposed, band)
    } else {
        Some(false)
    };
    // Neither reading parts the two, unless the second does: refused where
    // either was.
    if within == Some(true) {
        within
    } else {
        along.and(within)
    }
}
