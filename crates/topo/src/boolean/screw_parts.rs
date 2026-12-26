//! **A screw's wall and what lies past an end of it**: two faces, or a face
//! and an edge, whose heights along the screw's axis touch in one plane at
//! most ([`geom_brep::screw_stand::screw_parts`]).
//!
//! They meet on the wall's boundary or not at all, whatever surface the
//! other is on: the shank or the head that a thread is joined to at its
//! end. The operand gate lets such a pair through, the sweep reads its edges
//! against the wall's boundary alone, and the section certificate has
//! nothing of it to clear.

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

/// Whether `part` of `x` lies past an end of `wall`, a screw's face of `y`
/// (module docs). `false` where `wall` is no screw's, or a height is not
/// read.
///
/// # Errors
///
/// The gap between their heights in band.
pub(super) fn past_a_screws_end<T: geom_brep::ScalarLanes>(
    (y, wall): (&Body<T>, FaceKey),
    (x, part): (&Body<T>, Part),
    band: Band,
) -> Result<bool, Indeterminate> {
    let face = y.proven_face(wall);
    let surface = face.expect_described();
    let Some(stated) = surface.screw() else {
        return Ok(false);
    };
    let up = stated.screw.frame.axis();
    // cover-reader: refuses — a wall's boundary's cover's heights along its axis: looser closes the gap that parts the pair, refusing the grant
    let Ok(boundary) = crate::cover::boundary_cover(y, face) else {
        return Ok(false);
    };
    let other = match part {
        Part::Face(f) => {
            // cover-reader: refuses — a face's cover's heights along a wall's axis: looser closes the gap that parts the pair, refusing the grant
            let Ok(cover) = crate::cover::face_cover(x, f, band) else {
                return Ok(false);
            };
            // The face's own support is exact where its cover is a hull.
            let reach = |e| crate::cover::face_reach_along(x, f, &cover, e, band);
            (-reach(-up), reach(up))
        }
        Part::Edge(e) => {
            // cover-reader: refuses — an edge's cover's heights along a wall's axis: looser closes the gap that parts the pair, refusing the grant
            let Ok(cover) = crate::cover::edge_cover(x, e) else {
                return Ok(false);
            };
            cover.range_along(up)
        }
    };
    geom_brep::screw_stand::screw_parts(surface, boundary.range_along(up), other, band)
        .unwrap_or(Ok(false))
}
