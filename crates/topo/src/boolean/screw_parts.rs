//! **A screw's wall and what lies past an end of it**: two faces, or a face
//! and an edge, whose heights along the screw's axis touch in one plane at
//! most ([`geom_brep::screw_stand::screw_parts`]).
//!
//! They meet on the wall's boundary or not at all, whatever surface the
//! other is on: the shank or the head that a thread is joined to at its
//! end. The operand gate lets such a pair through, the sweep reads its edges
//! against the wall's boundary alone, and the section certificate has
//! nothing of it to clear.

use geom_brep::screw_stand::Heights;
use geom_core::{Band, Indeterminate};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};

/// What is held against a wall.
#[derive(Clone, Copy)]
pub(super) enum Part {
    /// A face.
    Face(FaceKey),
    /// An edge.
    Edge(EdgeKey),
}

/// How the heights of `part` of `x` stand to those of `wall`, a screw's face of
/// `y`: past an end of it where they are not [`Heights::Shared`] (module
/// docs), as they are where `wall` is no screw's or a height is not read.
///
/// # Errors
///
/// The gap between their heights in band.
pub(super) fn screw_heights<T: geom_brep::ScalarLanes>(
    (y, wall): (&Body<T>, FaceKey),
    (x, part): (&Body<T>, Part),
    band: Band,
) -> Result<Heights, Indeterminate> {
    let face = y.proven_face(wall);
    let surface = face.expect_described();
    let Some(stated) = surface.screw() else {
        return Ok(Heights::Shared);
    };
    // Heights are read from the axis's own point, and not from the world's
    // origin, however far off that is.
    let (from, up) = (stated.screw.frame.origin(), stated.screw.frame.axis());
    // cover-reader: refuses — a wall's boundary's cover's heights along its axis: looser closes the gap that parts the pair, refusing the grant
    let Ok(boundary) = crate::cover::boundary_cover(y, face) else {
        return Ok(Heights::Shared);
    };
    let other = match part {
        Part::Face(f) => {
            // cover-reader: refuses — a face's cover's heights along a wall's axis: looser closes the gap that parts the pair, refusing the grant
            let Ok(cover) = crate::cover::face_cover(x, f, band) else {
                return Ok(Heights::Shared);
            };
            // The face's own support is exact where its cover is a hull.
            let reach = |e| {
                let cover = cover.range_along(from, e).1;
                // cover-reader: refuses — a face's reach along a wall's axis: looser closes the gap that parts the pair, refusing the grant
                crate::cover::face_support_along(x, f, from, e, band)
                    .map_or(cover, |own| cover.min(own))
            };
            (-reach(-up), reach(up))
        }
        Part::Edge(e) => {
            // cover-reader: refuses — an edge's cover's heights along a wall's axis: looser closes the gap that parts the pair, refusing the grant
            let Ok(cover) = crate::cover::edge_cover(x, e) else {
                return Ok(Heights::Shared);
            };
            cover.range_along(from, up)
        }
    };
    geom_brep::screw_stand::screw_parts(surface, boundary.range_along(from, up), other, band)
        .unwrap_or(Ok(Heights::Shared))
}
