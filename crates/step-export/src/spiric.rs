//! The spiric's export-only spline and the bound it is certified to.
//!
//! STEP has no entity for a spiric (`docs/CURVED-SPIRIC-DESIGN.md`), so
//! the file carries a quintic spline through points of it, and states how
//! far the two may stand apart.
//!
//! # The bound
//!
//! `S` is the spline and `P` the spiric, each over the spline's parameter
//! `τ ∈ [0, 1]`, with `v = t₀ + (t₁ − t₀)·τ`. Take a cell `[a, b]` of
//! width `h` on which `S` is one quintic, and let `H` be the quintic that
//! agrees with `P` in value and in its first two derivatives at both ends.
//! Then `S − P = (H − P) + (S − H)`, and on the cell
//!
//! ```text
//! ‖H − P‖ ≤ (h⁶/64)·sup‖P⁽⁶⁾‖/6!
//! ‖S − H‖ ≤ e₀ + (5/16)·h·e₁ + (1/32)·h²·e₂,
//!     eₖ = the larger of ‖S⁽ᵏ⁾ − P⁽ᵏ⁾‖ at a and at b
//! ```
//!
//! The first is Hermite's remainder, `P⁽⁶⁾(ξ)·(τ − a)³(b − τ)³/6!` along
//! any unit direction. The second is because `S − H` is itself a quintic,
//! so it is the Hermite combination of its own end data, with these sums
//! of weights at the fraction `x` of the cell, where `u = x(1 − x) ≤ 1/4`:
//! 1 for the two values (neither weight is negative), `h·u(1 + u)` for the
//! first derivatives and `h²·u²/2` for the second.
//!
//! **Nothing about how `S` was built enters.** Its end conditions, and
//! the rounding of its solve and of the sampled points, are in the `eₖ`,
//! which are read off the spline as it is written. Every term is
//! evaluated in interval arithmetic, so the bound holds for the exact
//! curves of the stored numbers, its own rounding included. The printer
//! writes each number so that it reads back to the same bits
//! ([`crate::fmt_real`]), so it holds for the file's curve too.
//!
//! # The degree
//!
//! The error falls as `h⁶`, where a cubic's falls as `h⁴`: at an
//! uncertainty of `1.37e-12` m, a cubic takes 1024 intervals over 1.8 rad of
//! a rim that this takes 128 over.

use geom::{Curve3, NurbsCurve3};
use geom_core::interval::{certified_hi, max_bound, norm_sup};
use geom_core::scalar_map::Included as _;
use geom_core::{Interval, Point3, Real as _, Vec3};
use topo::EdgeKey;

use crate::StepExportError;

/// The spline's degree (module docs).
const DEGREE: usize = 5;

/// The most node intervals the search spends before it refuses. A file
/// whose one curve carries a thousand spans is past the point where an
/// approximation is the right answer.
const MAX_INTERVALS: u32 = 1024;

/// The fewest node intervals: the least power of two whose nodes, one more
/// than its intervals, number at least the `DEGREE + 1` that the
/// interpolation needs.
const MIN_INTERVALS: u32 = 8;

/// The **export-only** spline of the spiric `carrier` over its span
/// `(t0, t1)`, with the bound in metres that it is certified to (module
/// docs).
///
/// The spline interpolates the carrier at the ends of `n` evenly spaced
/// intervals, on the parameter `τ = (v − t₀)/(t₁ − t₀)`, since a fit's
/// parameters run from 0 to 1. `n` is the least power of two, from
/// [`MIN_INTERVALS`] to [`MAX_INTERVALS`], whose bound is at most `eps / 4`: the
/// quarter keeps the spline off the margin of the gate that adopts it
/// when the file is read back.
///
/// The bound returned is the one achieved, and not the tolerance asked
/// for, since the fewest intervals meet a loose tolerance with room to
/// spare.
///
/// # Errors
///
/// [`StepExportError::UnsupportedCurve`] when `carrier` is no spiric,
/// when no admissible number of intervals meets the bound, or when the fit
/// itself refuses. The bound carries the rounding of its own evaluation,
/// which grows with the distance from the origin and is several times the
/// spline's own, so far enough out a fine tolerance is refused that the
/// spline meets
/// (`work/export/a-spirics-certificate-loses-a-fine-uncertainty-tens-of-metres-from-the-origin.md`).
pub fn spiric_export_spline(
    eps: f64,
    carrier: &Curve3<f64>,
    edge: EdgeKey,
    span: (f64, f64),
) -> Result<(NurbsCurve3<f64>, f64), StepExportError> {
    fitted(eps, carrier, span).map_err(|kind| StepExportError::UnsupportedCurve { edge, kind })
}

/// [`spiric_export_spline`] apart from the edge that its refusal names.
fn fitted(
    eps: f64,
    carrier: &Curve3<f64>,
    span: (f64, f64),
) -> Result<(NurbsCurve3<f64>, f64), &'static str> {
    let mut intervals = MIN_INTERVALS;
    while intervals <= MAX_INTERVALS {
        let spline = interpolant(carrier, span, intervals)?;
        let bound = certified_error(&spline, carrier, span, intervals)
            .ok_or("spiric: the edge's carrier is another kind")?;
        if bound <= eps / 4.0 {
            return Ok((spline, bound));
        }
        intervals *= 2;
    }
    Err("spiric: export tolerance not met")
}

/// The spline through `carrier` at the ends of `intervals` even parts of
/// its span.
fn interpolant(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    intervals: u32,
) -> Result<NurbsCurve3<f64>, &'static str> {
    let params: Vec<f64> = even(intervals).collect();
    let points: Vec<Point3<f64>> = params
        .iter()
        .map(|tau| carrier.eval(t0 + (t1 - t0) * tau))
        .collect();
    NurbsCurve3::interpolate_with_params(&points, DEGREE, &params)
        .map_err(|_| "spiric: the export-only interpolation refused")
}

/// The ends of `cells` even intervals of `[0, 1]`.
fn even(cells: u32) -> impl Iterator<Item = f64> {
    (0..=cells).map(move |i| f64::from(i) / f64::from(cells))
}

/// An upper bound on `‖S(τ) − P(t₀ + (t₁ − t₀)·τ)‖` over `[0, 1]`, `S` the
/// `spline` and `P` the spiric `carrier` (module docs), `NaN` where a term
/// has none. `None` when `carrier` is no spiric.
///
/// The cells are `cells` even ones, cut again at the spline's own
/// breakpoints, so the spline is one quintic on each whatever `cells` is.
fn certified_error(
    spline: &NurbsCurve3<f64>,
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    cells: u32,
) -> Option<f64> {
    let runs: Vec<(f64, usize)> = spline.knot_values().runs().collect();
    assert!(
        spline.knot_values().degree() == DEGREE
            && runs[1..runs.len() - 1]
                .iter()
                .all(|(_, run)| run + 2 <= DEGREE),
        "the bound reads one second derivative at each knot of a quintic"
    );
    let mut stations: Vec<f64> = even(cells)
        .chain(runs.iter().map(|(knot, _)| *knot))
        .collect();
    stations.sort_by(f64::total_cmp);
    stations.dedup();

    // from_f64: concrete — a stored parameter, a whole number or an `f64`
    // bound, as its point
    let point = Interval::from_f64;
    let spline = spline.included::<Interval>();
    let carrier = carrier.included::<Interval>();
    let start = point(t0);
    let turn = point(t1) - start;
    // `‖S⁽ᵏ⁾ − P⁽ᵏ⁾‖` for `k = 0, 1, 2` at each station.
    let apart: Vec<[f64; 3]> = stations
        .iter()
        .map(|&tau| {
            let v = start + turn * point(tau);
            let (s, s1, s2) = spline.ders(point(tau));
            let (p, p1) = carrier.ders1(v);
            [
                size(s - p),
                size(s1 - p1 * turn),
                size(s2 - carrier.deriv2(v) * turn.powi(2)),
            ]
        })
        .collect();
    stations
        .windows(2)
        .zip(apart.windows(2))
        .map(|(cell, apart)| {
            let h = point(cell[1]) - point(cell[0]);
            let over = start + turn * Interval::from_bounds(cell[0], cell[1]);
            // `P⁽⁶⁾/6!` over the cell.
            let sixth = geom_brep::spiric_taylor_over(&carrier, over, 6)?;
            let remainder = (h * turn).powi(6) * point(size(sixth)) / point(64.0);
            let [e0, e1, e2] = [0, 1, 2].map(|k: usize| point(max_bound(apart[0][k], apart[1][k])));
            let ends = e0 + h * e1 * point(5.0 / 16.0) + h.powi(2) * e2 * point(1.0 / 32.0);
            Some(certified_hi(remainder + ends))
        })
        .try_fold(0.0, |worst, cell| Some(max_bound(worst, cell?)))
}

/// An upper bound on `‖v‖`, `NaN` where the enclosure is refused.
fn size(v: Vec3<Interval>) -> f64 {
    norm_sup(&[v.x, v.y, v.z])
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use core::f64::consts::TAU;

    use geom::{Frame, RingTorus};
    use geom_core::Tol;
    use geom_core::spline::KnotVector;

    use super::*;

    /// The spiric `(R, r, d)` about `at`, on a frame off the axes.
    fn spiric(at: Point3<f64>, (major, minor, offset): (f64, f64, f64)) -> Curve3<f64> {
        Curve3::Spiric {
            frame: Frame::new(at, Vec3::new(0.6, 0.0, 0.8), Vec3::new(0.0, 1.0, 0.0)),
            ring: RingTorus::fixture(major, minor, Tol::witness()),
            offset,
        }
    }

    /// The largest distance between the two over evenly spaced parameters,
    /// whose number no interval count divides.
    fn sampled(spline: &NurbsCurve3<f64>, carrier: &Curve3<f64>, (t0, t1): (f64, f64)) -> f64 {
        even(1009)
            .map(|tau| {
                spline
                    .eval(tau)
                    .distance(carrier.eval(t0 + (t1 - t0) * tau))
            })
            .fold(0.0, f64::max)
    }

    /// **The certified bound holds the sampled distance**, over tori, plane
    /// offsets up to a ten-thousandth of the pinch at `R − r`, spans and
    /// tolerances. Every arc here certifies at every ε the kernel runs at,
    /// and so does a whole turn up to nine tenths of the way to the pinch.
    /// Nearer the pinch each torus states the finest ε that its whole turn
    /// certifies at, and a finer one may refuse.
    #[test]
    fn the_bound_holds_the_sampled_distance() {
        for (major, minor, turn_at_99, turn_at_9999) in [
            (0.09375, 0.0703125, 1e-9, 1e-4),
            (1.2, 0.275, 1.37e-12, 1e-6),
            (1.0, 0.05, 1.37e-12, 1e-9),
        ] {
            for (part, turn_at) in [
                (-0.01, 1.37e-12),
                (0.5, 1.37e-12),
                (-0.9, 1.37e-12),
                (0.99, turn_at_99),
                (0.9999, turn_at_9999),
            ] {
                let carrier = spiric(
                    Point3::new(1.0, -2.0, 0.5),
                    (major, minor, part * (major - minor)),
                );
                for (span, finest) in [
                    ((-0.89, 0.89), 1.37e-12),
                    ((2.9, 3.4), 1.37e-12),
                    ((0.0, TAU), turn_at),
                ] {
                    for eps in [1e-4, 1e-6, 1e-9, 1.37e-12] {
                        let what = format!("({major}, {minor}) at {part}, {span:?}, ε {eps:e}");
                        let Ok((spline, bound)) = fitted(eps, &carrier, span) else {
                            assert!(eps < finest, "{what}: refused");
                            continue;
                        };
                        let worst = sampled(&spline, &carrier, span);
                        assert!(
                            worst <= bound && bound <= eps / 4.0,
                            "{what}: {worst:e} apart, bound {bound:e}"
                        );
                    }
                }
            }
        }
    }

    /// The control points on one end's side, from the end inward, of the
    /// one-cell quintic over `turn` that agrees with `carrier` to second
    /// order at `t`: `way` is 1 at the start and −1 at the end.
    fn side(carrier: &Curve3<f64>, turn: f64, t: f64, way: f64) -> [Point3<f64>; 3] {
        let (p, p1) = carrier.ders1(t);
        let (p1, p2) = (p1 * (way * turn), carrier.deriv2(t) * turn.powi(2));
        [
            p,
            p + p1 * (1.0 / 5.0),
            p + p1 * (2.0 / 5.0) + p2 * (1.0 / 20.0),
        ]
    }

    /// The largest sampled distance between `carrier` and the one-cell
    /// quintic of the two [`side`]s, and the bound certified for it.
    fn one_cell(
        carrier: &Curve3<f64>,
        span: (f64, f64),
        [a0, a1, a2]: [Point3<f64>; 3],
        [b0, b1, b2]: [Point3<f64>; 3],
    ) -> (f64, f64) {
        let quintic = NurbsCurve3::new(
            KnotVector::unit_segment(DEGREE.try_into().unwrap()),
            vec![a0, a1, a2, b2, b1, b0],
            vec![1.0; 6],
        )
        .unwrap();
        (
            sampled(&quintic, carrier, span),
            certified_error(&quintic, carrier, span, 1).unwrap(),
        )
    }

    /// **Each term of the bound is no larger than it needs to be, and no
    /// smaller**: a one-cell quintic that agrees with the spiric to second
    /// order at both ends, and the same moved off by a constant, by a
    /// slope at each end, and by a second derivative at each end, so that
    /// one term makes up the distance each time. Moved at one end alone,
    /// either one, it is still within its bound.
    #[test]
    fn each_term_of_the_bound_is_met() {
        let carrier = spiric(Point3::origin(), (1.2, 0.275, 0.5));
        // About the inner equator, where the sixth derivative is largest and
        // turns, so its enclosure over the cell is close to its largest.
        let span = (3.1, 3.2);
        let turn = span.1 - span.0;
        let (a, b) = (
            side(&carrier, turn, span.0, 1.0),
            side(&carrier, turn, span.1, -1.0),
        );
        let off = Vec3::new(0.0, 0.0, 1e-3);
        for (what, moves, least) in [
            ("the remainder", [0.0, 0.0, 0.0], 0.9),
            ("the ends' distance", [1.0, 1.0, 1.0], 0.99),
            ("the ends' slopes", [0.0, 1.0 / 5.0, 2.0 / 5.0], 0.99),
            ("the ends' second derivatives", [0.0, 0.0, 1.0 / 20.0], 0.99),
        ] {
            let moved = |end: [Point3<f64>; 3]| [0, 1, 2].map(|k| end[k] + off * moves[k]);
            let (worst, bound) = one_cell(&carrier, span, moved(a), moved(b));
            assert!(
                worst <= bound && worst >= least * bound,
                "{what}: {worst:e} apart, bound {bound:e}"
            );
            for (end, (a, b)) in [("start", (moved(a), b)), ("end", (a, moved(b)))] {
                let (worst, bound) = one_cell(&carrier, span, a, b);
                assert!(
                    worst <= bound,
                    "{what}, at the {end} alone: {worst:e} apart, bound {bound:e}"
                );
            }
        }
    }

    /// **The remainder reads the sixth derivative over the whole cell**: a
    /// one-cell quintic about a zero of the radial part's sixth derivative,
    /// where its size at the cell's middle bounds a fiftieth of the
    /// distance.
    #[test]
    fn the_remainder_is_read_over_the_whole_cell() {
        let carrier = spiric(Point3::origin(), (1.2, 0.275, 0.85));
        let span = (2.8272, 3.0272);
        let turn = span.1 - span.0;
        let (worst, bound) = one_cell(
            &carrier,
            span,
            side(&carrier, turn, span.0, 1.0),
            side(&carrier, turn, span.1, -1.0),
        );
        assert!(worst <= bound, "{worst:e} apart, bound {bound:e}");
    }

    /// **The bound carries the rounding of its evaluation**, which grows
    /// with the distance from the origin: a rim a kilometre off certifies
    /// at `1e-9` and refuses at `1e-12`, which it meets at the origin.
    #[test]
    fn a_tolerance_below_the_certificates_rounding_is_refused() {
        let span = (-0.89, 0.89);
        let at = |x: f64| spiric(Point3::new(x, 0.0, 0.0), (0.09375, 0.0703125, 0.0078125));
        assert!(fitted(1e-12, &at(0.0), span).is_ok());
        assert!(fitted(1e-9, &at(1e3), span).is_ok());
        assert_eq!(
            fitted(1e-12, &at(1e3), span).unwrap_err(),
            "spiric: export tolerance not met"
        );
    }

    /// **The search stops at the cap**: an oval a ten-thousandth short of
    /// its pinch spends all [`MAX_INTERVALS`] at one tolerance, and refuses at
    /// one a tenth finer.
    #[test]
    fn the_search_stops_at_the_node_cap() {
        let carrier = spiric(Point3::origin(), (1.0, 0.05, 0.9999 * 0.95));
        let last = interpolant(&carrier, (0.0, TAU), MAX_INTERVALS).unwrap();
        let least = 4.0 * certified_error(&last, &carrier, (0.0, TAU), MAX_INTERVALS).unwrap();
        assert!(fitted(least, &carrier, (0.0, TAU)).is_ok());
        assert_eq!(
            fitted(0.9 * least, &carrier, (0.0, TAU)).unwrap_err(),
            "spiric: export tolerance not met"
        );
    }
}
