//! **The orientation of a face's boundary polygon in the face's chart**: the one
//! statement of the rule, for a reader that holds a face's `sense` bit
//! and a polygon in its chart's `(u, v)` plane. The file also holds the
//! read of the orientation a polygon of float points HAS
//! ([`PolygonOrientation::of_polygon`]): exact where its coordinates span
//! at most `2⁹⁶¹`, and past that never a wrong sign.
//!
//! # The rule
//!
//! The polygon a face's boundary draws round the face's region in its
//! chart winds COUNTER-CLOCKWISE exactly when `Face::sense` is set
//! ([`PolygonOrientation::of_face`]). Three facts make it, and none of them
//! is a kind of surface:
//!
//! 1. A loop runs with its face's interior on its left, seen with the
//!    face's outward normal toward the viewer (DESIGN, "Orientation is
//!    one rule").
//! 2. The outward normal is the chart normal where `sense` is set and
//!    its negation where it is not
//!    ([`crate::OutwardNormal::from_chart`]).
//! 3. The chart normal is `∂u × ∂v`, so a chart carries the `(u, v)`
//!    plane's counter-clockwise turn onto the turn that is
//!    counter-clockwise seen with the chart normal toward the viewer.
//!    `geom::Surface` states this of each analytic chart, and a spline
//!    chart's normal is `S_u × S_v` by definition
//!    (`geom::Surface::normal`).
//!
//! So it holds on every chart, analytic or spline, wherever the chart
//! is regular; `the_rule_holds_on_every_chart` reads it off each kind.
//! A ring bounds its face from inside and winds the other way.
//!
//! # What it is not
//!
//! The orientation is a fact about a polygon in the chart. A VECTOR on the
//! face's outward side — a normal, a loop's 3-D vector area — is turned
//! by the bit through [`crate::OutwardNormal::from_chart`], not here.

/// The orientation of a closed polygon in a chart's `(u, v)` plane, `u`
/// to the right and `v` up. Not a turning number: how often a loop's
/// lift goes round a chart's period is `topo::pcurves::Winding`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolygonOrientation {
    /// Its region on the left of every side.
    CounterClockwise,
    /// Its region on the right of every side.
    Clockwise,
}

impl PolygonOrientation {
    /// **The rule** (module docs): the orientation of the polygon a face of
    /// sense `sense` draws round its region in its chart.
    ///
    /// `sense` is a `Face::sense` the caller resolved, never a decided
    /// sign.
    #[must_use]
    pub fn of_face(sense: crate::FaceSense) -> Self {
        if sense.same_sense() {
            Self::CounterClockwise
        } else {
            Self::Clockwise
        }
    }

    /// **The orientation the polygon `points` draws**: the sign of the
    /// area of the closed polygon through those float points. `None` for
    /// an area of zero, where a coordinate is not finite, and for the
    /// small areas the last sentence below names.
    ///
    /// Twice the area is a sum of `2n` products of coordinates (`n` the
    /// count of points), each formed and summed error-free
    /// ([`geom_core::exact::Expansion`]), after a power-of-two scaling
    /// that puts the largest coordinate in `[2⁴⁷⁶, 2⁴⁷⁷)`, where no count
    /// of such products overflows. Where every nonzero coordinate is at
    /// least `2⁻⁹⁶¹` times the largest, each scales exactly to at least
    /// `2⁻⁴⁸⁵` and every product keeps its residual, so the sign is exact
    /// and `None` means an area of exactly zero (a retraced loop, wherever
    /// it lies). Past that span a product's residual can underflow, and a
    /// coordinate scaled down below the normal range rounds, which moves
    /// twice the scaled area by at most `n·2⁻⁵⁹⁵`; the sign is read only
    /// where the sum's leading component clears four times that, so it is
    /// never wrong, and **for a polygon whose coordinates span more than
    /// `2⁹⁶¹`, twice an area below `n·2⁻¹⁵⁴⁴` times the largest coordinate
    /// squared may read as none**.
    #[must_use]
    pub fn of_polygon(points: &[[f64; 2]]) -> Option<Self> {
        // The largest and the smallest nonzero magnitude, in one fold.
        let (largest, smallest) =
            points
                .iter()
                .flatten()
                .try_fold((0.0_f64, f64::INFINITY), |(hi, lo), c| {
                    let a = c.abs();
                    c.is_finite()
                        .then(|| (hi.max(a), if a > 0.0 { lo.min(a) } else { lo }))
                })?;
        if largest == 0.0 {
            return None;
        }
        let k = SCALED_TOP - exponent(largest);
        let exact = exponent(smallest) + k >= EXACT_FLOOR;
        // Two factors, each normal, reach a subnormal largest.
        let (first, second) = (
            geom_core::pow2(k.min(1000)),
            geom_core::pow2(k - k.min(1000)),
        );
        let at = |i: usize| {
            let [u, v] = points[i % points.len()];
            (u * first * second, v * first * second)
        };
        let mut twice = geom_core::exact::Expansion::default();
        for i in 0..points.len() {
            let ((pu, pv), (qu, qv)) = (at(i), at(i + 1));
            twice.add_expansion(&geom_core::exact::Expansion::product(pu, qv));
            twice.add_expansion(&geom_core::exact::Expansion::product(-qu, pv));
            // Kept short: a long loop's sum would otherwise carry a
            // component per term.
            if i % 32 == 31 {
                twice = twice.compressed();
            }
        }
        // The last component carries the sign; none means zero.
        let top = twice.components().last().copied().unwrap_or(0.0);
        if !exact && top.abs() <= 4.0 * points.len() as f64 * LOSS_PER_POINT {
            return None;
        }
        if top > 0.0 {
            Some(Self::CounterClockwise)
        } else if top < 0.0 {
            Some(Self::Clockwise)
        } else {
            None
        }
    }

    /// Whether the polygon's region lies to the LEFT of each of its
    /// sides, walked in the polygon's order.
    #[must_use]
    pub fn interior_is_left(self) -> bool {
        self == Self::CounterClockwise
    }

    /// A signed value read on the LEFT of the polygon's sides — a
    /// coordinate, a direction, a step — taken to its region's side:
    /// itself where the region is on the left, negated where it is on
    /// the right.
    #[must_use]
    pub fn to_interior<V: core::ops::Neg<Output = V>>(self, left: V) -> V {
        match self {
            Self::CounterClockwise => left,
            Self::Clockwise => -left,
        }
    }

    /// Whether the polygon's region lies on some side of its sides,
    /// given whether their LEFT does.
    #[must_use]
    pub fn interior_is_on(self, left_is_on: bool) -> bool {
        left_is_on == self.interior_is_left()
    }
}

/// The exponent the largest coordinate is scaled to. A scaled product is
/// below `2⁹⁵⁴`, so `2·usize::MAX` of them sum below `2¹⁰¹⁹`, and an
/// expansion's running sums (each under twice the sum of what it has
/// added) stay finite.
// work-bound: unspendable — no loop: an exponent
const SCALED_TOP: i32 = 476;

/// The least scaled exponent at which every product keeps its residual:
/// two factors of exponents `a + b ≥ −970` have a product whose residual
/// is a multiple of `2^(a+b−104) ≥ 2⁻¹⁰⁷⁴`. A coordinate at or above
/// `2^EXACT_FLOOR` scaled is also normal, so its scaling was exact.
// work-bound: unspendable — no loop: an exponent
const EXACT_FLOOR: i32 = -485;

/// What one point can move twice the scaled area by, beyond
/// [`EXACT_FLOOR`]: each of its two products loses at most `2⁻¹⁰⁷⁵` to its
/// own rounding, and at most `2·2⁴⁷⁷·2⁻¹⁰⁷⁵` to its factors' rounding when
/// they were scaled down (each by at most `2⁻¹⁰⁷⁵`, against a factor below
/// `2⁴⁷⁷`): `2^(SCALED_TOP − 1072)` a product at most, `2⁻⁵⁹⁵` a point,
/// `B = n·2⁻⁵⁹⁵` in all.
///
/// The components below the expansion's leading one sum to at most half
/// of it. Grow-Expansion keeps an expansion nonadjacent (Shewchuk, Lemma
/// 12): no two components overlap or touch in their bits, so those below
/// the leading one sum to less than half its lowest set bit. Compress
/// leaves the leading component the rounded sum of all of them.
/// So the sum lies within `[top/2, 3·top/2]`. Read where `|top| > 4B`, the
/// sum exceeds `2B`, past the loss, and its sign is the area's; an area
/// whose twice exceeds `7B` leaves a sum above `6B`, whose leading
/// component exceeds `4B`, and reads its sign. Against a largest
/// coordinate squared of at least `2⁹⁵²` scaled, `7B` is below
/// `n·2⁻¹⁵⁴⁴` of it.
const LOSS_PER_POINT: f64 = geom_core::pow2(SCALED_TOP - 1071);

/// The exponent of a positive finite magnitude
/// ([`geom_core::exact::exponent`]).
fn exponent(x: f64) -> i32 {
    geom_core::exact::exponent(x).unwrap_or_else(|| unreachable!("a positive finite magnitude"))
}

#[cfg(test)]
#[path = "polygon_orientation_rows.rs"]
mod rows;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Vec3};

    use super::PolygonOrientation;
    use crate::OutwardNormal;

    const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);
    const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
    const O: Point3<f64> = Point3::new(0.3, -0.2, 0.1);

    /// One chart of each kind, with a regular point of it. The cone's
    /// two rows are its two nappes and the torus's its outer and inner
    /// halves, where the chart normal leans off and toward the axis.
    fn charts() -> Vec<(&'static str, Surface<f64>, (f64, f64))> {
        let saddle = {
            let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let control = vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.4),
                Point3::new(1.0, 0.0, 0.3),
                Point3::new(1.0, 1.0, -0.2),
            ];
            NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
        };
        let cone = || {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(O, Z, X),
                geom::ConeSlope::fixture_half_angle(0.4),
            ))
        };
        let torus = || Surface::Torus {
            frame: geom::Frame::new(O, Z, X),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        vec![
            (
                "plane",
                Surface::Plane {
                    frame: geom::Frame::new(O, Z, X),
                },
                (0.3, -0.4),
            ),
            (
                "cylinder",
                Surface::Cylinder {
                    frame: geom::Frame::new(O, Z, X),
                    radius: geom::Radius::fixture(0.7, geom_core::Tol::witness()),
                },
                (1.1, 0.4),
            ),
            ("cone", cone(), (2.0, 0.8)),
            (
                "cone, its other half",
                geom::test_support::half(&cone(), -1.0),
                (2.0, 0.8),
            ),
            (
                "sphere",
                Surface::Sphere {
                    frame: geom::Frame::new(O, Z, X),
                    radius: geom::Radius::fixture(0.9, geom_core::Tol::witness()),
                },
                (4.0, -0.6),
            ),
            ("torus, outer half", torus(), (0.5, 0.3)),
            ("torus, inner half", torus(), (0.5, 2.9)),
            (
                "spindle",
                Surface::Spindle {
                    frame: geom::Frame::new(O, Z, X),
                    sheet: geom::SpindleSheet::fixture(-0.4, 1.0, geom_core::Tol::witness()),
                },
                (5.0, 0.2),
            ),
            ("spline", Surface::Nurbs(saddle.into()), (0.4, 0.6)),
        ]
    }

    /// The 3-D vector area of the closed cycle `pts`, about its first
    /// point: on the side its turn is counter-clockwise seen from.
    fn vector_area(pts: &[Point3<f64>]) -> Vec3<f64> {
        let o = pts[0];
        (0..pts.len()).fold(Vec3::new(0.0, 0.0, 0.0), |sum, i| {
            sum + (pts[i] - o).cross(pts[(i + 1) % pts.len()] - o)
        })
    }

    /// The rule, read off every chart kind at both senses and both
    /// orientations: a small square about a regular chart point is walked in
    /// 3-D with the face's interior on its left about the face's outward
    /// normal exactly when it is oriented in the chart as
    /// [`PolygonOrientation::of_face`] says. A chart whose `∂u × ∂v` ran against the normal `sense` signs
    /// would red its row at both senses.
    #[test]
    fn the_rule_holds_on_every_chart() {
        const H: f64 = 1e-3;
        for (name, surface, (u, v)) in charts() {
            let ccw = [
                (u - H, v - H),
                (u + H, v - H),
                (u + H, v + H),
                (u - H, v + H),
            ];
            let cw = [ccw[3], ccw[2], ccw[1], ccw[0]];
            for sense in [true, false] {
                let outward = OutwardNormal::from_chart(
                    surface.normal(u, v),
                    crate::FaceSense::of_same_sense(sense),
                )
                .vec();
                for (polygon, drawn) in [
                    (ccw, PolygonOrientation::CounterClockwise),
                    (cw, PolygonOrientation::Clockwise),
                ] {
                    let points = polygon.map(|(u, v)| [u, v]);
                    assert_eq!(
                        PolygonOrientation::of_polygon(&points),
                        Some(drawn),
                        "{name}: the fixture's own polygon"
                    );
                    let walked: Vec<Point3<f64>> =
                        polygon.iter().map(|&(u, v)| surface.eval(u, v)).collect();
                    let interior_left = vector_area(&walked).dot(outward);
                    assert!(
                        interior_left.abs() > 1e-9,
                        "{name}: the square has no area in 3-D ({interior_left:e})"
                    );
                    assert_eq!(
                        interior_left > 0.0,
                        drawn
                            == PolygonOrientation::of_face(crate::FaceSense::of_same_sense(sense)),
                        "{name}, sense {sense}: a {drawn:?} polygon bounds the face \
                         exactly when the rule names that orientation ({interior_left:e})"
                    );
                }
            }
        }
    }

    /// On the analytic charts the outward normal a holder of a carrier
    /// and the bit reads is the implicit gradient's
    /// ([`crate::implicit_outward_normal`]), not `∂u × ∂v` folded. The
    /// rule is stated against the second, so the two must name one side
    /// wherever a reader pairs an orientation with the first.
    #[test]
    fn the_implicit_outward_normal_is_the_chart_normals_side() {
        for (name, surface, (u, v)) in charts() {
            if surface.spline_chart().is_some() {
                continue;
            }
            for sense in [true, false] {
                let chart = OutwardNormal::from_chart(
                    surface.normal(u, v),
                    crate::FaceSense::of_same_sense(sense),
                )
                .vec();
                let implicit = crate::implicit_outward_normal(
                    &surface,
                    crate::FaceSense::of_same_sense(sense),
                    surface.eval(u, v),
                )
                .vec();
                assert!(
                    chart.dot(implicit) > 0.99,
                    "{name}, sense {sense}: chart {chart:?} against implicit {implicit:?}"
                );
            }
        }
    }

    /// The folded forms agree with `interior_is_left`: a value on the
    /// left is kept exactly where the region is on the left, and a side
    /// holds the region exactly where it holds the left there.
    #[test]
    fn the_folded_forms_read_the_interior_side() {
        for orientation in [
            PolygonOrientation::CounterClockwise,
            PolygonOrientation::Clockwise,
        ] {
            let left = orientation.interior_is_left();
            assert_eq!(orientation.to_interior(1.0) > 0.0, left, "{orientation:?}");
            assert_eq!(orientation.to_interior(-2_i32) < 0, left, "{orientation:?}");
            assert_eq!(orientation.interior_is_on(true), left, "{orientation:?}");
            assert_eq!(orientation.interior_is_on(false), !left, "{orientation:?}");
        }
    }

    /// **A tiny loop far from the chart's origin reads its true sign.**
    /// A clockwise triangle of side 1e-6 at (977.1, 883.9): a float sum
    /// about the origin reads it counter-clockwise (+1.2e-10, its terms
    /// near 8.6e5 and its area 1e-12). Red where the sum rounds.
    #[test]
    fn a_tiny_loop_far_from_the_origin_reads_its_sign() {
        let far = [[977.1, 883.9], [977.1, 883.900_001], [977.100_001, 883.9]];
        assert_eq!(
            PolygonOrientation::of_polygon(&far),
            Some(PolygonOrientation::Clockwise)
        );
        let near = [[0.0, 0.0], [0.0, 1e-6], [1e-6, 0.0]];
        assert_eq!(
            PolygonOrientation::of_polygon(&near),
            Some(PolygonOrientation::Clockwise)
        );
    }

    /// **A retraced loop has no orientation**, wherever it lies and however
    /// many chords it has: out along 2 to 39 chords of an arc and back
    /// through the same points, at ten places. Its area is exactly zero;
    /// a sum about any of its own points rounds it to a sign. Red where
    /// the sum is not exact.
    #[test]
    fn a_retraced_loop_reads_no_orientation() {
        for place in 0..10_i32 {
            let (cu, cv) = (
                137.0 * f64::from(place) - 600.0,
                91.0 * f64::from(place * place) - 400.0,
            );
            let r = 0.3 + 0.07 * f64::from(place);
            for chords in 2..40_i32 {
                let out: Vec<[f64; 2]> = (0..=chords)
                    .map(|k| {
                        let t = 1.3 * f64::from(k) / f64::from(chords) + 0.2 * f64::from(place);
                        [cu + r * libm::cos(t), cv + r * libm::sin(t)]
                    })
                    .collect();
                let back = out[1..out.len() - 1].iter().rev().copied();
                let loop_: Vec<[f64; 2]> = out.iter().copied().chain(back).collect();
                assert_eq!(
                    PolygonOrientation::of_polygon(&loop_),
                    None,
                    "place {place}, {chords} chords"
                );
            }
        }
    }

    /// **A near-slit of positive area reads its sign**: out to (1001,
    /// 1000) and back to the start through a point one ulp above the
    /// slit's middle. Red where the area rounds away.
    #[test]
    fn a_near_slit_reads_its_sign() {
        let up = [
            [1000.0, 1000.0],
            [1001.0, 1000.0],
            [1000.5, f64::next_up(1000.0)],
        ];
        assert_eq!(
            PolygonOrientation::of_polygon(&up),
            Some(PolygonOrientation::CounterClockwise)
        );
        let down = [up[0], up[1], [1000.5, f64::next_down(1000.0)]];
        assert_eq!(
            PolygonOrientation::of_polygon(&down),
            Some(PolygonOrientation::Clockwise)
        );
    }

    /// **A poisoned or empty polygon has no orientation.**
    #[test]
    fn a_non_finite_or_pointless_polygon_reads_none() {
        let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        for bad in [f64::NAN, f64::INFINITY] {
            let mut p = square;
            p[2][1] = bad;
            assert_eq!(PolygonOrientation::of_polygon(&p), None, "{bad}");
        }
        assert_eq!(PolygonOrientation::of_polygon(&[]), None);
        assert_eq!(
            PolygonOrientation::of_polygon(&square),
            Some(PolygonOrientation::CounterClockwise)
        );
    }
}
