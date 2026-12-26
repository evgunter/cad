//! **A wall's section by a plane that it climbs through at every point**,
//! proved without a search: C2's three limbs, read off control points.
//!
//! Along `v` the height of a screw's wall over a plane square to its axis
//! only rises, or only falls, so the plane meets each column of the chart once at most,
//! and the wall's row at the plane's height is the whole section. What a
//! march would prove of a carrier is then three bounds:
//!
//! - **The row lies in the plane** within its control points' greatest
//!   distance from it: the weights are positive, so the row lies in their
//!   hull.
//! - **The row lies on the wall** within the rounding that its collapse
//!   made, control point by control point. A row along an end of the chart
//!   is a copy, and pays nothing.
//! - **The arc is alone**: the least that the height changes for a unit of
//!   `v`, over the whole net, is positive. Over the most that the wall
//!   stretches along `v` it is the sine that the wall crosses the plane at,
//!   or less.
//!
//! The same slope says how far from the row the wall's own points in the
//! plane lie: a height over the slope is a length of `v`, and the stretch
//! makes it metres.

use geom::{Frame, NurbsCurve3, NurbsSurface};
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::k_stats::decide;
use geom_core::lift::InclusionTarget;
use geom_core::scalar_map::Included;
use geom_core::spline::Knots;
use geom_core::spline::basis::basis_funs_in;
use geom_core::{Band, Interval, Lever, Margin, Point3, Real, Sign, Vec3};

use super::certify::{SsiCertificate, SsiLimb, SsiTube};
use super::{ChartEnd, SsiError};

geom_core::decisions! {
    /// What a known row's certificate decides.
    pub enum SquareRowRead {
        /// How far the row lies from the plane and from the wall.
        OnBoth,
        /// The sine that the wall crosses the plane at, over its extent.
        Across,
    }
}

/// **The row `v` of a wall**: a copy along an end of the chart, or the
/// collapse of the net inside it.
pub(crate) struct KnownRow {
    row: NurbsCurve3<f64>,
    v: f64,
    end: Option<ChartEnd>,
}

impl KnownRow {
    /// The row of `wall` at `v`, or along `end` where it is one.
    ///
    /// # Errors
    ///
    /// [`SsiError::ChartRow`] or [`SsiError::UnsupportedCertificate`] where
    /// the net gives no row.
    pub(crate) fn of(
        wall: &NurbsSurface<f64>,
        v: f64,
        end: Option<ChartEnd>,
    ) -> Result<Self, SsiError> {
        let row = match end {
            Some(end) => crate::nurbs_iso::boundary_iso_v(wall, end == ChartEnd::High)
                .map_err(|source| SsiError::ChartRow { source })?,
            None => crate::nurbs_iso::interior_iso_u(&wall.transposed(), v).map_err(|_| {
                SsiError::UnsupportedCertificate {
                    what: "a row inside the wall's chart does not build",
                }
            })?,
        };
        Ok(Self { row, v, end })
    }

    /// The row.
    pub(crate) fn curve(&self) -> &NurbsCurve3<f64> {
        &self.row
    }
}

fn held(p: Point3<f64>) -> Point3<Interval> {
    p.map(Interval::point)
}

/// The most that `row`'s control points are off the wall's own there.
fn off_the_wall(row: &KnownRow, wall: &NurbsSurface<f64>) -> Option<f64> {
    if row.end.is_some() {
        return Some(0.0);
    }
    let knots: Knots<Interval> = wall.knot_values_v().included();
    let v = Interval::point(row.v);
    let (first, _) = knots.locate(v)?;
    let basis = basis_funs_in(knots.span(first.span().index())?, v);
    let base = first.span().first_control();
    let (_, nv) = wall.control_counts();
    let mut most = 0.0_f64;
    for (i, c) in row.row.control().iter().enumerate() {
        let at = (basis.iter().enumerate()).fold(Vec3::zero(), |sum, (r, n)| {
            let p = held(wall.control()[i * nv + base + r]);
            sum + (p - Point3::origin()) * *n
        });
        let off = (held(*c) - Point3::origin() - at).norm();
        most = max_bound(most, certified_hi(off));
    }
    Some(most)
}

/// The least that `wall` climbs along `n`, or falls, for a unit of `v`
/// (negative where it does neither at every point), and the most that it
/// stretches along `v`: the bounds of its derivative net's.
fn climb(wall: &NurbsSurface<f64>, n: Vec3<Interval>) -> (f64, f64) {
    let (nu, nv) = wall.control_counts();
    let knots = wall.knot_values_v();
    let (p, t) = (knots.degree(), knots.values());
    let degree = Interval::integer(u32::try_from(p).unwrap_or(u32::MAX));
    let rate: Vec<Interval> = (0..nv - 1)
        .map(|j| degree / (Interval::point(t[j + p + 1]) - Interval::point(t[j + 1])))
        .collect();
    let (mut rise, mut fall, mut most) = (f64::INFINITY, f64::INFINITY, 0.0);
    for i in 0..nu {
        let column = &wall.control()[i * nv..(i + 1) * nv];
        for (pair, rate) in column.windows(2).zip(&rate) {
            let d = (held(pair[1]) - held(pair[0])) * *rate;
            let along = d.dot(n);
            rise = min_bound(rise, certified_lo(along));
            fall = min_bound(fall, certified_lo(-along));
            most = max_bound(most, certified_hi(d.norm()));
        }
    }
    (max_bound(rise, fall), most)
}

/// **The three limbs of `row` on `wall` and `plane`** (module docs), and
/// how far from the row a point of the wall in the plane may stand.
///
/// # Errors
///
/// A limb decided against, or undecided; a wall whose weights are not one,
/// or whose stretch has no bound.
pub(crate) fn limbs(
    row: &KnownRow,
    (wall, plane): (&NurbsSurface<f64>, &Frame<f64>),
    extent: Lever<Interval>,
    band: Band,
) -> Result<(SsiCertificate, f64), SsiError> {
    let unsupported = |what| SsiError::UnsupportedCertificate { what };
    if row.row.constant_weight().is_none() || wall.constant_weight().is_none() {
        return Err(unsupported("a known row of a wall of several weights"));
    }
    let n = plane.axis().map(Interval::point).normalize();
    let off_plane = (row.row.control().iter())
        .map(|&c| certified_hi((held(c) - held(plane.origin())).dot(n).abs()))
        .fold(0.0, max_bound);
    let off_wall =
        off_the_wall(row, wall).ok_or(unsupported("a known row's parameter is in no span"))?;
    let off_plane = if geom_core::mutant(9) { 0.0 } else { off_plane };
    let off_wall = if geom_core::mutant(10) { 0.0 } else { off_wall };
    let sup = max_bound(off_plane, off_wall);
    let refused = |limb, cause| SsiError::CertificateEscalated { limb, cause };
    match decide(SquareRowRead::OnBoth, Margin::<f64>::bound(sup), band) {
        Ok(Sign::Zero) => {}
        Ok(_) => {
            return Err(unsupported(
                "a known row is off its plane or its wall by more than the tolerance",
            ));
        }
        Err(e) => return Err(refused(SsiLimb::HullSup, e.erased())),
    }
    let (slope, stretch) = climb(wall, n);
    let point = Interval::point;
    let across = Margin::levered(point(slope) / point(stretch), extent);
    match decide(SquareRowRead::Across, across, band) {
        Ok(Sign::Positive) => {}
        Ok(_) if geom_core::mutant(11) => {}
        Ok(_) => {
            return Err(unsupported(
                "a wall does not climb through a known row's plane at every point",
            ));
        }
        Err(e) => return Err(refused(SsiLimb::Tube, e.erased())),
    }
    // A wall's point in the plane stands off the row's point of its column
    // by their heights' difference over the slope, stretched.
    let pad = certified_hi(
        point(off_wall) + (point(off_plane) + point(off_wall)) / point(slope) * point(stretch),
    );
    let pad = if geom_core::mutant(12) { 0.0 } else { pad };
    let certificate = SsiCertificate {
        samples: 0,
        on_locus_max: sup,
        hull_sup: sup,
        tube: SsiTube::WholeChart,
        tube_transversality: certified_lo(across.value()),
        tube_boxes: 1,
    };
    Ok((certificate, pad))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{KnownRow, limbs};
    use crate::ssi::{ChartEnd, SsiError};
    use geom::{Frame, NurbsSurface};
    use geom_core::lift::InclusionTarget;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Interval, Point3, Vec3};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// A wall over a unit square, `v` along `x + y/3` upward: its height
    /// rises by one half and three halves over the two spans of `v`, and
    /// each of its columns leans with `u`.
    fn wall(heights: [f64; 4]) -> NurbsSurface<f64> {
        let u = KnotVector::bezier(2, (0.0, 1.0)).unwrap();
        let v = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let mut control = Vec::new();
        for i in 0..3 {
            for (j, h) in heights.into_iter().enumerate() {
                let (a, b) = (f64::from(i) / 2.0, j as f64 / 3.0);
                control.push(Point3::new(a + 0.3 * b, a * a + 0.1 * b, h));
            }
        }
        NurbsSurface::new(u, v, control, vec![1.0; 12]).unwrap()
    }

    fn square(h: f64) -> Frame<f64> {
        let (up, across) = (Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 0.0));
        Frame::new(Point3::new(4.0, 5.0, h), up, across)
    }

    fn read(
        wall: &NurbsSurface<f64>,
        plane: &Frame<f64>,
        v: f64,
        end: Option<ChartEnd>,
    ) -> Result<(crate::ssi::certify::SsiCertificate, f64), SsiError> {
        let row = KnownRow::of(wall, v, end).unwrap();
        let extent = geom_core::test_support::fixture_lever(Interval::point(1.0));
        limbs(&row, (wall, plane), extent, band())
    }

    const RISING: [f64; 4] = [0.0, 0.1, 0.7, 1.0];

    /// The height of a row of `RISING`, whose nets are flat along `u`.
    fn height(v: f64) -> f64 {
        wall(RISING).eval(0.3, v).z
    }

    #[test]
    fn a_row_in_its_plane_is_proved_within_what_it_is_off() {
        let wall = wall(RISING);
        for (v, end) in [
            (0.0, Some(ChartEnd::Low)),
            (0.31, None),
            (0.5, None),
            (0.83, None),
            (1.0, Some(ChartEnd::High)),
        ] {
            for off in [0.0, 4e-10] {
                let plane = square(height(v) + off);
                let (certificate, pad) = read(&wall, &plane, v, end).expect("proved");
                // To the rounding of the plane's own height.
                let by = (certificate.hull_sup - off).abs();
                assert!(by <= 1e-14, "{v}: {certificate:?}");
                // The wall's own point of a column in the plane, `off` over
                // the slope along the column, is within the pad.
                let jet = wall.ders(0.7, v);
                let reach = off / jet.dv.z * jet.dv.norm();
                assert!(pad >= reach && pad <= 40.0 * off + 1e-13, "{v}: {pad:e}");
            }
        }
    }

    #[test]
    fn a_row_that_is_not_the_whole_section_is_refused() {
        // Off the plane, and in the band of it.
        let climbs = wall(RISING);
        let ask = |wall: &NurbsSurface<f64>, by: f64| {
            read(wall, &square(wall.eval(0.3, 0.31).z + by), 0.31, None)
        };
        assert!(matches!(
            ask(&climbs, 1e-7),
            Err(SsiError::UnsupportedCertificate { .. })
        ));
        assert!(matches!(
            ask(&climbs, 5e-9),
            Err(SsiError::CertificateEscalated { .. })
        ));
        // A wall that comes back down may cross the plane again.
        let back = wall([0.0, 0.6, 0.2, 1.0]);
        assert!(matches!(
            ask(&back, 0.0),
            Err(SsiError::UnsupportedCertificate { .. })
        ));
        // Level somewhere: it does not climb through at every point.
        let level = wall([0.0, 0.3, 0.3, 1.0]);
        assert!(ask(&level, 0.0).is_err());
    }
}
