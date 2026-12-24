//! **What a wall that comes to a corner is refused for** ([`admit`]), and
//! which struts share a vertex ([`vertex_of`]). Where two consecutive
//! struts share a point of a section, the wall between them runs from the
//! side the next section gives it to that point: from a line it is a flat
//! triangle, from an arc a piece of an oblique cone whose apex is the
//! point.

use geom_core::Real;

use super::LoftError;
use crate::strut::{Rim, RimPiece, Struts};

/// Whether section `section` gives wall `wall` of loop `l` a corner.
pub(super) fn is_corner<T: Real>(
    struts: &Struts<T>,
    l: usize,
    wall: usize,
    section: usize,
) -> bool {
    matches!(struts.round(l, section).rim(wall), Rim::Point(_))
}

/// **What a corner rim cannot be built with**, over the `sections`
/// sections of `struts` at `v_degree`.
///
/// # Errors
///
/// [`LoftError::StrutsShareASlab`] for a wall whose rims on two adjacent
/// sections are both corners; [`LoftError::CornerRimDegree`] for a corner
/// rim at v-degree 2 or more.
pub(super) fn admit<T: Real>(
    struts: &Struts<T>,
    sections: usize,
    v_degree: usize,
) -> Result<(), LoftError> {
    for loop_index in 0..struts.loops() {
        for wall in 0..struts.walls(loop_index) {
            let corner = |i: usize| is_corner(struts, loop_index, wall, i);
            if let Some(slab) = (0..sections - 1).find(|&s| corner(s) && corner(s + 1)) {
                return Err(LoftError::StrutsShareASlab {
                    loop_index,
                    wall,
                    slab,
                });
            }
            if v_degree >= 2
                && let Some(section) = (0..sections).find(|&i| corner(i))
            {
                return Err(LoftError::CornerRimDegree {
                    loop_index,
                    wall,
                    section,
                });
            }
        }
    }
    Ok(())
}

/// **The struts that share a vertex of one section**, over the loop's
/// `pieces` there: strut `q` and strut `q + 1` do where piece `q` is a
/// corner. Each vertex is named by its last strut, the one the next side
/// starts at.
pub(super) fn vertex_of<T: Real>(pieces: &[RimPiece<T>]) -> Vec<usize> {
    let n = pieces.len();
    (0..n)
        .map(|q| {
            (0..n)
                .map(|step| (q + step) % n)
                .find(|&at| pieces[at].side().is_some())
                .unwrap_or_else(|| unreachable!("a section's rims hold every side of its loop"))
        })
        .collect()
}
