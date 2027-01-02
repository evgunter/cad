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
//!   `g′ ∈ [1/(4m·tan(h/4))/λ, λ/(2m·sin(h/2))]` (`iso_arc_g_rate`, the
//!   one spelling of both ends; `λ` the largest end-weight skew), and `g′`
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
//! - **General** and **fitted** (one net, two provenances): per Bézier
//!   stretch of the span, the quotient rule `C′ = (A′ − C·w′)/w` on the
//!   stretch's homogeneous controls (the
//!   convex-hull property boxes `A′`, `w′`, `w` and `C`), so a rational
//!   image is read as a polynomial one is; at a point, the derivative
//!   there, from one side ([`Pcurve::rate_from`]) or the hull of both
//!   (`point_rate`).
//!
//! **Typed refusals** ([`NoSpeedBound`]): a span with no forward bracket
//! (`NotASpan`); a net read past its
//! domain (`OutsideDomain`), or one with a stretch of no positive weight
//! (`NetUnbounded`; `net_rate`'s refusal of a stretch of fewer than two
//! controls or of no positive width is fail-loud only, since every
//! stretch its callers hand it has both); an arc rim with no sub-arc (`NoSubArc`); a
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
//! `−pa·cos t − pb·sin t`, boxed as its rate is; an iso line's zero.
//! Every other form answers [`NoSecondRate::NoClosedForm`]: an arc rim's
//! too, whose image is a straight segment, so its second derivative off
//! its own line is zero and along it changes only its speed, which no
//! reader asks.
//!
//! The rows that pin each form's box against its image are `rate_rows`.

use geom_core::spline::{KnotPiece, ParamRange, SpanLocate};
use geom_core::{Point2, Real, Vec2};

use super::speed::NoSpeedBound;
use super::{ChartWindow, FocalImage, Pcurve, SpiricImage, harmonic_rates_of, harmonic_span_box};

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
pub(super) fn trig_range<T: SpanLocate>(a: T, b: T, t0: T, t1: T) -> Range<T> {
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
fn harmonic_rate<T: SpanLocate>(
    pa: Vec2<T>,
    pb: Vec2<T>,
    pl: Vec2<T>,
    t0: T,
    t1: T,
) -> ChartWindow<T> {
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
    /// `OutsideDomain` for a net read past
    /// its domain; `NoSubArc` for an arc rim with none; `OffRegime` for a
    /// spiric off the two-oval regime or a focal section whose `|β|` is
    /// not decidedly below one; `ThroughSingularSet` for a projected
    /// piece whose lever off the singular set is not decidedly positive,
    /// or whose azimuth is read off a pole end's or an apex end's reduced
    /// radial (over every span of such an image, its end span's included:
    /// this box reads the carrier's own radial);
    /// `NetUnbounded` for a net whose stretch has no positive weight.
    ///
    /// A net read at a point (`t₀ = t₁`) holds both one-sided derivatives
    /// there ([`Pcurve::rate_from`] reads one). A projected image's span
    /// with an end exactly on an interior break between its pieces can
    /// read the neighbouring piece at that one point (at `f64` a break
    /// is the start of the piece after it, so a span ending on one does),
    /// and then, read with no side as every span is, its box holds the
    /// derivative there from both sides, past the span's end too.
    pub fn rate_box(&self, t0: T, t1: T) -> Result<ChartWindow<T>, NoSpeedBound> {
        self.rate_box_sided(t0, t1, None)
    }

    /// **The image's signed rate at the point `t` read from `side`**: a
    /// net's derivative there from that side alone, which at a crease is
    /// the one direction the image leaves `t` in toward `side`; every
    /// other form's [`Pcurve::rate_box`] at `t`, which holds it.
    ///
    /// # Errors
    ///
    /// As [`Pcurve::rate_box`]'s over `[t, t]`.
    pub fn rate_from(&self, t: T, side: geom::ParamSide) -> Result<ChartWindow<T>, NoSpeedBound> {
        self.rate_box_sided(t, t, Some(side))
    }

    /// [`Pcurve::rate_box`], a net read at a point from `side` where one
    /// is given and from both where none is.
    fn rate_box_sided(
        &self,
        t0: T,
        t1: T,
        side: Option<geom::ParamSide>,
    ) -> Result<ChartWindow<T>, NoSpeedBound> {
        match (
            t0.structure_ends().map(geom_core::Ends::pair),
            t1.structure_ends().map(geom_core::Ends::pair),
        ) {
            (Some((a, _)), Some((_, b))) if a.is_finite() && b.is_finite() && a <= b => {}
            _ => return Err(NoSpeedBound::NotASpan),
        }
        match self {
            Pcurve::Harmonic { u, v } => {
                let (pa, pb, pl) = harmonic_rates_of(*u, *v);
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
            Pcurve::General(image) => net2_rate_box(image, t0, t1, side),
            Pcurve::Fitted(held) => net2_rate_box(super::held_net::<T>(held), t0, t1, side),
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => spiric_rate_box((*major, *minor, *offset), image, t0, t1),
            Pcurve::FocalSection(image) => focal_rate_box(image, t0, t1),
            Pcurve::Projected(image) => image.rate_box(t0, t1, side),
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
    /// `NoClosedForm` for an arc rim, a spiric, a focal section, a
    /// projected, general or fitted image.
    pub fn second_rate_box(&self, t0: T, t1: T) -> Result<ChartWindow<T>, NoSecondRate> {
        match (
            t0.structure_ends().map(geom_core::Ends::pair),
            t1.structure_ends().map(geom_core::Ends::pair),
        ) {
            (Some((a, _)), Some((_, b))) if a.is_finite() && b.is_finite() && a <= b => {}
            _ => return Err(NoSecondRate::NotASpan),
        }
        match self {
            Pcurve::Harmonic { u, v } => {
                let (pa, pb, _) = harmonic_rates_of(*u, *v);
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
            Pcurve::IsoArc { .. }
            | Pcurve::Spiric { .. }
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
    let (least, most) = iso_arc_g_rate(angle, spans, ends);
    let inside = super::iso_arc_inside((t0, t1), start, angle);
    let g = (if inside { least } else { T::zero() }, most);
    let along = scale(g, gd);
    let e = line.vector(T::one());
    Ok(window(scale(along, e.x), scale(along, e.y)))
}

/// **An arc rim's chart-parameter rate `g′`, both ends**, over the whole
/// arc, with no sampling: `least ≤ g′(t) ≤ most` wherever the arc runs.
///
/// With `m` sub-arcs of sweep `h`, `s = ½ + tan(φ/2)/(2·tan(h/4))` and
/// `g = (k + s)/m`, `dg/dt = sec²(φ/2)/(4·m·tan(h/4))`: least at a
/// sub-arc's middle (`φ = 0`), `1/(4·m·tan(h/4))`, and greatest at its
/// ends (`|φ| = h/2`), `1/(2·m·sin(h/2))`. A row at unequal end weights
/// (`ends`) moves the chart parameter through `σ = λs/(λs + 1 − s)` on
/// each sub-arc, whose `dσ/ds` lies between `1/λ` and `λ` (`λ ≥ 1` the
/// larger of each pair's skew and its reciprocal), so the largest such
/// `λ` divides the least and scales the greatest.
///
/// The one spelling of both: [`Pcurve::speed_bound`]'s arc-rim arm reads
/// `most` (`speed::iso_arc_speeds`), and the rate box reads both
/// ([`iso_arc_rate_box`]). A pair of ends whose skew is not a number
/// (a non-positive ratio) poisons both.
pub(super) fn iso_arc_g_rate<T: Real>(angle: T, spans: usize, ends: &[T]) -> Range<T> {
    let m = T::integer(spans);
    let skew = ends
        .windows(2)
        .map(|e| {
            let lambda = super::iso_arc_skew(e[0], e[1]);
            lambda.max(T::one() / lambda)
        })
        .fold(T::one(), |a, b| a.max(b));
    let two = T::from_f64(2.0);
    let four = T::from_f64(4.0);
    let tan_q = crate::edge_nurbs::sub_arc_tan_quarter(angle / m);
    let least = T::one() / (four * m * tan_q) / skew;
    let most = skew / (two * m * (angle / (two * m)).sin());
    (least, most)
}

/// Why an image has no second-derivative box ([`Pcurve::second_rate_box`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSecondRate {
    /// The span is not one: reversed, or not finite.
    NotASpan,
    /// A form whose second derivative is read by no closed form here: an
    /// arc rim, a spiric, a focal section, a projected, general or fitted
    /// image.
    NoClosedForm,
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
    let geom::SpiricWindow { f: (fa, fb), sin } = geom::spiric_window(
        major,
        minor,
        offset,
        &geom::curves::boxes::ArcWindow::new(t0, t1),
    );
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
    let [va, vb, vl] = image.second.rates();
    let second = harmonic_rate(
        Vec2::new(zero, va),
        Vec2::new(zero, vb),
        Vec2::new(zero, vl),
        t0,
        t1,
    );
    Ok(window(u, (second.v_min, second.v_max)))
}

/// A general (2-D NURBS) image's rate box over `[t0, t1]`
/// ([`net_rate`] on each Bézier stretch of the span, hulled); at a
/// point, the derivative there from `side`, or from both
/// ([`point_rate`]).
fn net2_rate_box<T: SpanLocate>(
    image: &geom::NurbsCurve2<T>,
    t0: T,
    t1: T,
    side: Option<geom::ParamSide>,
) -> Result<ChartWindow<T>, NoSpeedBound> {
    let (Some((a, _)), Some((_, b))) = (
        t0.structure_ends().map(geom_core::Ends::pair),
        t1.structure_ends().map(geom_core::Ends::pair),
    ) else {
        return Err(NoSpeedBound::NotASpan);
    };
    let (lo, hi) = image.domain();
    if !(a >= lo && b <= hi) {
        return Err(NoSpeedBound::OutsideDomain);
    }
    // A point is a span whose bracket's two ends are one number; a span
    // one ulp wide is a stretch, read by `net_rate`.
    if a == b {
        let [u, v] = point_rate(image.knot_values(), a, side, |t, side| {
            let d = image.ders1_from(t, side).1;
            [d.x, d.y]
        });
        return Ok(window(u, v));
    }
    let range = ParamRange::new(a, b).ok_or(NoSpeedBound::NotASpan)?;
    let homogeneous = |i: usize| {
        let (c, w) = (image.control()[i], image.held_weights()[i]);
        [c.x * w, c.y * w, w]
    };
    let pieces = super::projected::net_pieces(image.knot_values(), range)
        .ok_or(NoSpeedBound::OutsideDomain)?;
    let mut acc: Option<ChartWindow<T>> = None;
    for piece in pieces {
        let rate = net_rate(&piece, homogeneous)?;
        let w = window(rate[0], rate[1]);
        acc = Some(acc.map_or(w, |o| o.hull(w)));
    }
    acc.ok_or(NoSpeedBound::NotASpan)
}

/// **A net's rate at the point parameter `v`**, per axis of its
/// derivative (`derivative`, a net's `ders1_from` at its held parameter
/// for `v`): the derivative read from `side`, or with no side the hull
/// of the two one-sided derivatives, one value where the net is `C¹` at
/// `v` and both directions at a crease. The one door both nets' point
/// reads go through, whatever the net's dimension: a point has no width
/// to difference a stretch over.
pub(super) fn point_rate<T: SpanLocate, const N: usize>(
    knots: &geom_core::spline::Knots<T>,
    v: f64,
    side: Option<geom::ParamSide>,
    derivative: impl Fn(T, geom::ParamSide) -> [T; N],
) -> [Range<T>; N] {
    use geom::ParamSide::{Above, Below};
    let t = super::projected::held_param(knots, v);
    let [below, above] = match side {
        Some(side) => [side; 2],
        None => [Below, Above],
    }
    .map(|side| derivative(t, side));
    core::array::from_fn(|i| (below[i].min(above[i]), below[i].max(above[i])))
}

/// **The rate of one Bézier stretch** of a rational net, from its
/// homogeneous controls `(w·P, w)` and its derivative's: `C = A/w`, so
/// `C′ = (A′ − C·w′)/w`, with `A′` and `w′` in the hull of the
/// derivative's controls over the stretch ([`piece_rates`]), `w` in the
/// hull of the weights and `C` in the hull of the points (the convex-hull
/// property, each), per coordinate. A polynomial stretch has `w′ = 0` and
/// reads its derivative's net.
///
/// The controls over the stretch are not differenced for it: divided by the
/// stretch's length, their rounding has no bound on one an ulp long, which a
/// span cut within a rounding of a break leaves. That happens where both the
/// cuts and the breaks halve one length.
pub(super) fn net_rate<T: SpanLocate, const N: usize>(
    piece: &KnotPiece<'_, T>,
    homogeneous: impl Fn(usize) -> [T; N],
) -> Result<Vec<Range<T>>, NoSpeedBound> {
    let controls = (piece.restrict(&homogeneous)).ok_or(NoSpeedBound::NetUnbounded)?;
    let rates = piece_rates(piece, &controls, homogeneous).ok_or(NoSpeedBound::NetUnbounded)?;
    let weight = N - 1;
    let fold = |f: &dyn Fn(usize) -> T, n: usize| {
        (1..n).fold((f(0), f(0)), |(lo, hi), i| (lo.min(f(i)), hi.max(f(i))))
    };
    let w = fold(&|i| controls[i][weight], controls.len());
    if !positive(w.0) {
        return Err(NoSpeedBound::NetUnbounded);
    }
    let diff = |k: usize| fold(&|i| rates[i][k], rates.len());
    let dw = diff(weight);
    Ok((0..weight)
        .map(|k| {
            let point = fold(&|i| controls[i][k] / controls[i][weight], controls.len());
            div_pos(sub(diff(k), mul(point, dw)), w)
        })
        .collect())
}

/// **The controls of a stretch's derivative over the stretch**: its knot
/// span's own controls differenced over the span, and that net then cut to
/// the stretch by its blossom, each step a convex combination. `None` for a
/// constant net, and for a span with no length.
fn piece_rates<T: SpanLocate, const N: usize>(
    piece: &KnotPiece<'_, T>,
    controls: &[[T; N]],
    homogeneous: impl Fn(usize) -> [T; N],
) -> Option<Vec<[T; N]>> {
    let span = piece.whole();
    let part = piece.ends() != span.ends();
    let of_span = if part {
        Some(span.restrict(homogeneous)?)
    } else {
        None
    };
    let whole = of_span.as_deref().unwrap_or(controls);
    let (k0, k1) = span.held_ends();
    let width = k1 - k0;
    if whole.len() < 2 || !positive(width) {
        return None;
    }
    let p = T::integer(whole.len() - 1);
    let rates: Vec<[T; N]> = whole
        .windows(2)
        .map(|c| core::array::from_fn(|k| (c[1][k] - c[0][k]) * p / width))
        .collect();
    if !part {
        return Some(rates);
    }
    let place = |t: T| (t - k0) / width;
    let (from, to) = (place(piece.held_ends().0), place(piece.held_ends().1));
    let degree = rates.len() - 1;
    // The blossom at `from`, `degree − i` times, and at `to`, `i` times.
    let cut = |i: usize| {
        let mut row = rates.clone();
        for level in 0..degree {
            let s = if level < degree - i { from } else { to };
            row = row
                .windows(2)
                .map(|c| core::array::from_fn(|k| c[0][k] * (T::one() - s) + c[1][k] * s))
                .collect();
        }
        row[0]
    };
    Some((0..=degree).map(cut).collect())
}

impl<T: Real> Pcurve<T> {
    /// **A test's fixture row built at `U`**, every number through
    /// `lift` ([`Self::walk`]): test builds only. A fixture states a closed
    /// form or a stated net; a fit is the lane's, earned at the target.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)] // a fixture that states a fit is the test's own fault
    pub fn fixture_at<U: Real>(&self, lift: impl geom_core::lift::Lift<T, U>) -> Pcurve<U> {
        match self.walk_or_held(&geom_core::lift::Stated(|x| lift.of(x))) {
            Ok(image) => image,
            Err(_) => panic!("a fixture row is a closed form or a stated net, never a fit"),
        }
    }

    /// **The same image at another scalar**, by a record map's walk:
    /// every number through it and every structure (an angle channel's
    /// winding, a held line's axis, a NURBS image's or a projected
    /// image's knots and branch centres, a wall's torus, a cone's nappe)
    /// kept. Poison travels.
    ///
    /// `None` for a fit: nothing maps an admitted value (DL5.3,
    /// `geom-core` README), so a row holding one has no total record map
    /// (`Pcurve` is no `MapScalar`). A fit crosses as no image and is
    /// earned at the target ([`super::RowImage::earned`]), and a reader
    /// that needs it there walks its held net as a reading held in no
    /// `Admits` ([`Pcurve::chart_box_read`]).
    #[must_use]
    pub fn walk<W: geom_core::lift::Walk<T>>(&self, w: &W) -> Option<Pcurve<W::To>> {
        self.walk_or_held(w).ok()
    }

    /// [`Pcurve::walk`], a fit handed back as what its door admitted: the
    /// one arm no walk crosses, refused by type.
    #[allow(clippy::type_complexity)]
    fn walk_or_held<W: geom_core::lift::Walk<T>>(
        &self,
        w: &W,
    ) -> Result<Pcurve<W::To>, &T::Admits<std::sync::Arc<geom::NurbsCurve2<T>>>> {
        use geom_core::scalar_map::MapScalar;
        let f = |x: T| w.of(x);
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
            super::Channel::Along(p) => super::Channel::Along(p.walked(w)),
        };
        let line = |l: super::ChartLine<T>| super::ChartLine {
            axis: l.axis,
            value: f(l.value),
        };
        Ok(match self {
            Pcurve::Harmonic { u, v } => Pcurve::Harmonic {
                u: channel(*u),
                v: channel(*v),
            },
            Pcurve::Fitted(held) => return Err(held),
            Pcurve::General(n) => Pcurve::General(n.walked(w)),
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
                second: channel(i.second),
                beta: f(i.beta),
                sense: f(i.sense),
            }),
            Pcurve::Projected(image) => Pcurve::Projected(Box::new(image.walk(w))),
        })
    }

    /// **This image's chart box over `[t0, t1]`, read by the walk `w`**:
    /// [`Pcurve::chart_box`] of the image walked. A fit is read, not
    /// crossed: its held net is walked as a bare net, boxed, and dropped,
    /// so the reading is held in no `Admits` and stored nowhere (DL5.3).
    /// Its reader takes the row's band as its allowance; the walk's
    /// rounding is the box's own.
    #[must_use]
    pub fn chart_box_read<W: geom_core::lift::Walk<T>>(
        &self,
        w: &W,
        t0: W::To,
        t1: W::To,
    ) -> super::ChartWindow<W::To>
    where
        W::To: SpanLocate,
    {
        use geom_core::scalar_map::MapScalar;
        match self.walk_or_held(w) {
            Ok(image) => image.chart_box(t0, t1),
            Err(held) => super::net_box(&super::held_net::<T>(held).walked(w), t0, t1),
        }
    }
}

/// **A row in a record map** ([`geom_core::scalar_map`]): its own walk
/// ([`Pcurve::walk`]), `None` for a fit. Nothing maps an admitted value
/// (DL5.3), so a row that can hold one does not cross as itself: a fit
/// crosses as no image and is earned at the target, and a reader that
/// needs its reading there walks its held net, a reading held in no
/// `Admits` and never stored.
impl<T: Real> geom_core::scalar_map::MapScalar<T> for Pcurve<T> {
    type At<U: Real> = Option<Pcurve<U>>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, lift: &W) -> Option<Pcurve<W::To>> {
        self.walk(lift)
    }
}

/// **A row's image read by name** ([`geom_core::scalar_map::Reads`]):
/// geometry, which holds no certificate (the row's sits on its cache),
/// and `None` for a fit, whose reading is its held net's.
impl<T: Real> geom_core::scalar_map::Reads<T> for Pcurve<T> {}
