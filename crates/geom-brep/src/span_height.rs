//! **How far a span of one curve stands off a carrier**: the span
//! `(t0, t1)` of `C`, whose two ends lie on the carrier `D` within the
//! band, read for the greatest distance any of its points stands off
//! `D`, as a pair of margins the caller decides together
//! ([`SpanHeight`]). It is the width of a face whose two edges meet at
//! both ends, a lune or a lens, which no reading at one of those ends
//! gives: a parting levered at one end reads the span's far end, where
//! the two meet again.
//!
//! **From below**: the greatest of `D`'s distance from seven points of
//! the span, at the eighths of its parameter. Any point's distance is
//! no more than the greatest, so this is never an over-read but by the
//! rounding of its seven reads at `f64`, an ulp of the height.
//!
//! **From above**: three terms, each a length.
//! - `δ`, the farther of the span's two ends from `D`;
//! - the span's bulge off its chord: a curve whose curvature is at most
//!   `K` along an arc `L` stands no more than `K·L²/8` off the chord
//!   between its ends, the sagitta of `K/4` at `L`;
//! - `D`'s own bulge over that chord: the chord's ends lie within `δ`
//!   of two points of `D`, every point between them within `δ` of the
//!   chord of `D` between those, and that chord no more than its
//!   sagitta off `D`: nothing on a line, `h²/(R + √(R² − h²))` on a
//!   circle of radius `R`, `h` half the chord, `R` itself once `h`
//!   reaches it.
//!
//! **What it reads.** `C` a line, a circle or an ellipse, whose
//! curvature bound ([`geom::carrier_speed::curvature_hi`]) is closed-form
//! (none, `1/R`, `a/b²`); `D` a line or a
//! circle, whose distance from a point is exact in closed form. Every
//! other pair has no reading here (`None`): an ellipse's or a spiric's
//! [`geom::Curve3::clearance`] is a bound from below alone, which the
//! upper bound cannot use, and a spline's is a piece walk.

use geom::Curve3;
use geom_core::{Decide, Margin};

/// **A span's height off a carrier, bounded both ways**: `lower` no
/// more than the greatest distance any point of the span stands off the
/// carrier, `upper` no less. Decided together, a verdict is acted on
/// only where the two agree.
#[derive(Clone, Copy, Debug)]
pub struct SpanHeight<T> {
    /// The height from below.
    pub lower: Margin<T>,
    /// The height from above.
    pub upper: Margin<T>,
}

/// **The height of `span`'s `(t0, t1)` off `carrier`** (module docs);
/// `None` for a pair it does not read.
pub fn span_height<T: Decide>(
    span: &Curve3<T>,
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
) -> Option<SpanHeight<T>> {
    if !matches!(
        span,
        Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_)
    ) {
        return None;
    }
    let bend = geom::carrier_speed::curvature_hi(span);
    let radius = match carrier {
        Curve3::Line(_) => None,
        Curve3::Circle(c) => Some(c.radius().abs()),
        _ => return None,
    };
    let off = |t: T| carrier.clearance(span.eval(t));
    let lower = (1..8).try_fold(T::zero(), |far, i| {
        Some(far.max(off(t0 + (t1 - t0) * T::count_ratio(i, 8u32))?))
    })?;
    let (e0, e1) = (span.eval(t0), span.eval(t1));
    let delta = off(t0)?.max(off(t1)?);
    let bulge = Margin::sagitta(
        bend * T::from_f64(0.25),
        crate::extent::edge_arc_sup(span, t0, t1),
    )
    .value();
    let carrier_bulge = radius.map_or_else(T::zero, |r| {
        let h = ((e1 - e0).norm() * T::from_f64(0.5) + delta).min(r);
        h.powi(2) / (r + (r.powi(2) - h.powi(2)).max(T::zero()).sqrt())
    });
    Some(SpanHeight {
        lower: Margin::of(lower),
        upper: Margin::of(delta + bulge + carrier_bulge),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use super::span_height;
    use geom::Curve3;
    use geom_core::{Point3, Vec3};

    /// A unit circle in the `xy` plane about the origin.
    fn unit_circle() -> Curve3<f64> {
        Curve3::circle(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    }

    /// **A lune of a unit circle and a chord `2d` long stands `d²/2` off
    /// it**, to second order, read either way round, and both bounds
    /// hold that within a part in a thousand: the arc off the chord's
    /// line, and the chord off the circle.
    #[test]
    fn a_lune_of_an_arc_and_its_chord_reads_its_sagitta() {
        for d in [1e-4_f64, 1e-3, 1e-2] {
            let half = d.asin();
            // The arc about `+x`, from `-half` to `half`, and the chord
            // between its ends.
            let circle = unit_circle();
            let (p0, p1) = (circle.eval(-half), circle.eval(half));
            let line = Curve3::line(p0, geom_core::UnitVec3::exact_y());
            let s = d * d / (1.0 + (1.0 - d * d).sqrt());
            let arc = span_height(&circle, (-half, half), &line).unwrap();
            let chord = span_height(&line, (0.0, (p1 - p0).norm()), &circle).unwrap();
            for (what, h) in [
                ("the arc off the line", arc),
                ("the chord off the circle", chord),
            ] {
                let (lo, hi) = (h.lower.value(), h.upper.value());
                assert!(
                    lo <= s + 1e-15 && hi >= s - 1e-15,
                    "{what}, d {d}: [{lo:e}, {hi:e}] encloses the sagitta {s:e}, to rounding"
                );
                assert!(
                    lo >= s * (1.0 - 1e-3) && hi <= s * (1.0 + 1e-3) + 1e-15,
                    "{what}, d {d}: [{lo:e}, {hi:e}] holds the sagitta {s:e} to a part in a \
                     thousand"
                );
            }
        }
    }

    /// **The ends' distance is read into the bound from above.** The arc
    /// of [`a_lune_of_an_arc_and_its_chord_reads_its_sagitta`] off a line
    /// `e` farther out than its chord: every point of the arc stands its
    /// sagitta `s` plus `e` off the line, and both bounds hold `s + e`.
    /// Red if `δ` is dropped from the bound from above, which then reads
    /// `s` alone.
    #[test]
    fn a_span_whose_ends_stand_off_the_carrier_reads_their_distance_too() {
        let (d, e) = (1e-2_f64, 1e-3);
        let half = d.asin();
        let circle = unit_circle();
        let line = Curve3::line(
            Point3::new(half.cos() - e, 0.0, 0.0),
            geom_core::UnitVec3::exact_y(),
        );
        let s = d * d / (1.0 + (1.0 - d * d).sqrt());
        let h = span_height(&circle, (-half, half), &line).unwrap();
        let (lo, hi) = (h.lower.value(), h.upper.value());
        assert!(
            lo <= s + e + 1e-15 && hi >= s + e - 1e-15,
            "[{lo:e}, {hi:e}] encloses {:e}",
            s + e
        );
    }

    /// **An ellipse's span is bent at its greatest curvature.** The
    /// ellipse `a = 2`, `b = 1` about the end of its major axis, where it
    /// curves most (`a/b² = 2`), over `±α`, off the chord between the
    /// span's ends: it stands `2(1 − cos α)` off the chord, and the bound
    /// from above holds that. Red if the bound is bent at the least
    /// curvature, `b/a²`, which reads it eight times short.
    #[test]
    fn an_ellipse_span_is_bent_at_its_greatest_curvature() {
        let ellipse = Curve3::ellipse(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
        .unwrap();
        for alpha in [1e-3_f64, 1e-2, 0.3] {
            let (q0, q1) = (ellipse.eval(-alpha), ellipse.eval(alpha));
            let line = Curve3::line(q0, geom_core::UnitVec3::exact_y());
            assert!((q1.x - q0.x).abs() < 1e-15, "the chord runs along y");
            let truth = 2.0 * (1.0 - alpha.cos());
            for ts in [(-alpha, alpha), (alpha, -alpha)] {
                let h = span_height(&ellipse, ts, &line).unwrap();
                let (lo, hi) = (h.lower.value(), h.upper.value());
                assert!(
                    lo <= truth * (1.0 + 1e-9) + 1e-16 && hi >= truth,
                    "α {alpha}, {ts:?}: [{lo:e}, {hi:e}] encloses {truth:e}"
                );
            }
        }
    }

    /// **A spline's span, or a span off an ellipse, has no reading**: the
    /// carrier's distance is a bound from below alone.
    #[test]
    fn a_span_off_an_ellipse_is_not_read() {
        let ellipse = Curve3::ellipse(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
        .unwrap();
        assert!(span_height(&unit_circle(), (0.0, 0.1), &ellipse).is_none());
    }
}
