//! **A wall's section that is a line of its chart, known before any
//! search**, proved without one: C2's three limbs. A plane that the wall
//! climbs through at every point meets it in a row, and a cylinder about a
//! screw's axis meets the screw's wall in columns.
//!
//! # A row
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
//!
//! # A column
//!
//! Every row of a screw's wall is one flat section turned
//! ([`ScrewNet`]), so a point's distance from the axis is a function of
//! `u` alone, but for what the net is off its screw. The limbs are read off
//! that function: how far it is from the radius at the column, and that
//! about the column it only rises, or only falls, at a sine that the reading
//! of the wall against the cylinder gives
//! ([`crate::screw_stand::ScrewColumn::across`]).

use geom::surfaces::screw_fit::ScrewNet;
use geom::{Frame, NurbsCurve3, NurbsSurface};
use geom_core::interval::{add_up, certified_hi, certified_lo, max_bound, min_bound};
use geom_core::k_stats::decide;
use geom_core::lift::InclusionTarget;
use geom_core::scalar_map::Included;
use geom_core::spline::Knots;
use geom_core::spline::basis::basis_funs_in;
use geom_core::{Band, Interval, Lever, Margin, Point3, Real, Sign, Vec3};

use super::certify::{SsiCertificate, SsiLimb, SsiTube};
use super::{ChartAxis, ChartEnd, SsiError};

geom_core::decisions! {
    /// What a known line's certificate decides.
    pub enum KnownLineRead {
        /// How far the line lies from the partner and from the wall.
        OnBoth,
        /// The sine that the wall crosses the partner at, over its extent.
        Across,
    }
}

/// **A line of a wall's chart**: a copy along an end of the chart, or the
/// collapse of the net inside it.
#[derive(Clone, Debug)]
pub(crate) struct KnownLine {
    line: NurbsCurve3<f64>,
    fixed: ChartAxis,
    at: f64,
    end: Option<ChartEnd>,
}

impl KnownLine {
    /// The line of `wall` that holds `fixed` at `at`, or along `end` where
    /// it is one.
    ///
    /// # Errors
    ///
    /// [`SsiError::ChartRow`] or [`SsiError::UnsupportedCertificate`] where
    /// the net gives no such line.
    pub(crate) fn of(
        wall: &NurbsSurface<f64>,
        (fixed, at): (ChartAxis, f64),
        end: Option<ChartEnd>,
    ) -> Result<Self, SsiError> {
        let high = end == Some(ChartEnd::High);
        let line = match (end, fixed) {
            (Some(_), ChartAxis::V) => crate::nurbs_iso::boundary_iso_v(wall, high)
                .map_err(|source| SsiError::ChartRow { source })?,
            (Some(_), ChartAxis::U) => crate::nurbs_iso::boundary_iso_u(wall, high)
                .map_err(|source| SsiError::ChartRow { source })?,
            (None, ChartAxis::V) => {
                collapse_at(&wall.transposed(), at).ok_or_else(Self::unbuilt)?
            }
            (None, ChartAxis::U) => collapse_at(wall, at).ok_or_else(Self::unbuilt)?,
        };
        Ok(Self {
            line,
            fixed,
            at,
            end,
        })
    }

    fn unbuilt() -> SsiError {
        SsiError::UnsupportedCertificate {
            what: "a line inside the wall's chart does not build",
        }
    }

    /// The line.
    pub(crate) fn curve(&self) -> &NurbsCurve3<f64> {
        &self.line
    }

    /// The parameter that it holds, and where.
    pub(crate) fn at(&self) -> (ChartAxis, f64) {
        (self.fixed, self.at)
    }

    /// The end of the chart that it is, where it is one.
    pub(crate) fn end(&self) -> Option<ChartEnd> {
        self.end
    }
}

fn held(p: Point3<f64>) -> Point3<Interval> {
    p.map(Interval::point)
}

/// **The line `u = at` inside `wall`'s chart**, whatever its weights: each of
/// its weights the net's own there, `Σ Nᵢ(at)·wᵢⱼ`, and each control point the
/// weighted mean `Σ Nᵢ(at)·wᵢⱼ·Pᵢⱼ` over it. A row that is one stored point
/// keeps it, so the line ends at a collapsed side's own point.
///
/// [`crate::nurbs_iso::interior_iso_u`] gives a carrier with stored weights,
/// and only where the net's weights factor.
fn collapse_at(wall: &NurbsSurface<f64>, at: f64) -> Option<NurbsCurve3<f64>> {
    if let Ok(line) = crate::nurbs_iso::interior_iso_u(wall, at) {
        return Some(line);
    }
    let (_, nv) = wall.control_counts();
    let (first, _) = wall.knot_values_u().locate(at)?;
    let basis = basis_funs_in(wall.knot_values_u().span(first.span().index())?, at);
    let base = first.span().first_control();
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for j in 0..nv {
        let pole = |r: usize| (base + r) * nv + j;
        let row: Vec<_> = (0..basis.len()).map(|r| wall.control()[pole(r)]).collect();
        let terms: Vec<f64> = (basis.iter().enumerate())
            .map(|(r, n)| *n * wall.held_weights()[pole(r)])
            .collect();
        let weight: f64 = terms.iter().sum();
        let mean = (terms.iter().zip(&row)).fold(Vec3::zero(), |sum, (&t, &p)| {
            sum + (p - row[0]) * (t / weight)
        });
        control.push(row[0] + mean);
        weights.push(weight);
    }
    NurbsCurve3::new(wall.knot_values_v().clone(), control, weights).ok()
}

/// The most that `line` is off the wall's own line there.
///
/// Both are rational over one basis, so they part by two amounts: the most
/// that their control points do, and what uneven weights move a mean of one
/// net by, which is the most that the weights' ratio strays from one over the
/// net, twice, over what is left of one, times the net's own reach.
fn off_the_wall(line: &KnownLine, wall: &NurbsSurface<f64>) -> Option<f64> {
    if line.end.is_some() {
        return Some(0.0);
    }
    let (_, nv) = wall.control_counts();
    // The wall's pole `i` along the line and `j` across it.
    let (across, pole): (_, &dyn Fn(usize, usize) -> usize) = match line.fixed {
        ChartAxis::V => (wall.knot_values_v(), &|i, j| i * nv + j),
        ChartAxis::U => (wall.knot_values_u(), &|i, j| j * nv + i),
    };
    let knots: Knots<Interval> = across.included();
    let at = Interval::point(line.at);
    let (first, _) = knots.locate(at)?;
    let basis = basis_funs_in(knots.span(first.span().index())?, at);
    let base = first.span().first_control();
    let control = line.line.control();
    let (mut most, mut reach) = (0.0_f64, 0.0_f64);
    let mut ratios: Vec<Interval> = Vec::with_capacity(control.len());
    for (i, c) in control.iter().enumerate() {
        let weight = |r: usize| Interval::point(wall.held_weights()[pole(i, base + r)]);
        let total = (basis.iter().enumerate())
            .fold(Interval::point(0.0), |sum, (r, n)| sum + *n * weight(r));
        let off = (basis.iter().enumerate()).fold(Vec3::zero(), |sum, (r, n)| {
            let p = held(wall.control()[pole(i, base + r)]);
            sum + (p - held(*c)) * (*n * weight(r) / total)
        });
        most = max_bound(most, certified_hi(off.norm()));
        reach = max_bound(reach, certified_hi((held(*c) - held(control[0])).norm()));
        ratios.push(total / Interval::point(line.line.held_weights()[i]));
    }
    let uneven = (ratios.iter())
        .map(|&r| strays(r / ratios[0]))
        .fold(0.0, max_bound);
    Some(add_up(most, reweighted(uneven, Interval::point(reach))))
}

/// How far a ratio of weights strays from one.
fn strays(ratio: Interval) -> f64 {
    certified_hi((ratio - Interval::point(1.0)).abs())
}

/// The most that a weighted mean of points within `reach` of each other moves
/// where each weight changes by a factor that strays from one by `uneven`:
/// infinite where a weight may change by all of itself.
fn reweighted(uneven: f64, reach: Interval) -> f64 {
    let (one, uneven) = (Interval::point(1.0), Interval::point(uneven));
    let left = one - uneven;
    if certified_lo(left) <= 0.0 {
        return f64::INFINITY;
    }
    certified_hi(Interval::integer(2) * uneven / left * reach)
}

/// The most that `wall`, no wider than `extent`, moves where its weights are
/// read as the products of their first row's and first column's: zero for a
/// wall of one weight, a rounding for one that is written as a product, and
/// past any band for one that is no product.
fn unfactored(wall: &NurbsSurface<f64>, extent: Lever<Interval>) -> f64 {
    let (nu, nv) = wall.control_counts();
    let w = |i: usize, j: usize| Interval::point(wall.held_weights()[i * nv + j]);
    let uneven = (0..nu)
        .flat_map(|i| (0..nv).map(move |j| (i, j)))
        .map(|(i, j)| strays(w(i, 0) * w(0, j) / (w(0, 0) * w(i, j))))
        .fold(0.0, max_bound);
    reweighted(uneven, extent.length())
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

/// What the limbs of a known line come down to, a row's or a column's.
struct Bounds {
    /// The most that the line is off the partner.
    off_partner: f64,
    /// The most that it is off the wall.
    off_wall: f64,
    /// Below the sine that the wall crosses the partner at, wherever it may
    /// meet it about the line.
    sine: Interval,
}

impl Bounds {
    /// **The certificate that these bounds make**, and how far from the line
    /// a point of the wall on the partner may stand: it is off it by the
    /// difference of the two's distances from the partner over the sine, and
    /// by what the line is off the wall. `far` and `level` are what is said
    /// where a bound is decided against the line.
    ///
    /// # Errors
    ///
    /// A bound decided against, or undecided.
    fn certify(
        &self,
        extent: Lever<Interval>,
        band: Band,
        (far, level): (&'static str, &'static str),
    ) -> Result<(SsiCertificate, f64), SsiError> {
        let sup = max_bound(self.off_partner, self.off_wall);
        let across = Margin::levered(self.sine, extent);
        let refused = |limb, cause| SsiError::CertificateEscalated { limb, cause };
        match decide(KnownLineRead::OnBoth, Margin::<f64>::at_most(sup), band) {
            Ok(Sign::Zero) => {}
            Ok(_) => return Err(SsiError::UnsupportedCertificate { what: far }),
            Err(e) => return Err(refused(SsiLimb::HullSup, e.erased())),
        }
        match decide(KnownLineRead::Across, across, band) {
            Ok(Sign::Positive) => {}
            Ok(_) => return Err(SsiError::UnsupportedCertificate { what: level }),
            Err(e) => return Err(refused(SsiLimb::Tube, e.erased())),
        }
        let point = Interval::point;
        let apart = point(self.off_partner) + point(self.off_wall);
        let pad = certified_hi(point(self.off_wall) + apart / self.sine);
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
}

/// What `line` is off `wall`, both of one weight.
fn held_on(line: &KnownLine, wall: &NurbsSurface<f64>) -> Result<f64, SsiError> {
    let unsupported = |what| SsiError::UnsupportedCertificate { what };
    if line.line.constant_weight().is_none() || wall.constant_weight().is_none() {
        return Err(unsupported("a known line of a wall of several weights"));
    }
    off_the_wall(line, wall).ok_or(unsupported("a known line's parameter is in no span"))
}

/// **The three limbs of `row` on `wall` and `plane`** (module docs), and
/// how far from the row a point of the wall in the plane may stand.
///
/// # Errors
///
/// [`Bounds::certify`]'s, and a wall whose weights are not one.
pub(crate) fn row_limbs(
    row: &KnownLine,
    (wall, plane): (&NurbsSurface<f64>, &Frame<f64>),
    extent: Lever<Interval>,
    band: Band,
) -> Result<(SsiCertificate, f64), SsiError> {
    let off_wall = held_on(row, wall)?;
    let n = plane.axis().map(Interval::point).normalize();
    let off_partner = off_the_plane(row, plane);
    let (slope, stretch) = climb(wall, n);
    let bounds = Bounds {
        off_partner,
        off_wall,
        sine: Interval::point(slope) / Interval::point(stretch),
    };
    let words = (
        "a known row is off its plane or its wall by more than the tolerance",
        "a wall does not climb through a known row's plane at every point",
    );
    bounds.certify(extent, band, words)
}

/// **The three limbs of a line of `wall`'s chart that runs from a pole on
/// `plane`** (`pair_section::spline_implicit::pole_lines`), and how far from it
/// a point of the wall in the plane beside it may stand. `across` is below the
/// sine that the wall crosses the plane at there, off its net's own bound: the
/// height and the wall's speed across the line both vanish at the pole, and
/// their ratio does not.
///
/// # Errors
///
/// [`Bounds::certify`]'s.
pub(crate) fn pole_line_limbs(
    line: &KnownLine,
    wall: &NurbsSurface<f64>,
    (plane, across): (&Frame<f64>, f64),
    extent: Lever<Interval>,
    band: Band,
) -> Result<(SsiCertificate, f64), SsiError> {
    let off_wall = off_the_wall(line, wall).ok_or(SsiError::UnsupportedCertificate {
        what: "a known line's parameter is in no span",
    })?;
    let off_wall = add_up(off_wall, unfactored(wall, extent));
    let bounds = Bounds {
        off_partner: off_the_plane(line, plane),
        off_wall,
        sine: Interval::point(across),
    };
    let words = (
        "a line from a pole is off its plane or its wall by more than the tolerance",
        "a wall does not pass through a plane beside the line that they share",
    );
    bounds.certify(extent, band, words)
}

/// The most that `line` is off `plane`: its weights are positive, so its
/// control points' greatest height bounds it.
fn off_the_plane(line: &KnownLine, plane: &Frame<f64>) -> f64 {
    let n = plane.axis().map(Interval::point).normalize();
    (line.line.control().iter())
        .map(|&c| certified_hi((held(c) - held(plane.origin())).dot(n).abs()))
        .fold(0.0, max_bound)
}

/// A cylinder about a screw's axis, as a known column is held against it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AboutAxis {
    /// Its radius.
    pub radius: f64,
    /// Above how far the screw's axis stands off its own, over the wall's
    /// heights.
    pub apart: f64,
    /// Below the sine that the wall crosses it at about the column.
    pub across: f64,
}

/// **The three limbs of `column` on the wall that `net` reads and a
/// cylinder about its axis** (module docs), and how far from the column a
/// point of the wall on the cylinder may stand.
///
/// # Errors
///
/// [`Bounds::certify`]'s, and a wall whose weights are not one.
pub(crate) fn column_limbs(
    column: &KnownLine,
    (wall, net, about): (&NurbsSurface<f64>, &ScrewNet, &AboutAxis),
    extent: Lever<Interval>,
    band: Band,
) -> Result<(SsiCertificate, f64), SsiError> {
    let point = Interval::point;
    let off_wall = held_on(column, wall)?;
    let bounds = Bounds {
        // The column's own points: the wall's there, moved by what it is off it.
        off_partner: certified_hi(
            point(net.off_radius(column.at, about.radius).1) + point(about.apart) + point(off_wall),
        ),
        off_wall,
        sine: point(about.across),
    };
    let words = (
        "a known column is off its cylinder or its wall by more than the tolerance",
        "a wall does not pass through a known column's cylinder",
    );
    bounds.certify(extent, band, words)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{AboutAxis, KnownLine, column_limbs, row_limbs};
    use crate::ssi::{ChartAxis, ChartEnd, SsiError};
    use geom::surfaces::screw_fit::ScrewNet;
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
        let row = KnownLine::of(wall, (ChartAxis::V, v), end).unwrap();
        let extent = geom_core::test_support::fixture_lever(Interval::point(1.0));
        row_limbs(&row, (wall, plane), extent, band())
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

    /// The farther of the two is the line's distance, whichever it is, and
    /// each is charged to the pad: here a row flat in its plane and off its
    /// wall.
    #[test]
    fn a_line_farther_off_its_wall_than_off_its_partner_is_as_far_as_that() {
        let extent = geom_core::test_support::fixture_lever(Interval::point(1.0));
        let ask = |off_partner: f64, off_wall: f64| {
            let sine = Interval::point(0.5);
            let bounds = super::Bounds {
                off_partner,
                off_wall,
                sine,
            };
            bounds.certify(extent, band(), ("far", "level"))
        };
        for (off_partner, off_wall) in [(1e-10, 5e-10), (5e-10, 1e-10)] {
            let (certificate, pad) = ask(off_partner, off_wall).expect("proved");
            assert_eq!(certificate.hull_sup, 5e-10);
            assert_eq!(certificate.on_locus_max, 5e-10);
            let want = off_wall + (off_partner + off_wall) / 0.5;
            assert!(
                pad >= want && pad <= want * (1.0 + 1e-12),
                "{pad:e} {want:e}"
            );
        }
        assert!(ask(0.0, 1e-7).is_err() && ask(1e-7, 0.0).is_err());
    }

    #[test]
    fn a_row_that_is_not_the_whole_section_is_refused() {
        // Off the plane, past the band and in it: how far is a bound, which
        // shows that the row is near and never that it is not.
        let climbs = wall(RISING);
        let ask = |wall: &NurbsSurface<f64>, by: f64| {
            read(wall, &square(wall.eval(0.3, 0.31).z + by), 0.31, None)
        };
        for by in [1e-7, 5e-9] {
            assert!(matches!(
                ask(&climbs, by),
                Err(SsiError::CertificateEscalated { .. })
            ));
        }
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

    /// A thread's flank and its net: a line from 3 mm off the axis to 2.5 mm,
    /// up a third of the climb of 1 mm.
    fn flank() -> (NurbsSurface<f64>, ScrewNet) {
        use geom::surfaces::screw_fit;
        let (from, to) = (Point3::new(3e-3, 0.0, 0.0), Point3::new(2.5e-3, 0.0, 3e-4));
        let stated = geom::SweptByScrew {
            screw: geom::Screw {
                frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                climb: 1e-3,
            },
            curve: geom::Curve3::line(from, geom_core::UnitVec3::along(to - from)),
            span: (0.0, (to - from).norm()),
            rise: 1e-3,
        };
        let tol = geom_core::Tol::witness();
        let flat = screw_fit::fit_section(&stated, tol).unwrap();
        let spans = screw_fit::turn_spans(&stated.screw, stated.rise, flat.reach(), tol).unwrap();
        let wall = screw_fit::wall(&stated, &flat, spans).unwrap().fit;
        let net = ScrewNet::read(&stated, &wall).unwrap();
        (wall, net)
    }

    /// The band of the tolerance that the wall is fitted to.
    fn fitted() -> Band {
        let eps = geom_core::Tol::witness().eps();
        Band::new(eps, 10.0 * eps).unwrap()
    }

    /// The column of [`flank`] at 2.75 mm, and what a cylinder about the axis is
    /// to it.
    fn at_mid_depth(wall: &NurbsSurface<f64>, net: &ScrewNet) -> (KnownLine, AboutAxis) {
        let radius = 2.75e-3;
        let found = net.columns_at(radius, fitted().escalate()).unwrap();
        let [column] = found[..] else {
            panic!("one column: {found:?}")
        };
        let about = AboutAxis {
            radius,
            apart: 0.0,
            across: column.across,
        };
        let line = KnownLine::of(wall, (ChartAxis::U, column.u), None).unwrap();
        (line, about)
    }

    /// **Every bound of a column is charged**: what the cylinder's radius is
    /// off the column's, how far its axis stands aside, and what the column is
    /// off the wall, each in how far off the two it is said to lie and, over
    /// the sine, in how far the wall's own meeting stands from it.
    #[test]
    fn a_columns_certificate_charges_every_bound() {
        let (wall, net) = flank();
        let (line, about) = at_mid_depth(&wall, &net);
        let extent = geom_core::test_support::fixture_lever(Interval::point(1.0));
        let ask = |line: &KnownLine, about: &AboutAxis| {
            column_limbs(line, (&wall, &net, about), extent, fitted())
        };
        let (clean, pad) = ask(&line, &about).expect("proved");
        // The column's own points off the cylinder, at every height.
        let end = wall.knot_values_v().domain().1;
        let sampled = (0..=400)
            .map(|k| line.curve().eval(end * f64::from(k) / 400.0))
            .map(|p| (p.x.hypot(p.y) - about.radius).abs())
            .fold(0.0, f64::max);
        let hull = clean.hull_sup;
        assert!(
            sampled <= hull && hull <= 6.0 * sampled + 1e-14,
            "{hull:e} for {sampled:e}"
        );
        assert!(clean.tube_transversality <= about.across);
        assert!(clean.tube_transversality >= 0.999 * about.across);
        let (by, sine) = (0.4 * fitted().zero(), about.across);
        let near = |x: f64, want: f64| (x - want).abs() <= 1e-3 * want;
        let wider = AboutAxis {
            radius: about.radius + by,
            ..about
        };
        let aside = AboutAxis { apart: by, ..about };
        for (what, about) in [("a radius", wider), ("an axis", aside)] {
            let (read, held) = ask(&line, &about).expect(what);
            let more = read.hull_sup - clean.hull_sup;
            // The radius's own interval is about the column's, either way.
            assert!(
                more <= by * 1.001 && read.hull_sup >= by,
                "{what}: {more:e}"
            );
            assert!(held >= by / sine, "{what}: {held:e}");
        }
        let (_, held) = ask(&line, &aside).expect("proved");
        assert!(near(held - pad, by / sine), "{held:e}, {pad:e}");
        // The column moved along the axis: off the wall, and not off the
        // cylinder, though it is charged against both.
        let mut moved = line.clone();
        moved.line = moved.line.map_points(|p| p + Vec3::unit_z() * by);
        let (read, held) = ask(&moved, &about).expect("proved");
        assert!(near(read.hull_sup - clean.hull_sup, by), "{read:?}");
        assert!(
            near(held - pad, by * (1.0 + 2.0 / sine)),
            "{held:e}, {pad:e}"
        );
        // The wall's own point on the cylinder of the wider radius, on a row,
        // is within the pad that its column is given.
        let (_, held) = ask(&line, &wider).expect("proved");
        for v in [0.0, 0.13, 0.5, 0.77, 1.0].map(|v| v * end) {
            let off = |u: f64| {
                let p = wall.eval(u, v);
                p.x.hypot(p.y) - wider.radius
            };
            let (mut lo, mut hi) = (line.at - 1e-2, line.at + 1e-2);
            assert!(off(lo) > 0.0 && off(hi) < 0.0, "falls along the flank");
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if off(mid) > 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let apart = (wall.eval(lo, v) - wall.eval(line.at, v)).norm();
            assert!(
                apart <= held && held <= 3.0 * apart,
                "{v}: {apart:e} of {held:e}"
            );
        }
    }

    #[test]
    fn a_column_off_its_cylinder_or_along_it_is_refused() {
        let (wall, net) = flank();
        let (line, about) = at_mid_depth(&wall, &net);
        let extent = geom_core::test_support::fixture_lever(Interval::point(1.0));
        let ask = |line: &KnownLine, about: AboutAxis| {
            column_limbs(line, (&wall, &net, &about), extent, fitted()).expect_err("refused")
        };
        for by in [5.0, 100.0].map(|k| k * fitted().zero()) {
            let wider = AboutAxis {
                radius: about.radius + by,
                ..about
            };
            let mut moved = line.clone();
            moved.line = moved.line.map_points(|p| p + Vec3::unit_z() * by);
            for refused in [
                ask(&line, wider),
                ask(&line, AboutAxis { apart: by, ..about }),
                ask(&moved, about),
            ] {
                assert!(
                    matches!(
                        refused,
                        SsiError::CertificateEscalated { .. }
                            | SsiError::UnsupportedCertificate { .. }
                    ),
                    "{by:e}: {refused:?}"
                );
            }
        }
        for across in [0.0, -0.1, 5.0 * fitted().zero()] {
            let refused = ask(&line, AboutAxis { across, ..about });
            assert!(
                matches!(
                    refused,
                    SsiError::CertificateEscalated { .. } | SsiError::UnsupportedCertificate { .. }
                ),
                "{across}: {refused:?}"
            );
        }
    }
}
