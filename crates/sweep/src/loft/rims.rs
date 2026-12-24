//! **What each section gives each wall of a loft** ([`LoftRim`]): a side,
//! or, where two consecutive struts share a point of the section, that
//! point. The wall between two such struts runs from the side the next
//! section gives to that point: from a line it is a flat triangle, from
//! an arc a piece of an oblique cone whose apex is the point.

use geom_core::{Point2, Real};
use profile::ValidatedProfile;

use super::{LoftError, SlabWall};
use crate::skin::{SkinError, check_shapes};
use crate::swept::SweptSeg;

/// **A wall's rim on one section**: what the section holds between the
/// two struts the wall runs between, by canonical index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoftRim {
    /// The section's whole side: segment `k` of the loop.
    Side(usize),
    /// One corner, which both struts pass through: vertex `k` of the
    /// loop, the start of its segment `k`.
    Corner(usize),
}

/// The rims of a loft's walls, `[loop][wall][section]`. Wall `j` of a
/// loop runs from strut `j` to strut `j + 1`, and in every section the
/// loop's walls taken in order walk its canonical loop once: each side
/// once, in order, with any number of corners between two of them.
#[derive(Clone, Debug)]
pub(crate) struct Rims(Vec<Vec<Vec<LoftRim>>>);

impl Rims {
    /// Strut `j` through vertex `j` of every section, so that every rim
    /// is a side.
    ///
    /// # Errors
    ///
    /// [`check_shapes`]'.
    pub(crate) fn by_index<T: Real>(canonical: &[ValidatedProfile<T>]) -> Result<Self, SkinError> {
        check_shapes(canonical)?;
        Ok(Self(
            canonical[0]
                .loops()
                .iter()
                .map(|lp| {
                    (0..lp.segments().len())
                        .map(|j| vec![LoftRim::Side(j); canonical.len()])
                        .collect()
                })
                .collect(),
        ))
    }

    /// `rims` as the rims of `canonical`'s walls at `v_degree`.
    ///
    /// # Errors
    ///
    /// [`LoftError::SectionStructure`] where a section's rims do not walk
    /// its loops; [`LoftError::StrutsShareASlab`] for a wall whose rims
    /// on two adjacent sections are both corners;
    /// [`LoftError::CornerRimDegree`] for a corner rim at v-degree 2 or
    /// more.
    pub(crate) fn admit<T: Real>(
        rims: Vec<Vec<Vec<LoftRim>>>,
        canonical: &[ValidatedProfile<T>],
        v_degree: usize,
    ) -> Result<Self, LoftError> {
        let walked = canonical.iter().enumerate().all(|(i, section)| {
            section.loops().len() == rims.len()
                && section.loops().iter().zip(&rims).all(|(lp, walls)| {
                    walls.iter().all(|w| w.len() == canonical.len())
                        && walks(walls.iter().map(|w| w[i]), lp.segments().len())
                })
        });
        if !walked {
            return Err(LoftError::SectionStructure);
        }
        for (loop_index, walls) in rims.iter().enumerate() {
            for (wall, by_section) in walls.iter().enumerate() {
                let corner = |i: usize| matches!(by_section[i], LoftRim::Corner(_));
                if let Some(slab) =
                    (0..by_section.len() - 1).find(|&s| corner(s) && corner(s + 1))
                {
                    return Err(LoftError::StrutsShareASlab(SlabWall {
                        loop_index,
                        wall,
                        slab,
                    }));
                }
                if let Some(section) = (0..by_section.len()).find(|&i| corner(i))
                    && v_degree >= 2
                {
                    return Err(LoftError::CornerRimDegree {
                        loop_index,
                        wall,
                        section,
                    });
                }
            }
        }
        Ok(Self(rims))
    }

    /// The rims, `[loop][wall][section]`.
    pub(crate) fn walls(&self) -> &[Vec<Vec<LoftRim>>] {
        &self.0
    }

    /// The rims, taken.
    pub(crate) fn into_walls(self) -> Vec<Vec<Vec<LoftRim>>> {
        self.0
    }
}

/// Whether one section's `rims`, in wall order, walk a loop of `sides`
/// sides once ([`Rims`]).
fn walks(rims: impl Iterator<Item = LoftRim> + Clone, sides: usize) -> bool {
    let count = rims
        .clone()
        .filter(|r| matches!(r, LoftRim::Side(_)))
        .count();
    // The vertex the walk stands at before the first wall.
    let start = match rims.clone().next() {
        Some(LoftRim::Side(k) | LoftRim::Corner(k)) if k < sides => k,
        _ => return false,
    };
    let mut at = start;
    let stepped = rims.into_iter().all(|rim| match rim {
        LoftRim::Side(k) if k == at => {
            at = (at + 1) % sides;
            true
        }
        LoftRim::Corner(k) => k == at,
        LoftRim::Side(_) => false,
    });
    stepped && count == sides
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

#[cfg(test)]
mod walk_rows {
    use super::LoftRim::{Corner, Side};
    use super::walks;

    /// Each side once and in order, a corner only where the walk stands.
    #[test]
    fn a_sections_rims_walk_its_loop_once() {
        for (rims, sides, want) in [
            (vec![Side(0), Side(1), Side(2)], 3, true),
            (vec![Side(1), Corner(2), Side(2), Side(0)], 3, true),
            (vec![Corner(0), Side(0), Corner(1), Side(1)], 2, true),
            (vec![Side(0), Corner(0), Side(1)], 2, false),
            (vec![Side(0), Side(1), Side(0)], 2, false),
            (vec![Side(0), Side(1)], 3, false),
            (vec![Corner(0)], 3, false),
            (vec![Corner(3), Side(0)], 1, false),
        ] {
            assert_eq!(
                walks(rims.iter().copied(), sides),
                want,
                "{rims:?} over {sides} sides"
            );
        }
    }
}
