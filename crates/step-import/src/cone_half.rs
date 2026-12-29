//! **Which half of the double cone a face is on.** STEP's
//! `conical_surface` is the complete double cone, and the kernel's cone is
//! one half of it (`docs/DESIGN.md` `[surfaces]`). This is the one door that
//! has to read the half from the face: it does so once, off the face's
//! bounds at the file's band, and the surface that the face wears says it
//! from then on. *Not yet*: `build`, `normalize`, `recognize` and
//! `singularity` still read which side of
//! the apex a point is on, as if a cone were both halves
//! (`work/honeone/cone-nappe-is-decided-in-five-places.md`).

use std::collections::BTreeMap;

use geom::Cone;
use geom_core::Point3;

use crate::entities::EdgeSpec;
use crate::error::StepImportError;
use crate::interpret::{FileBand, Read, Reading, Refusal};

/// Why a face is on no one half.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum NoHalf {
    /// Its bounds stand off both halves.
    Both,
    /// Its bounds stand off neither half as far as the file can say.
    Unread(Refusal),
}

impl NoHalf {
    /// The refusal of face `id`.
    pub(crate) fn refused(self, id: u64, file: FileBand) -> StepImportError {
        match self {
            Self::Both => StepImportError::Topology {
                id,
                what: "a face on both halves of a cone, which meet at the apex alone: the file \
                       has to state it as one face on each",
            },
            Self::Unread(refusal) => file.refused(id, refusal),
        }
    }
}

/// **The half of the double cone `stated` that a face bounded by `edges` is
/// on**: `stated`, or its [`Cone::opposite`].
///
/// A point of the double cone is on the half that it stands on, and it reads
/// off the other by its distance to it: its slant from the apex where the
/// apex is the nearest point there, and on a cone wider than 45° its
/// distance `2|h|·sin α` from the generator beside it. The bounds are read
/// at each edge's ends and the middle of the stretch it takes, and the
/// farthest of them off each half answers.
///
/// # Errors
///
/// [`NoHalf`].
pub(crate) fn half<'a>(
    stated: Cone<f64>,
    edges: impl Iterator<Item = &'a EdgeSpec>,
    vertices: &BTreeMap<u64, Point3<f64>>,
    file: FileBand,
) -> Result<Cone<f64>, NoHalf> {
    let axis = stated.axis_line();
    let (sin, cos) = stated.slope().sin_cos();
    // The factor from a height to the distance off the other half.
    let off = if sin <= cos { 1.0 / cos } else { 2.0 * sin };
    let (mut below, mut above) = (0.0_f64, 0.0_f64);
    for edge in edges {
        let (start, end) = (vertices.get(&edge.start), vertices.get(&edge.end));
        let middle = start.zip(end).map(|(&start, &end)| {
            let ends = (start, end, edge.start == edge.end);
            let (t0, t1) = crate::geometry::taken(&edge.carrier, (edge.t0, edge.t1), ends, file);
            edge.carrier.eval(f64::midpoint(t0, t1))
        });
        for p in [start.copied(), end.copied(), middle].into_iter().flatten() {
            let stands = stated.above_apex(axis.height(p)) * off;
            (below, above) = (below.max(-stands), above.max(stands));
        }
    }
    // `above` is how far the bounds stand off the opposite half.
    let read = |gap: f64| file.read(Reading::ConeHalf, gap);
    match (read(above), read(below)) {
        (Read::Apart, Read::Apart) => Err(NoHalf::Both),
        (Read::Apart, _) => Ok(stated),
        (_, Read::Apart) => Ok(folded(stated.opposite())),
        (Read::Zero, Read::Zero) => Err(NoHalf::Unread(
            file.touching(Reading::ConeHalf, above.max(below)),
        )),
        _ => Err(NoHalf::Unread(
            file.apart_in_band(Reading::ConeHalf, above.max(below)),
        )),
    }
}

/// `cone` with its frame's zeros of one sign, as every surface that import
/// builds has them.
fn folded(cone: Cone<f64>) -> Cone<f64> {
    cone.placed(cone.held_frame().signed_zeros_folded())
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::interpret::Refusal;
    use geom::{ConeSlope, Curve3, Frame};
    use geom_core::{Size, Vec3};

    const EPS: f64 = 1e-6;

    /// A circle of the double cone about `z` with its apex at the origin, at
    /// the signed height `h`, as an edge from vertex 1 to itself.
    fn ring(cone: Cone<f64>, h: f64) -> (EdgeSpec, BTreeMap<u64, Point3<f64>>) {
        let radius = h.abs() * cone.slope().get();
        let edge = EdgeSpec {
            start: 1,
            end: 1,
            carrier: Curve3::circle(
                Point3::new(0.0, 0.0, h),
                Vec3::new(0.0, 0.0, 1.0),
                Size::given(radius).expect("a radius"),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            t0: 0.0,
            t1: core::f64::consts::TAU,
            reversed: false,
            curve: None,
        };
        (edge, BTreeMap::from([(1, Point3::new(radius, 0.0, h))]))
    }

    /// **The half is read in the distance to the other one**, at the file's
    /// band, on a narrow cone and a wide one: a ring just past the band off
    /// the other half is on its own, one just short of that names none in
    /// the band, and one within the band's zero touches both. Red where the
    /// height, or the slant of a wide cone, is read for the distance.
    #[test]
    fn a_ring_is_on_the_half_that_it_reads_off_the_other_of() {
        let file = FileBand::test(EPS);
        let past = file.band().escalate();
        for slope in [0.1, 0.9, 2.0, 40.0] {
            let slope = ConeSlope::new(slope).expect("a slope");
            let frame = Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            );
            let cone = Cone::at_apex(frame, slope);
            let (sin, cos) = slope.sin_cos();
            let off = if sin <= cos { 1.0 / cos } else { 2.0 * sin };
            for side in [1.0, -1.0] {
                let at = |distance: f64| {
                    let (edge, vertices) = ring(cone, side * distance / off);
                    half(cone, core::iter::once(&edge), &vertices, file)
                };
                let own = at(1.01 * past).expect("a ring past the band is on its half");
                assert_eq!(own.axis().z, side, "{slope:?}");
                match at(0.5 * EPS) {
                    Err(NoHalf::Unread(Refusal::Touching { .. })) => {}
                    other => panic!("{slope:?} within the band: {other:?}"),
                }
                match at(0.99 * past) {
                    Err(NoHalf::Unread(Refusal::ApartInBand { .. })) => {}
                    other => panic!("{slope:?} in the band: {other:?}"),
                }
            }
        }
    }
}
