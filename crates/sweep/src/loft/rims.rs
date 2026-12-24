//! **What each section gives each wall of a loft**, read off its
//! [`Struts`]: a side, or, where two consecutive struts share a point of
//! the section, that point. The wall between two such struts runs from
//! the side the next section gives to that point: from a line it is a
//! flat triangle, from an arc a piece of an oblique cone whose apex is
//! the point.

use geom_core::{Point2, Real};
use profile::ValidatedProfile;

use super::LoftError;
use crate::skin::{SkinError, check_shapes};
use crate::strut::{Rim, Round, StrutEnd, Struts};
use crate::swept::SweptSeg;

/// Strut `j` through vertex `j` of every section, so that every rim is a
/// whole side.
///
/// # Errors
///
/// [`check_shapes`]'.
pub(crate) fn by_index<T: Real>(canonical: &[ValidatedProfile<T>]) -> Result<Struts<T>, SkinError> {
    check_shapes(canonical)?;
    Ok(Struts::new(
        canonical[0]
            .loops()
            .iter()
            .map(|lp| {
                let n = lp.vertices().len();
                let round = Round::new((0..n).map(StrutEnd::Vertex).collect(), (0..n).collect());
                vec![round; canonical.len()]
            })
            .collect(),
    ))
}

/// The side a rim is the whole of, or the vertex it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WholeRim {
    Side(usize),
    Corner(usize),
}

/// **`rim` by the canonical index of the side or vertex it is.** The one
/// place a strut's end is taken for a vertex.
///
/// # Panics
///
/// For a rim that ends within a side: no door states such a strut.
pub(crate) fn whole<T: Real>(rim: Rim<T>) -> WholeRim {
    match rim {
        Rim::Point(StrutEnd::Vertex(v)) => WholeRim::Corner(v),
        Rim::Side {
            side,
            from: StrutEnd::Vertex(_),
            to: StrutEnd::Vertex(_),
        } => WholeRim::Side(side),
        cut => {
            unreachable!("every strut of a loft ends at a vertex, and this rim does not: {cut:?}")
        }
    }
}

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

/// **One piece of a wall's rim on one section**, as the assembly lays it:
/// a wall is cut into pieces at its sub-arc joints, and every piece of a
/// wall whose rim is a corner has that corner.
#[derive(Clone, Copy, Debug)]
pub(super) enum RimPiece<T: Real> {
    /// A side, or a sub-arc of one.
    Side(SweptSeg<T>),
    /// A corner, in sketch coordinates.
    Corner(Point2<T>),
}

impl<T: Real> RimPiece<T> {
    /// Where the piece starts: the point of the strut it starts at.
    pub(super) fn start(&self) -> Point2<T> {
        match self {
            Self::Side(seg) => seg.a,
            Self::Corner(at) => *at,
        }
    }

    /// The side, or `None` at a corner.
    pub(super) fn side(&self) -> Option<&SweptSeg<T>> {
        match self {
            Self::Side(seg) => Some(seg),
            Self::Corner(_) => None,
        }
    }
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
