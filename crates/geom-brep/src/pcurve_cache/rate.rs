//! **A chart image's signed rate over a piece of its span**
//! ([`Pcurve::rate_box`]): on each chart axis, an enclosure of `u′(t)`
//! and `v′(t)` for every `t` in `[t₀, t₁]`, in chart units per unit of
//! the carrier's own parameter. The image's fourth fact beside its value
//! ([`Pcurve::eval`]), its box ([`Pcurve::chart_box`]) and its speed
//! ([`Pcurve::speed_bound`], an unsigned sup): a sign decided over a
//! piece reads the image as monotone on that axis there, which a speed
//! cannot.
//!
//! # Per form
//!
//! Each box is the form's closed-form derivative read in range
//! arithmetic over the piece, so it shrinks with the piece:
//!
//! - **Harmonic** `p0 + pa·cos t + pb·sin t + pl·t`: the derivative
//!   `pl + pb·cos t − pa·sin t` is a harmonic channel itself, boxed as
//!   [`Pcurve::chart_box`] boxes one (`harmonic_span_box`).
//! - **Iso line**: its constant velocity.
//! - **Arc rim**: the line's direction times `gd·g′`, with
//!   `g′ ∈ [1/(4m·tan(h/4))/λ, λ/(2m·sin(h/2))]` (`speed::iso_arc_rate`'s
//!   derivation, both ends; `λ` the largest end-weight skew), and `g′`
//!   down to `0` on a span not decidedly inside the arc, where the map is
//!   clamped.
//! - **Spiric**, `f = √(ρ² − d²)`, `ρ = R + r·cos t`,
//!   `f′ = −r·ρ·sin t/f`: the cap's `pm·f′ + pa·cos t`, the wall's
//!   `u′ = −κ·d·r·sin t/(ρ·f)` and `v′ = σ`; `ρ`, `f` and `sin t` read
//!   over the piece ([`geom::spiric_window`]).
//! - **Focal section**: `u′ = σ·(1 − β²)/(1 − 2β·cos E + β²)`, `cos E`
//!   over the piece; the second channel harmonic.
//! - **Projected** `ψ(C(t))`: the chart's channel gradients applied to
//!   the carrier's rate, per piece on that piece's frame box
//!   (`ProjectedImage::rate_box`).
//! - **General**: per Bézier stretch of the span, the quotient rule
//!   `C′ = (A′ − C·w′)/w` on the stretch's homogeneous controls (the
//!   convex-hull property boxes `A′`, `w′`, `w` and `C`), so a rational
//!   image is read as a polynomial one is.
//!
//! **Typed refusals** ([`NoSpeedBound`]): a span with no forward bracket
//! (`NotASpan`); a fitted image (`Fitted`: no derivative bound is wired
//! for it, as [`Pcurve::speed_bound`] has none); a net read past its
//! domain (`OutsideDomain`), or one with a stretch of no positive width
//! or weight (`NetUnbounded`); an arc rim with no sub-arc (`NoSubArc`); a
//! closed form off its regime (`OffRegime`: a spiric off the two-oval
//! regime, a focal section with `|β|` not decidedly below 1); a projected
//! piece whose lever off the chart's singular set does not decide
//! positive, and a projected image with a pole end, whose azimuth is read
//! off the reduced radial, whose rate at the pole this box does not read
//! (`ThroughSingularSet`).
//!
//! **At every scalar.** The arithmetic is the scalar's: at `Interval`
//! every product, quotient and [`Real::min`]/[`Real::max`] is outward or
//! an envelope, so the box's lower end's lower bound and upper end's upper
//! bound enclose the rate for every member of the image's numbers and of
//! `t₀`, `t₁`; at `f64` each end is a round-to-nearest bound, as
//! [`Pcurve::chart_box`]'s are. A decision the box needs (a lever, a
//! denominator decided positive) is read off the scalar's bracket
//! ([`SpanLocate::structure_positive`]), so it holds for every member.
//!
//! # Second derivative
//!
//! [`Pcurve::second_rate_box`] encloses `(u″(t), v″(t))` over a piece for
//! the forms whose second derivative is closed: a harmonic image's
//! `−pa·cos t − pb·sin t`, boxed as its rate is; an iso line's zero; an
//! arc rim's line direction times `gd·g″` (`iso_arc_second_rate_box`).
//! Every other form answers [`NoSecondRate::NoClosedForm`].
//!
//! The rows that pin each form's box against its image are `rate_rows`.

use geom_core::spline::{ParamRange, SpanLocate};
use geom_core::{Point2, Real, Vec2};

use super::speed::NoSpeedBound;
use super::{ChartWindow, FocalImage, Pcurve, SpiricImage, harmonic_form_of, harmonic_span_box};

/// A range `(lo, hi)` in the scalar.
pub(super) type Range<T> = (T, T);

/// `a·b` over two ranges: the hull of the four corner products.
pub(super) fn mul<T: Real>(a: Range<T>, b: Range<T>) -> Range<T> {
    let c = [a.0 * b.0, a.0 * b.1, a.1 * b.0, a.1 * b.1];
    hull4(c)
}

/// `a·k` for a scalar `k` of either sign.
pub(super) fn scale<T: Real>(a: Range<T>, k: T) -> Range<T> {
    let (x, y) = (a.0 * k, a.1 * k);
    (x.min(y), x.max(y))
}

/// `a + b`.
pub(super) fn add<T: Real>(a: Range<T>, b: Range<T>) -> Range<T> {
    (a.0 + b.0, a.1 + b.1)
}

/// `a − b`.
pub(super) fn sub<T: Real>(a: Range<T>, b: Range<T>) -> Range<T> {
    (a.0 - b.1, a.1 - b.0)
}

/// `a/d` over a divisor range decided positive by the caller: the hull
/// of the four corner quotients.
pub(super) fn div_pos<T: Real>(a: Range<T>, d: Range<T>) -> Range<T> {
    hull4([a.0 / d.0, a.0 / d.1, a.1 / d.0, a.1 / d.1])
}

/// `a²` over a range: `0` below where the range may hold `0`.
pub(super) fn sqr<T: Real>(a: Range<T>) -> Range<T> {
    let (x, y) = (a.0.powi(2), a.1.powi(2));
    let hi = x.max(y);
    let lo = x.min(y);
    // `lo` where the range keeps one sign, `0` where it may cross zero.
    (
        a.0.select_le_zero(a.1.select_le_zero(lo, T::zero()), lo),
        hi,
    )
}

fn hull4<T: Real>(c: [T; 4]) -> Range<T> {
    let lo = c[1..].iter().fold(c[0], |m, &x| m.min(x));
    let hi = c[1..].iter().fold(c[0], |m, &x| m.max(x));
    (lo, hi)
}

/// The range of `a·cos t + b·sin t` over `[t0, t1]`, by the harmonic
/// box ([`harmonic_span_box`]).
pub(super) fn trig_range<T: Real>(a: T, b: T, t0: T, t1: T) -> Range<T> {
    let zero = T::zero();
    let w = harmonic_span_box(
        Point2::new(zero, zero),
        Vec2::new(a, zero),
        Vec2::new(b, zero),
        Vec2::new(zero, zero),
        t0,
        t1,
    );
    (w.u_min, w.u_max)
}

/// The derivative of a harmonic image `p0 + pa·cos t + pb·sin t + pl·t`
/// over `[t0, t1]`: the harmonic `pl + pb·cos t − pa·sin t`, boxed.
fn harmonic_rate<T: Real>(pa: Vec2<T>, pb: Vec2<T>, pl: Vec2<T>, t0: T, t1: T) -> ChartWindow<T> {
    let zero = Vec2::new(T::zero(), T::zero());
    harmonic_span_box(Point2::new(pl.x, pl.y), pb, zero - pa, zero, t0, t1)
}

/// The window of two ranges.
pub(super) fn window<T: Real>(u: Range<T>, v: Range<T>) -> ChartWindow<T> {
    ChartWindow {
        u_min: u.0,
        u_max: u.1,
        v_min: v.0,
        v_max: v.1,
    }
}

/// Whether `x` is decidedly positive, for every member of its scalar.
pub(super) fn positive<T: SpanLocate>(x: T) -> bool {
    x.structure_positive()
}

impl<T: SpanLocate> Pcurve<T> {
    /// **The image's signed rate on each chart axis over `[t₀, t₁]`**
    /// (module docs of `rate`): a box holding `(u′(t), v′(t))` for every
    /// `t` in the span, in chart units per unit of the carrier's
    /// parameter, restriction-tight for every form but the arc rim's
    /// lower end (which reads `g′`'s least over the whole arc).
    ///
    /// # Errors
    ///
    /// [`NoSpeedBound`]: `NotASpan` for a span with no forward bracket;
    /// `Fitted` for a fitted image; `OutsideDomain` for a net read past
    /// its domain; `NoSubArc` for an arc rim with none; `OffRegime` for a
    /// spiric off the two-oval regime or a focal section whose `|β|` is
    /// not decidedly below one; `ThroughSingularSet` for a projected
    /// piece whose lever off the singular set is not decidedly positive,
    /// or whose azimuth is read off a pole end's reduced radial;
    /// `NetUnbounded` for a net whose stretch has no positive width or
    /// weight.
    pub fn rate_box(&self, t0: T, t1: T) -> Result<ChartWindow<T>, NoSpeedBound> {
        match (t0.structure_bracket(), t1.structure_bracket()) {
            (Some((a, _)), Some((_, b))) if a.is_finite() && b.is_finite() && a <= b => {}
            _ => return Err(NoSpeedBound::NotASpan),
        }
        match self {
            Pcurve::Harmonic { u, v } => {
                let (_, pa, pb, pl) = harmonic_form_of(*u, *v);
                Ok(harmonic_rate(pa, pb, pl, t0, t1))
            }
            Pcurve::IsoLine { line, rate, .. } => {
                let d = line.vector(*rate);
                Ok(window((d.x, d.x), (d.y, d.y)))
            }
            Pcurve::IsoArc {
                line,
                gd,
                t0: start,
                angle,
                breaks,
                ends,
                ..
            } => iso_arc_rate_box(*line, *gd, *start, *angle, breaks, ends, (t0, t1)),
            Pcurve::Fitted(_) => Err(NoSpeedBound::Fitted),
            Pcurve::General(image) => net2_rate_box(image, t0, t1),
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => spiric_rate_box((*major, *minor, *offset), image, t0, t1),
            Pcurve::FocalSection(image) => focal_rate_box(image, t0, t1),
            Pcurve::Projected(image) => image.rate_box(t0, t1),
        }
    }

    /// **Whether the image's form is defined past its span**: whether
    /// [`Pcurve::eval`] off the edge's span reads the same closed form
    /// continued, so a reader may run the image on past an end (onto the
    /// curve's next arc through a vertex) by evaluating it there. True for
    /// the closed forms (harmonic, iso line, spiric, focal section);
    /// false for an arc rim (its chart parameter is clamped to the arc), a
    /// NURBS image (past its domain the end span's polynomial is
    /// extended) and a projected image (its pieces' branches were decided
    /// over the span only).
    #[must_use]
    pub fn extends_past_span(&self) -> bool {
        match self {
            Pcurve::Harmonic { .. }
            | Pcurve::IsoLine { .. }
            | Pcurve::Spiric { .. }
            | Pcurve::FocalSection(_) => true,
            Pcurve::IsoArc { .. }
            | Pcurve::Fitted(_)
            | Pcurve::General(_)
            | Pcurve::Projected(_) => false,
        }
    }

    /// **The image's second derivative on each chart axis over
    /// `[t₀, t₁]`**: a box holding `(u″(t), v″(t))` for every `t` in the
    /// span, in chart units per unit of the carrier's parameter squared,
    /// for the forms whose second derivative has a closed form read here
    /// (module docs of `rate`, "Second derivative"). A point span reads the
    /// second derivative at that parameter.
    ///
    /// # Errors
    ///
    /// [`NoSecondRate`]: `NotASpan` for a span with no forward bracket;
    /// `NoClosedForm` for a spiric, a focal section, a projected, general
    /// or fitted image; `NoSubArc` for an arc rim with none or with a
    /// sub-arc not decidedly under a half turn; `ThroughJoint` for an arc
    /// rim's span not decidedly inside its arc (a span starting on the
    /// stored arc start itself is inside at that end; its far end, a sum,
    /// is inside only decidedly, since an edge's span may run past it
    /// inside the band, where the map is clamped), or meeting a joint
    /// between sub-arcs of unequal end weights, where the first derivative
    /// jumps.
    pub fn second_rate_box(&self, t0: T, t1: T) -> Result<ChartWindow<T>, NoSecondRate> {
        match (t0.structure_bracket(), t1.structure_bracket()) {
            (Some((a, _)), Some((_, b))) if a.is_finite() && b.is_finite() && a <= b => {}
            _ => return Err(NoSecondRate::NotASpan),
        }
        match self {
            Pcurve::Harmonic { u, v } => {
                let (_, pa, pb, _) = harmonic_form_of(*u, *v);
                let zero = Vec2::new(T::zero(), T::zero());
                let origin = Point2::new(T::zero(), T::zero());
                Ok(harmonic_span_box(
                    origin,
                    zero - pa,
                    zero - pb,
                    zero,
                    t0,
                    t1,
                ))
            }
            Pcurve::IsoLine { .. } => Ok(window((T::zero(), T::zero()), (T::zero(), T::zero()))),
            Pcurve::IsoArc {
                line,
                gd,
                t0: start,
                angle,
                breaks,
                ends,
                ..
            } => iso_arc_second_rate_box(*line, *gd, *start, *angle, breaks, ends, (t0, t1)),
            Pcurve::Spiric { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Projected(_)
            | Pcurve::General(_)
            | Pcurve::Fitted(_) => Err(NoSecondRate::NoClosedForm),
        }
    }
}

/// An arc rim's rate box: the line's direction times `gd·g′`.
fn iso_arc_rate_box<T: SpanLocate>(
    line: super::ChartLine<T>,
    gd: T,
    start: T,
    angle: T,
    breaks: &geom_core::spline::KnotVector,
    ends: &[T],
    (t0, t1): (T, T),
) -> Result<ChartWindow<T>, NoSpeedBound> {
    let spans = super::iso_arc_spans(breaks);
    if spans == 0 || !positive(angle) {
        return Err(NoSpeedBound::NoSubArc);
    }
    let m = T::count(spans);
    let h = angle / m;
    let skew = ends
        .windows(2)
        .map(|e| {
            let lambda = super::iso_arc_skew(e[0], e[1]);
            lambda.max(T::one() / lambda)
        })
        .fold(T::one(), |a, b| a.max(b));
    let four = T::from_f64(4.0);
    let two = T::from_f64(2.0);
    let tan_q = crate::edge_nurbs::sub_arc_tan_quarter(h);
    let least = T::one() / (four * m * tan_q) / skew;
    let most = skew / (two * m * (h / two).sin());
    let inside = super::iso_arc_inside((t0, t1), start, angle);
    let g = (if inside { least } else { T::zero() }, most);
    let along = scale(g, gd);
    let e = line.vector(T::one());
    Ok(window(scale(along, e.x), scale(along, e.y)))
}

/// Why an image has no second-derivative box ([`Pcurve::second_rate_box`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSecondRate {
    /// The span is not one: reversed, or not finite.
    NotASpan,
    /// A form whose second derivative is read by no closed form here: a
    /// spiric, a focal section, a projected, general or fitted image.
    NoClosedForm,
    /// An arc rim whose breaks hold no sub-arc, or whose sub-arc is not
    /// decidedly under a half turn.
    NoSubArc,
    /// An arc rim's span not decidedly inside its arc (past an end the
    /// chart parameter is clamped, so its rate jumps there), or meeting a
    /// joint between sub-arcs whose end weights differ (the rate jumps
    /// there too).
    ThroughJoint,
}

/// **An arc rim's second-derivative box**: the line's direction times
/// `gd·g″`, `g = (k + σ(s))/m` on sub-arc `k` with
/// `s = ½ + τ/(2·tan(h/4))`, `τ = tan(φ/2)`, `φ` the angle from the
/// sub-arc's middle; so `s′ = (1 + τ²)/(4·tan(h/4))`,
/// `s″ = τ·(1 + τ²)/(4·tan(h/4))`, and with the Möbius ratio `λ`,
/// `D = 1 + (λ − 1)·s`, `σ′ = λ/D²`, `σ″ = −2λ(λ − 1)/D³`,
/// `g″ = (σ″·s′² + σ′·s″)/m` (`σ = s` at one end weight). `τ` is read at
/// the piece's ends clipped to each sub-arc it meets (`tan` is monotone
/// on `|φ| ≤ h/2 < π/2`) and the sub-arcs' boxes are hulled: at one end
/// weight `g` is `C¹` through a joint, so the hull bounds `g″` almost
/// everywhere, which is what a Taylor remainder reads.
fn iso_arc_second_rate_box<T: SpanLocate>(
    line: super::ChartLine<T>,
    gd: T,
    start: T,
    angle: T,
    breaks: &geom_core::spline::KnotVector,
    ends: &[T],
    (t0, t1): (T, T),
) -> Result<ChartWindow<T>, NoSecondRate> {
    let spans = super::iso_arc_spans(breaks);
    if spans == 0 || !positive(angle) || !(ends.is_empty() || ends.len() == spans + 1) {
        return Err(NoSecondRate::NoSubArc);
    }
    // The start end is the stored `t0` itself where the piece starts on
    // it, one point the two share; the far end, `t0 + angle`, is computed and an edge's span may
    // run past it inside the band, so it must be decidedly inside.
    let point = |x: T| x.structure_bracket().filter(|(a, b)| a == b);
    let from_start = point(t0).is_some()
        && point(t0) == point(start)
        && matches!(
            (t1.structure_bracket(), (start + angle).structure_bracket()),
            (Some((_, b)), Some((s1, _))) if b <= s1
        );
    if !(from_start || super::iso_arc_inside((t0, t1), start, angle)) {
        return Err(NoSecondRate::ThroughJoint);
    }
    let m = T::count(spans);
    let h = angle / m;
    let half = h * T::from_f64(0.5);
    if !positive(T::from_f64(core::f64::consts::PI) - h) {
        return Err(NoSecondRate::NoSubArc);
    }
    let q = T::from_f64(4.0) * crate::edge_nurbs::sub_arc_tan_quarter(h);
    let tan_half = |phi: T| {
        let (s, c) = (phi * T::from_f64(0.5)).sin_cos();
        s / c
    };
    let point = t0.structure_bracket() == t1.structure_bracket();
    let one = (T::one(), T::one());
    let mut acc: Option<Range<T>> = None;
    let mut met = 0usize;
    for k in 0..spans {
        let mid = start + (T::count(k) + T::from_f64(0.5)) * h;
        let lo = (t0 - mid).max(T::zero() - half);
        let hi = (t1 - mid).min(half);
        let (Some((lo_bottom, _)), Some((_, hi_top))) =
            (lo.structure_bracket(), hi.structure_bracket())
        else {
            return Err(NoSecondRate::NotASpan);
        };
        // A sub-arc the piece meets in more than a point, or the one(s)
        // a point piece lies on.
        if !(hi_top > lo_bottom || (point && hi_top >= lo_bottom)) {
            continue;
        }
        met += 1;
        let tau = (tan_half(lo), tan_half(hi));
        let rise = add(one, sqr(tau));
        let s1 = scale(rise, T::one() / q);
        let s2 = scale(mul(tau, rise), T::one() / q);
        let g2 = match (ends.get(k), ends.get(k + 1)) {
            (Some(&a), Some(&b)) => {
                let lambda = super::iso_arc_skew(a, b);
                let s = add(
                    (T::from_f64(0.5), T::from_f64(0.5)),
                    scale(tau, T::one() / (q * T::from_f64(0.5))),
                );
                let s = (s.0.max(T::zero()), s.1.min(T::one()));
                let d = add(one, scale(s, lambda - T::one()));
                let d = (d.0.min(d.1), d.0.max(d.1));
                if !positive(d.0) {
                    return Err(NoSecondRate::NoSubArc);
                }
                let d2 = mul(d, d);
                let d3 = mul(d2, d);
                let first = div_pos((lambda, lambda), d2);
                let second = div_pos(
                    scale(one, T::zero() - (lambda + lambda) * (lambda - T::one())),
                    d3,
                );
                add(mul(second, sqr(s1)), mul(first, s2))
            }
            _ => s2,
        };
        acc = Some(acc.map_or(g2, |a: Range<T>| (a.0.min(g2.0), a.1.max(g2.1))));
    }
    let g2 = acc.ok_or(NoSecondRate::ThroughJoint)?;
    if met > 1 && !ends.is_empty() {
        return Err(NoSecondRate::ThroughJoint);
    }
    let along = scale(scale(g2, T::one() / m), gd);
    let e = line.vector(T::one());
    Ok(window(scale(along, e.x), scale(along, e.y)))
}

/// A spiric image's rate box (module docs).
fn spiric_rate_box<T: SpanLocate>(
    (major, minor, offset): (T, T, T),
    image: &SpiricImage<T>,
    t0: T,
    t1: T,
) -> Result<ChartWindow<T>, NoSpeedBound> {
    let regime =
        positive(minor) && positive(major - minor) && positive(major - minor - offset.abs());
    if !regime {
        return Err(NoSpeedBound::OffRegime);
    }
    let geom::SpiricWindow { f: (fa, fb), sin } =
        geom::spiric_window(major, minor, offset, (t0, t1));
    let f = (fa.min(fb), fa.max(fb));
    let cos = trig_range(T::one(), T::zero(), t0, t1);
    let rho = (major + minor * cos.0, major + minor * cos.1);
    if !(positive(f.0) && positive(rho.0)) {
        return Err(NoSpeedBound::OffRegime);
    }
    Ok(match *image {
        SpiricImage::Cap { pm, pa, .. } => {
            let fprime = scale(div_pos(mul(rho, sin), f), T::zero() - minor);
            window(
                add(scale(fprime, pm.x), scale(cos, pa.x)),
                add(scale(fprime, pm.y), scale(cos, pa.y)),
            )
        }
        SpiricImage::Wall { sense, torus, .. } => {
            let kappa = sense * torus.mu::<T>();
            let u = scale(
                div_pos(sin, mul(rho, f)),
                T::zero() - kappa * offset * minor,
            );
            window(u, (sense, sense))
        }
    })
}

/// A focal section's rate box (module docs).
fn focal_rate_box<T: SpanLocate>(
    image: &FocalImage<T>,
    t0: T,
    t1: T,
) -> Result<ChartWindow<T>, NoSpeedBound> {
    let beta = image.beta;
    let one = T::one();
    let num = one - beta.powi(2);
    if !positive(num) {
        return Err(NoSpeedBound::OffRegime);
    }
    let cos_e = trig_range(one, T::zero(), t0 - image.t0, t1 - image.t0);
    let constant = one + beta.powi(2);
    let den = add(
        (constant, constant),
        scale(cos_e, T::zero() - (beta + beta)),
    );
    if !positive(den.0) {
        return Err(NoSpeedBound::OffRegime);
    }
    let u = scale(div_pos((num, num), den), image.sense);
    let zero = T::zero();
    let second = harmonic_rate(
        Vec2::new(zero, image.va),
        Vec2::new(zero, image.vb),
        Vec2::new(zero, image.vl),
        t0,
        t1,
    );
    Ok(window(u, (second.v_min, second.v_max)))
}

/// A general (2-D NURBS) image's rate box over `[t0, t1]`
/// ([`net_rate`] on each Bézier stretch of the span, hulled).
fn net2_rate_box<T: SpanLocate>(
    image: &geom::NurbsCurve2<T>,
    t0: T,
    t1: T,
) -> Result<ChartWindow<T>, NoSpeedBound> {
    let (Some((a, _)), Some((_, b))) = (t0.structure_bracket(), t1.structure_bracket()) else {
        return Err(NoSpeedBound::NotASpan);
    };
    let (lo, hi) = image.domain();
    if !(a >= lo && b <= hi) {
        return Err(NoSpeedBound::OutsideDomain);
    }
    let range = ParamRange::new(a, b).ok_or(NoSpeedBound::NotASpan)?;
    let homogeneous = |i: usize| {
        let (c, w) = (image.control()[i], image.weights()[i]);
        [c.x * w, c.y * w, w]
    };
    let stretches = super::projected::net_stretches_over(image.knot_values(), range, homogeneous)
        .ok_or(NoSpeedBound::NotASpan)?;
    let mut acc: Option<ChartWindow<T>> = None;
    for (controls, ends) in stretches {
        let rate = net_rate(&controls, ends)?;
        let w = window(rate[0], rate[1]);
        acc = Some(acc.map_or(w, |o| o.hull(w)));
    }
    acc.ok_or(NoSpeedBound::NotASpan)
}

/// **The rate of one Bézier stretch** of a rational net over its
/// parameter interval `ends`, from its homogeneous controls
/// `(w·P, w)`: `C = A/w`, so `C′ = (A′ − C·w′)/w`, with `A′` and `w′` in
/// the hull of the differenced controls `p·(H_{i+1} − H_i)/(b − a)`,
/// `w` in the hull of the weights and `C` in the hull of the points
/// (the convex-hull property, each), per coordinate. A polynomial
/// stretch has `w′ = 0` and reads its differenced net.
pub(super) fn net_rate<T: SpanLocate, const N: usize>(
    controls: &[[T; N]],
    (a, b): (T, T),
) -> Result<Vec<Range<T>>, NoSpeedBound> {
    let width = b - a;
    if controls.len() < 2 || !positive(width) {
        return Err(NoSpeedBound::NetUnbounded);
    }
    let p = T::count(controls.len() - 1);
    let weight = N - 1;
    let fold = |f: &dyn Fn(usize) -> T, n: usize| {
        (1..n).fold((f(0), f(0)), |(lo, hi), i| (lo.min(f(i)), hi.max(f(i))))
    };
    let w = fold(&|i| controls[i][weight], controls.len());
    if !positive(w.0) {
        return Err(NoSpeedBound::NetUnbounded);
    }
    let diff = |k: usize| {
        fold(
            &|i| (controls[i + 1][k] - controls[i][k]) * p / width,
            controls.len() - 1,
        )
    };
    let dw = diff(weight);
    Ok((0..weight)
        .map(|k| {
            let point = fold(&|i| controls[i][k] / controls[i][weight], controls.len());
            div_pos(sub(diff(k), mul(point, dw)), w)
        })
        .collect())
}

impl<T: Real> Pcurve<T> {
    /// **The same image at another scalar**, every number crossed by
    /// `lift` and every structure (an angle channel's winding, a held
    /// line's axis, a NURBS image's or a projected image's knots and
    /// branch centres, a wall's torus, a cone's nappe) kept: a row read at
    /// the scalar its reader encloses at, as a carrier is
    /// ([`geom::Curve3::map_scalar`]). The lift is sealed, so a reader
    /// crossing a row through it is told of every value that does not
    /// certify. Poison travels.
    #[must_use]
    pub fn map_scalar<U: Real>(&self, lift: impl geom_core::lift::Lift<T, U>) -> Pcurve<U> {
        let f = |x: T| lift.of(x);
        let p2 = |p: Point2<T>| Point2::new(f(p.x), f(p.y));
        let v2 = |v: Vec2<T>| Vec2::new(f(v.x), f(v.y));
        let channel = |c: super::Channel<T>| match c {
            super::Channel::Angle { phase, winding } => super::Channel::Angle {
                phase: f(phase),
                winding,
            },
            super::Channel::Free { c, a, b, l } => super::Channel::Free {
                c: f(c),
                a: f(a),
                b: f(b),
                l: f(l),
            },
        };
        let line = |l: super::ChartLine<T>| super::ChartLine {
            axis: l.axis,
            value: f(l.value),
        };
        match self {
            Pcurve::Harmonic { u, v } => Pcurve::Harmonic {
                u: channel(*u),
                v: channel(*v),
            },
            Pcurve::Fitted(n) => Pcurve::Fitted(std::sync::Arc::new(n.map_scalar(f))),
            Pcurve::General(n) => Pcurve::General(std::sync::Arc::new(n.map_scalar(f))),
            Pcurve::IsoLine { line: l, at0, rate } => Pcurve::IsoLine {
                line: line(*l),
                at0: f(*at0),
                rate: f(*rate),
            },
            Pcurve::IsoArc {
                line: l,
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => Pcurve::IsoArc {
                line: line(*l),
                g0: f(*g0),
                gd: f(*gd),
                t0: f(*t0),
                angle: f(*angle),
                breaks: breaks.clone(),
                ends: ends.iter().map(|&e| f(e)).collect(),
            },
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => Pcurve::Spiric {
                major: f(*major),
                minor: f(*minor),
                offset: f(*offset),
                image: match *image {
                    SpiricImage::Cap { p0, pm, pa } => SpiricImage::Cap {
                        p0: p2(p0),
                        pm: v2(pm),
                        pa: v2(pa),
                    },
                    SpiricImage::Wall {
                        u0,
                        v0,
                        sense,
                        torus,
                    } => SpiricImage::Wall {
                        u0: f(u0),
                        v0: f(v0),
                        sense: f(sense),
                        torus,
                    },
                },
            },
            Pcurve::FocalSection(i) => Pcurve::FocalSection(FocalImage {
                u0: f(i.u0),
                t0: f(i.t0),
                v0: f(i.v0),
                va: f(i.va),
                vb: f(i.vb),
                vl: f(i.vl),
                beta: f(i.beta),
                sense: f(i.sense),
            }),
            Pcurve::Projected(image) => Pcurve::Projected(Box::new(image.map_scalar(&f))),
        }
    }
}
