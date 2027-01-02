//! **A chart image's speed along each chart axis**
//! ([`Pcurve::speed_bound`](super::Pcurve::speed_bound)): `(s_u, s_v)` with `|u′(t)| ≤ s_u` and
//! `|v′(t)| ≤ s_v` over a carrier span, in chart units per unit of the
//! carrier's own parameter. It is the image's third fact beside its
//! value ([`Pcurve::eval`](super::Pcurve::eval)) and its box ([`Pcurve::chart_box`](super::Pcurve::chart_box)); a
//! mesher's chord pass reads it to keep every boundary chord's chart step
//! within a lattice step (`n ≥ s·Δt/h` per axis).
//!
//! Every bound is a supremum over the span or over the image's whole
//! period, never a sample. The spiric, focal-section and projected bounds
//! and the general image's hull are read in outward-rounded interval
//! arithmetic, so each dominates in floats as well as in reals, with three
//! decisions inside them taken at `f64`: whether a span holds a harmonic
//! extremum's phase ([`harmonic_extremes`]), whether it holds a
//! projected line's nearest point ([`line_levers`]), and which knot spans
//! and image pieces of a projected net an asked span meets
//! ([`net_stretches`]). A span whose end sits within rounding of either of
//! the first two reads the end, which is below the extremum only to second
//! order in that rounding; the third compares the asked ends with the
//! net's own knots, which are the same `f64`s. Where the spiric's pieces fall
//! ([`spiric_breaks`]) is a choice, not a decision: any cover of the span
//! is sound. The harmonic, iso-line and arc-rim bounds are their closed
//! forms in plain `f64`: each is attained, so its rounding can leave it an
//! ulp either side of the true sup, a relative `ε` of the count it sizes.
//!
//! A span is read forward: `t₀ ≤ t₁`, both finite, or the bound refuses
//! ([`NoSpeedBound::NotASpan`]); an image with a non-finite coefficient
//! refuses ([`NoSpeedBound::NonFinite`], [`finite_input`]).
//!
//! # Per form
//!
//! - **Harmonic** `P = p0 + pa·cos t + pb·sin t + pl·t`: per axis
//!   `|−pa·sin t + pb·cos t + pl| ≤ √(pa² + pb²) + |pl|`, attained where
//!   the sinusoid peaks with the linear term's sign (exact when `pl` or
//!   the sinusoid vanishes: every rim and meridian).
//! - **Iso line** `P = p0 + pl·t`: `|pl|` per axis, exact.
//! - **Arc rim**: `|pd|` per axis times the chart parameter's rate
//!   (`rate::iso_arc_g_rate`, the rate box's own), attained at a sub-arc
//!   end.
//! - **General** and **fitted** spline images: the hull of the
//!   differenced control net ([`general_speeds`]), a convexity fact. A
//!   fit's is read off the net its door admitted: a fact about the stored
//!   value, which decides nothing about the model; a reader that decides
//!   (the mesher's chord pass) charges the row's envelope there.
//! - **Spiric** ([`spiric_speeds`]), **focal section**
//!   ([`focal_section_speeds`]) and **projected** ([`projected_speeds`])
//!   images: closed forms derived where they are defined.
//!
//! The rows that pin each bound against the sampled image are
//! `speed_rows`.

use std::hash::Hash as _;
use std::sync::{Arc, LazyLock, Mutex};

use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::lift::HoldsBrackets as _;
use geom_core::spline::{KnotVector, ParamRange, SplineCoeffs};
use geom_core::work::Content;
use geom_core::{Vec2, Vec3};

use crate::memo::{Memo, Words, read_shared};

use super::projected::{
    FramedCarrier, NetEnds, ProjectedChart, ProjectedImage, SingularEnds, in_frame, piece_controls,
    radial_of,
};
use super::{Channel, FocalImage, SpiricImage, harmonic_rates_of, iso_arc_spans};

/// Why an image has no certified per-axis speed bound
/// ([`Pcurve::speed_bound`](super::Pcurve::speed_bound)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSpeedBound {
    /// A general image whose weights are not one constant: its
    /// derivative is a quotient, not the differenced net.
    RationalGeneral,
    /// A spline image or carrier read past its own knot domain, where
    /// its evaluator extends the end span's polynomial and no hull bounds
    /// it.
    OutsideDomain,
    /// The span is not one: reversed, or not finite.
    NotASpan,
    /// A closed-form image whose coefficients give no finite bound.
    NonFinite,
    /// A spline net with no certified bound to read: its speed statement
    /// refuses, a span's speed is not certified or not finite, a span's
    /// ends do not compare, or a restricted control or weight does not
    /// certify (a weight not certified positive among them).
    NetUnbounded,
    /// An arc rim whose breaks hold no sub-arc.
    NoSubArc,
    /// The image's own parameters lie outside the regime its closed
    /// form holds in: a spiric off a ring torus's two-oval regime
    /// (`0 < r < R`, `|d| < R − r`), a focal section with `|β| ≥ 1`.
    OffRegime,
    /// A projected image whose lever arm (its distance from the chart's
    /// singular set: a cylinder's, cone's, sphere's or torus's axis, a
    /// torus's core circle) reads no positive lower bound over the span.
    /// The bound read is the closed form's for a conic or a line, and for
    /// a net the lever of the net restricted to each part of the span
    /// (cut at its knots and the image's piece breaks, and halved while
    /// wide against its distance).
    ThroughSingularSet,
}

/// The per-axis speed bounds of a harmonic image's two channels: each
/// axis' `√(pa² + pb²) + |pl|`.
pub(super) fn harmonic_speeds(u: Channel<f64>, v: Channel<f64>) -> (f64, f64) {
    let (pa, pb, pl) = harmonic_rates_of(u, v);
    (
        libm::hypot(pa.x, pb.x) + pl.x.abs(),
        libm::hypot(pa.y, pb.y) + pl.y.abs(),
    )
}

/// An arc rim's per-axis bounds: `|pd|` per axis times the chart
/// parameter's greatest rate (`rate::iso_arc_g_rate`'s `most`, attained
/// at a sub-arc end), or [`NoSpeedBound::NonFinite`] where the end
/// weights give no finite rate (a pair whose ratio is not positive).
pub(super) fn iso_arc_speeds(
    pd: Vec2<f64>,
    angle: f64,
    breaks: &KnotVector,
    ends: &[f64],
) -> Result<(f64, f64), NoSpeedBound> {
    let spans = iso_arc_spans(breaks);
    if spans == 0 {
        return Err(NoSpeedBound::NoSubArc);
    }
    let (_, rate) = super::rate::iso_arc_g_rate(angle, spans, ends);
    if rate.is_nan() {
        return Err(NoSpeedBound::NonFinite);
    }
    Ok((pd.x.abs() * rate, pd.y.abs() * rate))
}

/// The per-axis speed sups `(s_u, s_v)` of a **general curve-in-UV**
/// image over `params`.
///
/// **The fact.** For `P(t) = Σ_j N_{j,p}(t)·P_j` on a clamped vector,
/// `P′(t) = Σ_j N_{j,p−1}(t)·Q_j` with
/// `Q_j = p·(P_{j+1} − P_j)/(u_{j+p+1} − u_{j+1})`, and the `N_{j,p−1}`
/// are a nonnegative partition of unity, so every value of `u′` lies in
/// the hull of the `Q^u_j`: `max_j |Q^u_j|` is a certified `sup|u′|`,
/// and likewise in `v`. The differencing and the hull are
/// [`SplineCoeffs::derivative_domain_hull`]'s.
///
/// **A sup, not an attained maximum.** It is attained where the winning
/// coefficient's basis function reaches 1 (a clamped end, or an interior
/// knot of a degree-`p` image); on an interior coefficient of a higher
/// degree it is a genuine over-estimate.
///
/// **The domain.** The hull is over the image's whole knot domain, and
/// `params` must lie inside it: past the domain `eval`/`deriv` extend
/// the end span's polynomial, which no hull of the net bounds. A proper
/// sub-range is admitted and over-bounded.
///
/// **Constant weights only.** A constant weight vector cancels out of
/// the rational basis, so such an image is its polynomial wrap; a
/// varying one's derivative is a quotient and refuses.
///
/// A degree-0 image and an interior multiplicity above the degree are
/// refused by [`KnotVector::clamped`] at construction. Multiplicity `p`
/// (a C⁰ kink) is admitted: the bound is a Lipschitz statement.
pub(super) fn general_speeds(
    image: &geom::NurbsCurve2<f64>,
    (t0, t1): (f64, f64),
) -> Result<(f64, f64), NoSpeedBound> {
    if image.constant_weight().is_none() {
        return Err(NoSpeedBound::RationalGeneral);
    }
    let kv = image.knots_f64_interim();
    let (d0, d1) = kv.domain();
    if !(t0 >= d0 && t1 <= d1) {
        return Err(NoSpeedBound::OutsideDomain);
    }
    let mut speeds = [f64::NAN; 2];
    for (axis, s) in speeds.iter_mut().enumerate() {
        let coeffs: Vec<Interval> = image
            .control()
            .iter()
            .map(|pt| Interval::point(if axis == 0 { pt.x } else { pt.y }))
            .collect();
        // `mag` is NaN on a refusal, which leaves as the refusal below.
        *s = kv
            .with_coeffs(&coeffs)
            .map_or_else(Interval::refused, SplineCoeffs::derivative_domain_hull)
            .mag()
            .next_up();
    }
    let [su, sv] = speeds;
    if su.is_finite() && sv.is_finite() {
        Ok((su, sv))
    } else {
        Err(NoSpeedBound::NetUnbounded)
    }
}

/// The pieces of a period [`spiric_breaks`] cuts a span into.
// work-bound: unspendable — every piece is read, and how tight the speed is turns on how many
const SPIRIC_PIECES: u32 = 64;

/// The steps of `√2` [`spiric_breaks`] grades toward each `t = π + 2kπ`.
// work-bound: unspendable — every step is cut, and how tight the speed is near the pinch turns on how many
const SPIRIC_GRADE: i32 = 60;

/// The breaks of the pieces [`spiric_speeds`] reads over `[t0, t1]`: a
/// period's [`SPIRIC_PIECES`] equal pieces, and toward each
/// `t = π + 2kπ` in the span pieces shrinking by `√2`, [`SPIRIC_GRADE`]
/// times. There `ρ` is least, and the image's rates peak within
/// `√(2(R − r)/r)` of it, which on a fat tube is far narrower than an
/// equal piece: a piece read whole pairs its least `ρ` with its widest
/// `sin t`.
///
/// The two constants are a typed-in schedule trading work for
/// tightness, not a certified ratio: the bound dominates the image on
/// any cover of the span, and they set only how close it comes (measured
/// on `speed_rows`' poses). The image is periodic, so a span longer than
/// a period reads `[0, τ]`'s pieces, and any other span at most a
/// period's: the work is bounded whatever the span and wherever it
/// lies. A span of no width is its one point's piece.
fn spiric_breaks((t0, t1): (f64, f64)) -> Vec<f64> {
    use core::f64::consts::{PI, TAU};
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    if t1 - t0 > TAU {
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        return spiric_breaks((0.0, TAU));
    }
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    let step = TAU / f64::from(SPIRIC_PIECES);
    let mut breaks = vec![t0, t1];
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let pieces = ((t1 - t0) / step).ceil() as u32;
    breaks.extend((1..pieces).map(|j| f64::from(j).mul_add(step, t0)));
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    let m = ((t0 - PI) / TAU).floor();
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    for centre in [m.mul_add(TAU, PI), (m + 1.0).mul_add(TAU, PI)] {
        breaks.push(centre);
        for g in 1..=SPIRIC_GRADE {
            let reach = step * core::f64::consts::FRAC_1_SQRT_2.powi(g);
            breaks.extend([centre - reach, centre + reach]);
        }
    }
    breaks.retain(|&b| b >= t0 && b <= t1);
    breaks.sort_by(f64::total_cmp);
    breaks.dedup();
    if breaks.len() < 2 {
        return vec![t0, t1];
    }
    breaks
}

/// The per-axis bounds of a **spiric** image (`R`, `r`, `d` the
/// carrier's; `f(t) = √(ρ² − d²)`, `ρ = R + r·cos t`) over the span, on a
/// ring torus in the two-oval regime `0 < r < R`, `|d| < R − r`.
///
/// With `f′ = −r·sin t·ρ/f`:
///
/// - **Wall** `u = u0 + σμ·atan2(f, d)`, `v = v0 + σ·t`:
///   `u′ = σμ·d·f′/(f² + d²) = −σμ·d·r·sin t/(ρ·f)` (since
///   `f² + d² = ρ²`); `|v′| = |σ|`, exact.
/// - **Cap** `P = p0 + pm·f + pa·sin t`: `P′ = pm·f′ + pa·cos t`, so per
///   axis `|pm|·sup|f′| + |pa|`; the two terms peak apart, so it is not
///   attained.
///
/// `sup|f′|` and `sup|atan2(f, d)′|` are `props::spiric`'s window rates
/// over the pieces [`spiric_breaks`] cuts (`image_rates`), which read
/// `sin t` and `f` together near a tangent cut and apart elsewhere, in
/// certified arithmetic.
pub(super) fn spiric_speeds(
    (major, minor, offset): (f64, f64, f64),
    image: &SpiricImage<f64>,
    span: (f64, f64),
) -> Result<(f64, f64), NoSpeedBound> {
    let ring = minor > 0.0 && major > minor && offset.abs() < major - minor;
    if !ring {
        return Err(NoSpeedBound::OffRegime);
    }
    let (df, du) = crate::props::spiric::image_rates((major, minor, offset), &spiric_breaks(span))
        .ok_or(NoSpeedBound::OffRegime)?;
    let i = Interval::point;
    Ok(match *image {
        SpiricImage::Wall { sense, torus, .. } => (
            certified_hi(i((sense * torus.mu::<f64>()).abs()) * i(du)),
            sense.abs(),
        ),
        SpiricImage::Cap { pm, pa, .. } => (
            certified_hi(i(pm.x.abs()) * i(df) + i(pa.x.abs())),
            certified_hi(i(pm.y.abs()) * i(df) + i(pa.y.abs())),
        ),
    })
}

/// The per-axis bounds of a **focal section** image (variant docs on
/// [`Pcurve::FocalSection`](super::Pcurve::FocalSection)), over the whole period.
///
/// The azimuth `u = u0 + σ·(E + 2·atan2(β·sin E, 1 − β·cos E))` is the
/// projected ellipse's true anomaly `ν` at eccentric anomaly `E = t − t0`:
/// differentiating, `ν′ = 1 + 2(β·cos E − β²)/(1 − 2β·cos E + β²)
/// = (1 − β²)/(1 − 2β·cos E + β²)`, largest where `β·cos E = |β|`:
/// `(1 + |β|)/(1 − |β|)`. That is attained (at the vertex nearer the
/// axis), so `|u′| ≤ |σ|·(1 + |β|)/(1 − |β|)` is exact over a period.
/// The second channel is first-degree in `t` with the rates `(a, b, l)`
/// ([`Channel::rates`](super::Channel::rates)): `|v′| ≤ √(a² + b²) + |l|`,
/// exact on both minted instances (a cone section's slant, its height
/// held as the section is, has the pair of its polynomial and `l = 0`; a
/// Villarceau circle's tube angle `v0 + vl·t` has `a = b = 0`).
pub(super) fn focal_section_speeds(image: &FocalImage<f64>) -> Result<(f64, f64), NoSpeedBound> {
    let beta = image.beta.abs();
    if beta.is_nan() || beta >= 1.0 {
        return Err(NoSpeedBound::OffRegime);
    }
    let i = Interval::point;
    let (u, v) = (
        i(image.sense.abs()) * (i(1.0) + i(beta)) / (i(1.0) - i(beta)),
        {
            let [va, vb, vl] = image.second.rates();
            hyp(i(va), i(vb)) + i(vl.abs())
        },
    );
    Ok((finite(certified_hi(u))?, finite(certified_hi(v))?))
}

/// The per-axis bounds of a **projected** image `P = ψ(C(t))` over
/// `params`: the carrier's speed `sup|C′|` over each channel's least
/// lever arm, in the chart frame (`projected`'s module docs: `z` on the
/// axis, `ρ = √(x² + y²)`).
///
/// Each channel is a function of the chart-frame point whose gradient
/// has a closed-form norm, so `|channel′| ≤ |∇channel|·|C′|`:
///
/// | chart | `u` | `|∇u|` | `v` | `|∇v|` |
/// |---|---|---|---|---|
/// | plane | `x` | 1 | `y` | 1 |
/// | cylinder | azimuth | `1/ρ` | `z` | 1 |
/// | cone | azimuth | `1/ρ` | `z·cos α + σρ·sin α` | 1 |
/// | sphere | azimuth | `1/ρ` | `atan2(z, ρ)` | `1/|p|` |
/// | torus | azimuth | `1/ρ` | tube angle | `1/m`, `m = √((ρ − R)² + z²)` |
///
/// so the lever arms read are lower bounds on `ρ`, `|p|` and `m` over
/// the span ([`Levers`]). A conic and a line are one stretch, their
/// closed forms over the span; a net is one stretch per part of the span
/// ([`net_stretches`]), and the bound is the largest over the stretches
/// ([`over`]). The deck map's `v_sign` moves no magnitude.
///
/// **How tight.** Each bound is attained only where the carrier moves
/// along its channel's gradient at the least lever; a channel the carrier
/// moves across reads the whole `|C′|` (a flat circle's height on a
/// cylinder moves at 0 against `|C′|`). The azimuth reads `|C′|` where
/// `|C′_xy|` would do. On a circle of a sphere both bounds are attained:
/// `ρ_c/(r·cos v)` where the arc turns in latitude, and `ρ_c/r`.
pub(super) fn projected_speeds(
    image: &ProjectedImage<f64>,
    params: (f64, f64),
) -> Result<(f64, f64), NoSpeedBound> {
    let read = levers_read(image);
    let heights = heights_scaled(read);
    let stretch = match image.carrier() {
        FramedCarrier::Conic {
            centre: c, a, b, ..
        } => Stretch {
            azimuth: None,
            speed: conic_speed(*a, *b)?,
            levers: conic_levers(*c, *a, *b, params, heights),
        },
        FramedCarrier::Line { point, dir, .. } => Stretch {
            azimuth: None,
            speed: line_speed(*dir)?,
            // No line is imaged on a chart that scales its heights
            // (`projected::lane_of`).
            levers: line_levers(*point, *dir, params),
        },
        // `ProjectedImage::pole` is a conic's. A net's end on the singular
        // set is read by its own parts ([`end_azimuth`]), so each of its
        // channels is over its own lever.
        FramedCarrier::Net(net) => return net_speeds(image, net, params, read),
    };
    let u = if image.pole().is_some() && image.chart().has_poles() {
        pole_azimuth_speed(image)?
    } else {
        channel(&[stretch], read[0])?
    };
    both(u, channel(&[stretch], read[1]))
}

/// The two channels' speeds. The azimuth's is infinite where a part's
/// planar vector reaches zero ([`turning_speed`]), which refuses.
fn both(u: f64, v: Result<f64, NoSpeedBound>) -> Speeds {
    if u.is_infinite() {
        return Err(NoSpeedBound::ThroughSingularSet);
    }
    Ok((u, v?))
}

/// The largest speed a channel dividing by `lever` has over `stretches`:
/// the carrier's own where it divides by none.
fn channel(stretches: &[Stretch], lever: Option<Lever>) -> Result<f64, NoSpeedBound> {
    lever.map_or_else(
        || Ok(stretches.iter().fold(0.0_f64, |s, x| s.max(x.speed))),
        |arm| over(stretches, arm),
    )
}

/// Which lever each channel of the image's chart divides by, `None`
/// where a channel reads none: a plane's two, a ruled chart's `v` (the
/// carrier's own speed), and the azimuth of a sphere image through a pole
/// (its own closed form, [`pole_azimuth_speed`]). The one keying of the
/// chart: [`projected_speeds`] reads the bound by it, and a net's parts
/// are halved against these levers and no other ([`Levers::wide_against`]).
fn levers_read(image: &ProjectedImage<f64>) -> [Option<Lever>; 2] {
    match *image.chart() {
        ProjectedChart::Plane => [None, None],
        ProjectedChart::Cylinder | ProjectedChart::Cone { .. } => [Some(Lever::Axis), None],
        ProjectedChart::Sphere => [
            image.pole().is_none().then_some(Lever::Axis),
            Some(Lever::Origin),
        ],
        ProjectedChart::Spheroid { unstretch } => [
            image.pole().is_none().then_some(Lever::Axis),
            Some(Lever::Latitude { unstretch }),
        ],
        ProjectedChart::Torus { major } => [Some(Lever::Axis), Some(Lever::Core { major })],
    }
}

/// The `k` that a chart's latitude scales its heights by, where it does
/// ([`Lever::Latitude`]), which [`Levers::norm`] is then read with.
fn heights_scaled(read: [Option<Lever>; 2]) -> Option<f64> {
    read.into_iter().flatten().find_map(|lever| match lever {
        Lever::Latitude { unstretch } => Some(unstretch),
        Lever::Axis | Lever::Origin | Lever::Core { .. } => None,
    })
}

/// One stretch of a carrier: a bound on `|C′|` over it, and its levers.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    speed: f64,
    levers: Levers,
    /// The azimuth's own speed bound, on a net image with an end on the
    /// singular set ([`end_azimuth`]): it is read in place of `speed` over
    /// the distance from the axis, which is zero there.
    azimuth: Option<f64>,
}

/// Which lever arm a channel's bound divides by: the distance from the
/// chart's axis, from its origin, or from a torus's core circle.
#[derive(Clone, Copy, Debug)]
enum Lever {
    Axis,
    Origin,
    /// A spheroid's latitude `v = atan2(k·z, ρ)`, `k = a/c`:
    /// `|∇v| = k·|p|/s²` at `p`, `s = |(ρ, k·z)|`, and `k·|p| ≤ max(1, k)·s`,
    /// so its arm is `s·min(1, 1/k)`.
    Latitude {
        unstretch: f64,
    },
    Core {
        major: f64,
    },
}

/// The largest over `stretches` of a stretch's speed over its own lever:
/// each quotient holds on its stretch, so the largest holds on them all.
/// A stretch whose lever reads no positive lower bound refuses
/// ([`NoSpeedBound::ThroughSingularSet`]).
fn over(stretches: &[Stretch], lever: Lever) -> Result<f64, NoSpeedBound> {
    stretches.iter().try_fold(0.0_f64, |worst, s| {
        if let (Lever::Axis, Some(own)) = (lever, s.azimuth) {
            return Ok(max_bound(worst, own));
        }
        let arm = match lever {
            Lever::Axis => s.levers.rho,
            Lever::Origin => s.levers.norm,
            Lever::Latitude { unstretch } => {
                certified_lo(Interval::point(s.levers.norm) / Interval::point(unstretch.max(1.0)))
            }
            Lever::Core { major } => s.levers.tube(major),
        };
        if arm > 0.0 {
            Ok(max_bound(
                worst,
                certified_hi(Interval::point(s.speed) / Interval::point(arm)),
            ))
        } else {
            Err(NoSpeedBound::ThroughSingularSet)
        }
    })
}

/// **What a net's image holds of its speed**, whatever span is asked of
/// it: each knot span's `sup|C′|`, and the stretches of each of its whole
/// parts, the span cut at the image's own piece breaks. A chord schedule
/// asks tens of spans of one image, and each holds most of its parts whole.
struct NetTable {
    spans: Vec<NetSpan>,
    /// The bounds read off it, each under the bits of its asked span's
    /// ends: a tessellation of an edge that did not change asks its image
    /// the same spans again.
    answers: Mutex<Memo<(u64, u64), Speeds>>,
}

/// One nonempty knot span of a [`NetTable`].
struct NetSpan {
    ends: (Interval, Interval),
    /// A bound on `|C′|` over the span; its refusal is met by an ask that
    /// meets the span, and by no other.
    sup: Result<f64, NoSpeedBound>,
    /// Each whole part, by its ends.
    parts: Vec<((f64, f64), PartStretches)>,
}

type PartStretches = Result<Vec<Stretch>, NoSpeedBound>;

/// The bytes [`NET_TABLES`] holds: some six hundred section edges, at
/// about a hundred kilobytes to a dense one and its answers.
// work-bound: unspendable — no loop: the size of a memo, past which a table is formed again
const TABLES_ROOM: usize = 64 << 20;

/// The answers a table holds: seven eighths of 512, what a map of 512
/// places takes. A section edge's schedule asks about a hundred spans.
// work-bound: unspendable — no loop: the size of a memo, past which an answer is worked out again
const ANSWERS_ROOM: usize = 448;

type Speeds = Result<(f64, f64), NoSpeedBound>;

/// The tables of the images lately read, under their numbers
/// ([`net_key`]), on [`crate::patch_bound::chart_sups`]' terms: an edit
/// builds again every edge that stands on the edited step, and one it does
/// not change comes back as another value of the same bits.
static NET_TABLES: LazyLock<Mutex<Memo<Words, Arc<NetTable>>>> = LazyLock::new(|| {
    Mutex::new(Memo::weighing(
        "net_table",
        TABLES_ROOM,
        |key: &Words, table| key.bytes() + table.bytes(),
    ))
});

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static TABLES_FORMED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
    static SPANS_WORKED_OUT: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// How many tables this thread has formed and how many spans it has
/// worked out, in that order, where it asked for what was not held
/// ([`net_speeds`]).
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn net_speeds_formed() -> (usize, usize) {
    (TABLES_FORMED.get(), SPANS_WORKED_OUT.get())
}

/// Everything a net's table reads: the net's degree, knots, weights and
/// controls, the image's piece breaks, which of its ends it reads on the
/// singular set (their end spans are the net's, [`NetEnds::of`]), and the
/// levers its channels divide by.
fn net_key(
    image: &ProjectedImage<f64>,
    net: &geom::NurbsCurve3<f64>,
    read: [Option<Lever>; 2],
) -> Words {
    let mut key = Words::new();
    key.count(net.knot_values().degree());
    key.floats(net.knot_values().values());
    key.floats(net.weights());
    key.count(net.control().len());
    for x in net.control().iter().flat_map(|p| [p.x, p.y, p.z]) {
        key.word(x.to_bits());
    }
    key.floats(image.breaks().knots());
    let SingularEnds { start, end } = image.net_singular_ends();
    key.word(u64::from(start) | u64::from(end) << 1);
    for lever in read {
        let (tag, held) = match lever {
            None => (0, 0.0),
            Some(Lever::Axis) => (1, 0.0),
            Some(Lever::Origin) => (2, 0.0),
            Some(Lever::Core { major }) => (3, major),
            Some(Lever::Latitude { unstretch }) => (4, unstretch),
        };
        key.word(tag);
        key.word(held.to_bits());
    }
    key
}

/// [`projected_speeds`] of a net's image: the bound over each channel's
/// lever, off the net's stretches over the asked span ([`net_stretches`]).
/// The table they are read from is held ([`NET_TABLES`]) and the answer
/// with it, so an image asked again answers two lookups.
fn net_speeds(
    image: &ProjectedImage<f64>,
    net: &geom::NurbsCurve3<f64>,
    (t0, t1): (f64, f64),
    read: [Option<Lever>; 2],
) -> Speeds {
    let (d0, d1) = net.domain();
    if !(t0 >= d0 && t1 <= d1) {
        return Err(NoSpeedBound::OutsideDomain);
    }
    let table = read_shared(&NET_TABLES, net_key(image, net, read), || {
        #[cfg(any(test, feature = "test-support"))]
        TABLES_FORMED.set(TABLES_FORMED.get() + 1);
        Arc::new(NetTable::of(image, net, read))
    });
    read_shared(&table.answers, (t0.to_bits(), t1.to_bits()), || {
        #[cfg(any(test, feature = "test-support"))]
        SPANS_WORKED_OUT.set(SPANS_WORKED_OUT.get() + 1);
        let stretches = net_stretches(&table, image, net, (t0, t1), read)?;
        both(channel(&stretches, read[0])?, channel(&stretches, read[1]))
    })
}

impl NetTable {
    fn of(
        image: &ProjectedImage<f64>,
        net: &geom::NurbsCurve3<f64>,
        read: [Option<Lever>; 2],
    ) -> Self {
        let of = Content::digest("a net's table", |to| net_key(image, net, read).hash(to));
        let held = net.held_brackets();
        let inet = held.read();
        let breaks = image.breaks().knots();
        let on_set = image.net_ends().map(Interval::point);
        let (d0, d1) = net.domain();
        let ends: Vec<Interval> = inet.knot_values().breakpoints().collect();
        let ends: Vec<(Interval, Interval)> = ends
            .windows(2)
            .map(|w| (w[0], w[1]))
            .filter(|(a, b)| certified_lo(*a) >= d0 && certified_hi(*b) <= d1)
            .collect();
        // A span reads its own window alone, and the map's results stand in
        // the spans' order (D9).
        let spans = geom_core::k_stats::par_map(ends, |(a, b)| {
            let (lo, hi) = (certified_lo(a), certified_hi(b));
            #[allow(clippy::float_cmp)]
            let own = inet.span_speed_upper_bounds_where(|x, _| certified_lo(x) == lo);
            let sup = own
                .as_deref()
                .and_then(<[_]>::first)
                .map(|&(_, sup)| certified_hi(sup))
                .filter(|sup| sup.is_finite())
                .ok_or(NoSpeedBound::NetUnbounded);
            let parts = sup.map_or_else(
                |_| Vec::new(),
                |sup| {
                    parts_between(breaks, lo, hi)
                        .map(|(p, q)| ((p, q), part_stretches((inet, &on_set), (p, q), sup, read)))
                        .collect()
                },
            );
            NetSpan {
                ends: (a, b),
                sup,
                parts,
            }
        });
        Self {
            spans,
            answers: Mutex::new(Memo::weighing("net_speeds", ANSWERS_ROOM, |_, _| 1).within(of)),
        }
    }

    /// What the table holds in memory, its answers at their full room: it
    /// is weighed once, before it holds any.
    fn bytes(&self) -> usize {
        let answers = (ANSWERS_ROOM + ANSWERS_ROOM / 7) * size_of::<((u64, u64), Speeds)>();
        let part = |(_, stretches): &((f64, f64), PartStretches)| {
            size_of::<((f64, f64), PartStretches)>()
                + stretches.as_ref().map_or(0, |s| size_of_val(&s[..]))
        };
        let spans = self.spans.iter();
        let spans = spans.map(|s| size_of::<NetSpan>() + s.parts.iter().map(part).sum::<usize>());
        size_of::<Self>() + answers + spans.sum::<usize>()
    }
}

/// `[lo, hi]` cut at the `breaks` inside it.
fn parts_between(breaks: &[f64], lo: f64, hi: f64) -> impl Iterator<Item = (f64, f64)> {
    let mut cuts = vec![lo];
    cuts.extend(breaks.iter().copied().filter(|&k| k > lo && k < hi));
    cuts.dedup();
    cuts.push(hi);
    (1..cuts.len()).map(move |i| (cuts[i - 1], cuts[i]))
}

/// A net's stretches over `[t0, t1]`: the span cut at the net's knots and
/// at the image's own piece breaks, each part with its knot span's own
/// `sup|C′|` ([`geom::NurbsCurve3::span_speed_upper_bounds`], rational nets
/// included) and the levers of the net RESTRICTED to that part
/// ([`part_stretches`]).
///
/// The piece breaks are not needed for soundness. They are cut at
/// because a part is halved within a budget ([`PART_RESTRICTIONS`]) and
/// the mint's pieces are not: an arc of a thin ring's equator, minted in
/// hundreds of pieces short against the tube's width, reads on them and
/// refuses as one piece
/// (`speed_net_rows::a_thin_rings_equator_arc_reads_on_the_images_own_pieces`).
///
/// **Which spans a span meets**: every knot span whose closure meets
/// it, so a span that ends on a knot, or sits on one with no width, reads
/// both sides of it: at a kink the image's derivative at the knot is one
/// side's, so the larger is read. A knot span touched at one point gives
/// a part of no width, and one whose speed is not bounded refuses the
/// bound there too, where [`geom::NurbsCurve3::length_upper_bound`], which
/// charges it no length, passes it over. The overlap is read at `f64` on the held knots'
/// ends because its ends are then cut into parts
/// ([`geom::NurbsCurve3::accel_upper_bound_over`] compares brackets at the
/// net's scalar: it keeps a largest bound and cuts nothing).
///
/// A part that still reaches the singular set refuses
/// ([`NoSpeedBound::ThroughSingularSet`], in [`over`]). That a minted
/// image's parts never do where the curve stands off the set is not
/// proved; `speed_net_rows::a_net_through_the_axis_refuses` holds the
/// true case.
///
/// The spans' speeds and their whole parts are the table's
/// ([`NetTable`]); a part the asked span ends inside is read here, on its
/// own ends, so an ask costs the parts at its two ends.
fn net_stretches(
    table: &NetTable,
    image: &ProjectedImage<f64>,
    net: &geom::NurbsCurve3<f64>,
    (t0, t1): (f64, f64),
    read: [Option<Lever>; 2],
) -> Result<Vec<Stretch>, NoSpeedBound> {
    let held = net.held_brackets();
    let breaks = image.breaks().knots();
    let ends = image.net_ends().map(Interval::point);
    let mut stretches = Vec::new();
    for span in &table.spans {
        let (a, b) = span.ends;
        let lo = max_bound(certified_lo(a), t0);
        let hi = min_bound(certified_hi(b), t1);
        match lo.partial_cmp(&hi) {
            // A span clear of the asked one is not read.
            Some(core::cmp::Ordering::Greater) => continue,
            // Ends that do not compare bound nothing.
            None => return Err(NoSpeedBound::NetUnbounded),
            Some(_) => {}
        }
        let sup = span.sup?;
        for part in parts_between(breaks, lo, hi) {
            match span.parts.iter().find(|(whole, _)| *whole == part) {
                Some((_, whole)) => stretches.extend_from_slice(whole.as_deref().map_err(|e| *e)?),
                None => stretches.extend(part_stretches((held.read(), &ends), part, sup, read)?),
            }
        }
    }
    assert!(
        !stretches.is_empty(),
        "a span inside a net's domain meets one of its nonempty knot spans: they tile the domain"
    );
    Ok(stretches)
}

/// How far a part's upper bound on `ρ` may stand above its lever before
/// the part is halved. A choice: on a part that is not halved the lever
/// is then within twice the curve's least distance from the axis.
const HALVE_PAST: f64 = 2.0;

/// How many times a part is halved at most, against whichever lever. A
/// part at this depth is `2⁻²⁰` of its knot span and is read as it
/// stands. A part that reaches the axis at a point costs a few
/// restrictions a level; one that stays wide however it is halved doubles
/// a level, which [`PART_RESTRICTIONS`] ends.
///
/// A part read as it stands has a looser speed, and the mesh counts an
/// edge's chords by it.
// work-bound: construction — the part is read as it stands, and the mesh counts an edge's chords by that looser speed
const HALVING_DEPTH: u32 = 20;

/// How many restrictions one part may cost before the rest of it is read
/// as it stands, as at [`HALVING_DEPTH`]. What is left reads whatever
/// lever it has: a sound, looser bound where every remaining part's box
/// stands off the singular set, and a refusal in [`over`] where one does
/// not, which a curve standing off the set can meet too (a stretch in a
/// torus's core circle's plane, nearer the core than its parts are short
/// when the budget ends: its meridian box holds the core point). The
/// budget guards a part that stays wide however it is halved, whose
/// count doubles per level.
///
/// What is left is read looser, as at [`HALVING_DEPTH`].
// work-bound: construction — what is left is read as it stands, as at `HALVING_DEPTH`; where its box meets the singular set it refuses
const PART_RESTRICTIONS: usize = 512;

/// The stretches of one part of a net (inside one knot span, inside one
/// piece of the image), each with `speed`: the part's levers
/// ([`hull_levers`]) where it is not wide against a lever its chart
/// reads, and else its two halves', to
/// [`HALVING_DEPTH`] and within [`PART_RESTRICTIONS`]; a part at either
/// is read as it stands. Which levers a part is judged wide against are
/// the ones the chart's channels read (`arms`, [`levers_read`];
/// [`Levers::wide_against`]): the axis, a torus's core circle too, and on
/// a plane chart none, so nothing is halved there.
///
/// How loose a part's lever reads then does not follow how the chart
/// frame is turned about its axis; neither the hull lever nor the halving
/// does that alone. This is measured, not proved: the static rows of
/// `speed_net_rows` hold the measured numbers, and the residue is
/// `work/tesslane/the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved.md`.
fn part_stretches(
    (inet, ends): (&geom::NurbsCurve3<Interval>, &NetEnds<Interval>),
    (a, b): (f64, f64),
    speed: f64,
    arms: [Option<Lever>; 2],
) -> Result<Vec<Stretch>, NoSpeedBound> {
    let part = ParamRange::new(a, b).ok_or(NoSpeedBound::NotASpan)?;
    let mut stretches = Vec::new();
    let mut open = vec![(part, 0_u32)];
    let mut read = 0_usize;
    let search = geom_core::work::Search::open();
    while let Some((part, depth)) = open.pop() {
        search.round();
        read += 1;
        let controls = piece_controls(inet, part);
        let mut levers = hull_levers(&controls)?;
        if let Some(k) = heights_scaled(arms) {
            let mut scaled = controls.clone();
            for (p, _) in &mut scaled {
                p.z = p.z * Interval::point(k);
            }
            levers.norm = hull_levers(&scaled)?.norm;
        }
        let (a, b) = (part.start(), part.end());
        let mid = geom::bracket_mid((a, b));
        // The planar vector the azimuth reads there, whose distance from
        // zero is its axis lever.
        let stated = ends.stated.start || ends.stated.end;
        let end = stated
            .then(|| end_azimuth(ends, &controls, (a, b), (speed, levers)))
            .transpose()?;
        let wide = arms.iter().flatten().any(|&arm| match (arm, &end) {
            (Lever::Axis, Some((g, _))) => g.wide_against(arm),
            _ => levers.wide_against(arm),
        });
        let may_halve = depth < HALVING_DEPTH && read < PART_RESTRICTIONS;
        if wide && may_halve && a < mid && mid < b {
            for (lo, hi) in [(mid, b), (a, mid)] {
                let half = ParamRange::new(lo, hi).ok_or(NoSpeedBound::NotASpan)?;
                open.push((half, depth + 1));
            }
        } else {
            stretches.push(Stretch {
                speed,
                levers,
                azimuth: end.map(|(_, speed)| speed),
            });
        }
    }
    Ok(stretches)
}

/// **The azimuth's speed on a part `[a, b]` of a net image with an end on
/// its chart's singular set**, with the levers of the planar vector whose
/// direction the azimuth is there: `|V × V′|/|V|²` ([`turning_speed`]).
///
/// On an end span `V` is the reduced radial `G` ([`super::projected`]'s
/// "An end on the apex"), nonzero at that end. On the others it is the
/// carrier's homogeneous radial `N`, whose azimuth's rate is the same
/// whatever its weight. There `|C′|/ρ` ([`over`]) bounds it too, but near
/// that end the carrier runs almost straight out from the axis: the
/// quotient grows as `1/ρ` while the azimuth hardly turns, and a chord
/// schedule sized by it has as many steps. The smaller of the two is read.
///
/// # Errors
///
/// [`NoSpeedBound::NetUnbounded`], as [`hull_levers`].
fn end_azimuth(
    ends: &NetEnds<Interval>,
    controls: &[(Vec3<Interval>, Interval)],
    (a, b): (f64, f64),
    (speed, levers): (f64, Levers),
) -> Result<(Levers, f64), NoSpeedBound> {
    let over = (Interval::point(a), Interval::point(b));
    if let Some(end) = ends.holding((a, b)) {
        let slope = end.derivative().map(|d| d.controls_over(over));
        return turning_speed(&end.controls_over(over), &slope.unwrap_or_default());
    }
    let by_speed = if levers.rho > 0.0 {
        certified_hi(Interval::point(speed) / Interval::point(levers.rho))
    } else {
        f64::INFINITY
    };
    if a >= b {
        return Ok((levers, by_speed));
    }
    let n: Vec<_> = controls.iter().map(|&(p, w)| radial_of(p) * w).collect();
    #[allow(clippy::cast_precision_loss)]
    let rate = Interval::point((n.len() - 1) as f64) / (over.1 - over.0);
    let slope: Vec<_> = n.windows(2).map(|w| (w[1] - w[0]) * rate).collect();
    let (_, turning) = turning_speed(&n, &slope)?;
    Ok((levers, min_bound(by_speed, turning)))
}

/// `|V × V′|/|V|²` over a part, from the controls of the planar polynomial
/// `V` and of `V′` over it, with `V`'s levers. Each lies in the hull of its
/// controls and the cross product is linear in each, so it is at most the
/// largest over the pairs; `|V|` is at least its hull's distance from zero
/// ([`hull_levers`]). Infinite where that distance is not certified
/// positive: halving may cure it, and where none does [`projected_speeds`]
/// refuses [`NoSpeedBound::ThroughSingularSet`].
fn turning_speed(
    v: &[Vec2<Interval>],
    slope: &[Vec2<Interval>],
) -> Result<(Levers, f64), NoSpeedBound> {
    let i = Interval::point;
    let flat: Vec<_> = v
        .iter()
        .map(|v| (Vec3::new(v.x, v.y, i(0.0)), i(1.0)))
        .collect();
    let levers = hull_levers(&flat)?;
    if levers.rho <= 0.0 || levers.rho.is_nan() {
        return Ok((levers, f64::INFINITY));
    }
    let cross = slope.iter().fold(0.0_f64, |m, d| {
        v.iter()
            .fold(m, |m, v| max_bound(m, (v.x * d.y - v.y * d.x).mag()))
    });
    Ok((levers, certified_hi(i(cross) / i(levers.rho).sqr())))
}

/// The levers of a part of a net from its restricted controls: the
/// larger, lever by lever, of the box's ([`box_levers`]) and the hull's.
///
/// **The hull lever.** For any direction `d`, every point `p` of the
/// controls' convex hull has `|p| ≥ d·p/|d| ≥ minᵢ d·pᵢ/|d|`, in the
/// plane across the axis for `ρ` and in space for the distance from the
/// origin. That holds of the curve because a rational part with every weight positive lies in the hull of
/// its controls, and [`piece_controls`] keeps a net's positive weights
/// positive (each restricted weight is a combination of the span's with
/// ratios in `[0, 1]`); a weight that does not certify positive here
/// refuses. `d` is read twice, as the mean of the controls and as the
/// midpoint of the two end controls, at `f64`: any `d` is sound, and
/// these turn with the part.
///
/// Where no direction has every control on its positive side the box's
/// lever stands, which is what halving a wide part is for.
fn hull_levers(controls: &[(Vec3<Interval>, Interval)]) -> Result<Levers, NoSpeedBound> {
    let i = Interval::point;
    // A control that does not certify carries ordinary ends and boxes
    // nothing; a weight not certified positive leaves the hull. No net
    // the constructors admit was found to reach this (controls at ±1e308
    // and weights 600 orders apart refuse at their span's speed first;
    // subnormal weights box soundly): it stands for the premise above.
    let sound = |c: &(Vec3<Interval>, Interval)| {
        c.0.x.is_certified()
            && c.0.y.is_certified()
            && c.0.z.is_certified()
            && certified_lo(c.1) > 0.0
    };
    let (Some(first), Some(last)) = (controls.first(), controls.last()) else {
        return Err(NoSpeedBound::NetUnbounded);
    };
    if !controls.iter().all(sound) {
        return Err(NoSpeedBound::NetUnbounded);
    }
    let range = |f: fn(&Vec3<Interval>) -> Interval| {
        controls
            .iter()
            .map(|c| f(&c.0))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| {
                (min_bound(l, certified_lo(x)), max_bound(h, certified_hi(x)))
            })
    };
    let (x, y, z) = (range(|p| p.x), range(|p| p.y), range(|p| p.z));
    let boxed = box_levers(x, y, z);
    let mid = geom_core::interval::middle_of::<Interval>;
    let centre = |p: &Vec3<Interval>| Vec3::new(mid(p.x), mid(p.y), mid(p.z));
    #[allow(clippy::cast_precision_loss)]
    let count = controls.len() as f64;
    let mean = controls
        .iter()
        .fold(Vec3::new(0.0, 0.0, 0.0), |m, c| m + centre(&c.0) / count);
    let ends = (centre(&first.0) + centre(&last.0)) * 0.5;
    // The least `d·p` over the controls on `d`'s length, where positive.
    let support = |d: Vec3<f64>| {
        let len = hyp(hyp(i(d.x), i(d.y)), i(d.z));
        let least = controls
            .iter()
            .map(|c| certified_lo(i(d.x) * c.0.x + i(d.y) * c.0.y + i(d.z) * c.0.z))
            .fold(f64::INFINITY, min_bound);
        if least > 0.0 && certified_lo(len) > 0.0 {
            certified_lo(i(least) / len)
        } else {
            0.0
        }
    };
    let across = |d: Vec3<f64>| Vec3::new(d.x, d.y, 0.0);
    let rho = boxed
        .rho
        .max(support(across(mean)))
        .max(support(across(ends)));
    let gap_z = i(z.0.max(-z.1).max(0.0));
    Ok(Levers {
        rho,
        rho_hi: boxed.rho_hi,
        // Each a lower bound, so one that is refused drops out.
        norm: certified_lo(hyp(i(rho), gap_z))
            .max(support(mean))
            .max(support(ends)),
        z,
    })
}

/// The azimuth's speed bound of an image with a pole end
/// ([`super::projected::PoleEnd`]): its azimuth is that of the reduced
/// radial `g(t) = A·cos(t/2) + B·sin(t/2)`, whose rate is
/// `|g × g′|/|g|²` with `g′ = ½(B·cos(t/2) − A·sin(t/2))`. `g` and `2g′`
/// are the matrix `M = [A B]` applied to the unit vectors `(cos, sin)`
/// and `(−sin, cos)`, so `|g × 2g′| = |det M|` exactly and `|g| ≥ σ_min(M)`:
/// the rate is at most `|det M| / (2·σ_min²) = σ_max² / (2·|det M|)`, from
/// `σ_min·σ_max = |det M|`. `σ_max²` is the larger eigenvalue of `MᵀM`
/// ([`gram_max`]). Read in interval arithmetic as the magnitude of
/// `σ_max² / (2·det M)`, whose sign is `det M`'s; a `det M` whose
/// enclosure holds or touches zero (the conic's radial part a segment, a
/// meridian's) refuses the quotient and bounds nothing.
fn pole_azimuth_speed(image: &ProjectedImage<f64>) -> Result<f64, NoSpeedBound> {
    let (Some(pole), FramedCarrier::Conic { a, b, .. }) = (image.pole(), image.carrier()) else {
        unreachable!("an image with a pole end is a conic's")
    };
    let (ga, gb) = pole.half_angle_pair(radial_of(*a), radial_of(*b));
    let i = Interval::point;
    let (ax, ay, bx, by) = (i(ga.x), i(ga.y), i(gb.x), i(gb.y));
    let (aa, bb, ab) = (ax.sqr() + ay.sqr(), bx.sqr() + by.sqr(), ax * bx + ay * by);
    let sigma_max_sq = gram_max(aa, bb, ab);
    // Sums of squares and the root of one are domain-safe on any finite
    // input, so this refuses only a non-finite coefficient, and the
    // quotient's ask below refuses on `det M` alone.
    if !sigma_max_sq.is_certified() {
        return Err(NoSpeedBound::NonFinite);
    }
    let signed = sigma_max_sq / (i(2.0) * (ax * by - ay * bx));
    if signed.is_certified() {
        finite(signed.mag())
    } else {
        Err(NoSpeedBound::ThroughSingularSet)
    }
}

/// `sup|C′|` of a conic: the root of the largest eigenvalue of the Gram
/// matrix of `(a, b)`.
fn conic_speed(a: Vec3<f64>, b: Vec3<f64>) -> Result<f64, NoSpeedBound> {
    finite(certified_hi(
        gram_max(dot(a, a), dot(b, b), dot(a, b)).sqrt(),
    ))
}

/// `sup|C′|` of a line: `|dir|`.
fn line_speed(dir: Vec3<f64>) -> Result<f64, NoSpeedBound> {
    finite(certified_hi(dot(dir, dir).sqrt()))
}

/// Bounds over a span on where a framed carrier stands in the chart
/// frame, each holding in floats. A bound that fails (a NaN) reads as
/// `0`, never as a lever. A conic's and a line's are closed forms; a
/// net's part's are read off its restricted controls ([`hull_levers`]),
/// and which reading each field is there is said on it.
#[derive(Clone, Copy, Debug)]
struct Levers {
    /// A lower bound on the distance from the chart axis. Of a net's
    /// part: the larger of the box's and the hull's.
    rho: f64,
    /// An upper bound on the distance from the chart axis. Of a net's
    /// part: the box's far corner.
    rho_hi: f64,
    /// A lower bound on the distance from the chart origin, with heights
    /// scaled first where the chart's latitude scales them
    /// ([`heights_scaled`]). Of a net's
    /// part: the larger of the box's (on `rho` above) and the hull's in
    /// space.
    norm: f64,
    /// An enclosure of the height along the axis. Of a net's part: the
    /// box's.
    z: (f64, f64),
}

impl Levers {
    /// A lower bound on the distance from a torus's core circle
    /// (radius `major` in the plane `z = 0`): the distance from `(R, 0)`
    /// to the box `[rho, rho_hi] × z` of the meridian half-plane, so of a
    /// net's part a box whose near `ρ` side is the hull's.
    /// Rounded down, in interval arithmetic.
    fn tube(self, major: f64) -> f64 {
        let i = Interval::point;
        let gap = |lo: f64, hi: f64, x: f64| {
            i(certified_lo(i(lo) - i(x))
                .max(certified_lo(i(x) - i(hi)))
                .max(0.0))
        };
        certified_lo(hyp(
            gap(self.rho, self.rho_hi, major),
            gap(self.z.0, self.z.1, 0.0),
        ))
    }

    /// Whether a part with these levers is wide against `lever`, so that
    /// halving it can tighten the bound that lever divides: its upper
    /// bound on `ρ` more than [`HALVE_PAST`] times its distance from the
    /// axis; its meridian box's far corner more than that above its
    /// distance from the core circle. Never against the origin: that
    /// lever is read off the hull in space, which no row found to follow
    /// the frame, and nothing is halved for it.
    fn wide_against(self, lever: Lever) -> bool {
        match lever {
            Lever::Axis => self.rho_hi > HALVE_PAST * self.rho,
            Lever::Core { major } => self.tube_far(major) > HALVE_PAST * self.tube(major),
            Lever::Origin | Lever::Latitude { .. } => false,
        }
    }

    /// An upper bound on the distance from the core point `(R, 0)` to
    /// that box's farthest corner, rounded up.
    ///
    /// **A torus's tube lever is tightened by halving alone**
    /// ([`part_stretches`] halves a part while this exceeds
    /// [`HALVE_PAST`] times [`Self::tube`]). No hull lever stands in the
    /// meridian half-plane: `ρ` is not linear in the controls, so the
    /// controls have no hull there. Measured on a one-span rational
    /// quarter of a meridian circle started at tube angle `s`, the box
    /// alone reads `r·sin s` (a bound `1/s` times the image's speed), and
    /// halved it reads 1.27 to 1.56 times the speed at every `s`; over
    /// 600 drawn meridian arcs, 1.58 at most. Measured, not proved tight.
    fn tube_far(self, major: f64) -> f64 {
        let i = Interval::point;
        let far = |lo: f64, hi: f64, x: f64| {
            i(max_bound(
                certified_hi(i(x) - i(lo)),
                certified_hi(i(hi) - i(x)),
            ))
        };
        certified_hi(hyp(
            far(self.rho, self.rho_hi, major),
            far(self.z.0, self.z.1, 0.0),
        ))
    }
}

/// A conic `c + a·cos t + b·sin t`'s levers. `|p|²` is
/// `K + 2(c·a)·cos t + 2(c·b)·sin t + ½(|a|² − |b|²)·cos 2t + (a·b)·sin 2t`
/// with `K = |c|² + ½(|a|² + |b|²)`, bounded by `K` less (or plus) its two
/// harmonics' amplitudes; `ρ²` is the same form on the `(x, y)` parts, and
/// also `|p|² − z²` with `z`'s range over the span in closed form
/// ([`harmonic_enclosure`]). The larger of the two
/// lower bounds on `ρ²` is read: the second is exact on a circle of a
/// sphere, the first on a circle of a cylinder. Near a sphere's pole the
/// second is a difference of two near-equal squares, so every term is
/// read in outward-rounded interval arithmetic, whose lower end holds
/// where an `f64` difference does not.
fn conic_levers(
    c: Vec3<f64>,
    a: Vec3<f64>,
    b: Vec3<f64>,
    params: (f64, f64),
    heights: Option<f64>,
) -> Levers {
    let i = Interval::point;
    let quadratic = |c: Vec3<f64>, a: Vec3<f64>, b: Vec3<f64>, heights: Option<f64>| {
        let dot = |u: Vec3<f64>, v: Vec3<f64>| match heights {
            None => dot(u, v),
            Some(k) => dot(in_frame(radial_of(u)), v) + i(k).sqr() * i(u.z) * i(v.z),
        };
        let (aa, bb, ab) = (dot(a, a), dot(b, b), dot(a, b));
        let k = i(0.5) * (aa + bb) + dot(c, c);
        let swing = i(2.0) * hyp(dot(c, a), dot(c, b)) + hyp(i(0.5) * (aa - bb), ab);
        (k - swing, k + swing)
    };
    let flat = |v: Vec3<f64>| in_frame(radial_of(v));
    let (p_sq_min, p_sq_max) = quadratic(c, a, b, None);
    let (xy_sq_min, xy_sq_max) = quadratic(flat(c), flat(a), flat(b), None);
    let z = harmonic_enclosure(c.z, a.z, b.z, params);
    let z_sq = i(z.0.abs().max(z.1.abs())).sqr();
    let rho_sq = certified_lo(p_sq_min - z_sq).max(certified_lo(xy_sq_min));
    Levers {
        rho: root_down(rho_sq),
        rho_hi: root_up(min_bound(certified_hi(xy_sq_max), certified_hi(p_sq_max))),
        norm: root_down(certified_lo(match heights {
            None => p_sq_min,
            Some(_) => quadratic(c, a, b, heights).0,
        })),
        z,
    }
}

/// A line `point + dir·t`'s levers over `[t0, t1]`, in interval
/// arithmetic. A distance is least at the vertex of its convex quadratic
/// in `t`, where it is the line's distance from the axis or the origin,
/// `|p × d|/|d|` (a form that does not cancel); with the vertex outside
/// the span, at the nearer end. `ρ` is largest at an end.
fn line_levers(point: Vec3<f64>, dir: Vec3<f64>, (t0, t1): (f64, f64)) -> Levers {
    let i = Interval::point;
    let flat = |v: Vec3<f64>| in_frame(radial_of(v));
    let at = |p: Vec3<f64>, d: Vec3<f64>, t: f64| {
        let q = |x: f64, dx: f64| i(x) + i(dx) * i(t);
        (q(p.x, d.x).sqr() + q(p.y, d.y).sqr() + q(p.z, d.z).sqr()).sqrt()
    };
    let least = |p: Vec3<f64>, d: Vec3<f64>| {
        let ends = min_bound(certified_lo(at(p, d, t0)), certified_lo(at(p, d, t1)));
        let dd = d.dot(d);
        let vertex = -p.dot(d) / dd;
        if dd > 0.0 && vertex > t0 && vertex < t1 {
            let cross = |x: f64, y: f64, dx: f64, dy: f64| i(x) * i(dy) - i(y) * i(dx);
            let pxd = (cross(p.y, p.z, d.y, d.z).sqr()
                + cross(p.z, p.x, d.z, d.x).sqr()
                + cross(p.x, p.y, d.x, d.y).sqr())
            .sqrt();
            min_bound(certified_lo(pxd / dot(d, d).sqrt()), ends)
        } else {
            ends
        }
    };
    let z = |t: f64| i(point.z) + i(dir.z) * i(t);
    let (z0, z1) = (z(t0), z(t1));
    Levers {
        rho: least(flat(point), flat(dir)).max(0.0),
        rho_hi: max_bound(
            certified_hi(at(flat(point), flat(dir), t0)),
            certified_hi(at(flat(point), flat(dir), t1)),
        ),
        norm: least(point, dir).max(0.0),
        z: (
            min_bound(certified_lo(z0), certified_lo(z1)),
            max_bound(certified_hi(z0), certified_hi(z1)),
        ),
    }
}

/// The levers of a box in the chart frame that holds a stretch of the
/// curve: its nearest point to the axis or the origin bounds the curve's
/// from below. A box reaching the axis reads no lever.
fn box_levers(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Levers {
    let i = Interval::point;
    let gap = |(lo, hi): (f64, f64)| i(lo.max(-hi).max(0.0));
    let far = |(lo, hi): (f64, f64)| i(lo.abs().max(hi.abs()));
    let rho = certified_lo(hyp(gap(x), gap(y)));
    Levers {
        rho,
        rho_hi: certified_hi(hyp(far(x), far(y))),
        norm: certified_lo(hyp(i(rho), gap(z))),
        z,
    }
}

/// `u·v`, in interval arithmetic.
fn dot(u: Vec3<f64>, v: Vec3<f64>) -> Interval {
    let i = Interval::point;
    i(u.x) * i(v.x) + i(u.y) * i(v.y) + i(u.z) * i(v.z)
}

/// The larger eigenvalue of the Gram matrix `[[aa, ab], [ab, bb]]` of a
/// harmonic's two coefficients, `(aa + bb)/2 + √(((aa − bb)/2)² + ab²)`:
/// the square of its largest singular value, in interval arithmetic.
fn gram_max(aa: Interval, bb: Interval, ab: Interval) -> Interval {
    let half = Interval::point(0.5);
    half * (aa + bb) + hyp(half * (aa - bb), ab)
}

/// `√(x² + y²)`, in interval arithmetic.
fn hyp(x: Interval, y: Interval) -> Interval {
    (x.sqr() + y.sqr()).sqrt()
}

/// A finite bound, or [`NoSpeedBound::NonFinite`].
fn finite(x: f64) -> Result<f64, NoSpeedBound> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(NoSpeedBound::NonFinite)
    }
}

/// `√x` rounded down, of a lower bound on a square; `0` where the bound
/// is not positive.
fn root_down(x: f64) -> f64 {
    if x > 0.0 {
        certified_lo(Interval::point(x).sqrt())
    } else {
        0.0
    }
}

/// `√x` rounded up, of an upper bound on a square.
fn root_up(x: f64) -> f64 {
    certified_hi(Interval::point(max_bound(x, 0.0)).sqrt())
}

/// The range of `c + a·cos t + b·sin t` over `[t0, t1]`: the ends, and
/// `c ± √(a² + b²)` where the interval may hold the phase of either
/// extremum ([`harmonic_extremes`]).
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a certification file may not name Real (certification-doors): libm's trig, the same function"
)]
pub fn harmonic_range(c: f64, a: f64, b: f64, (t0, t1): (f64, f64)) -> (f64, f64) {
    let at = |t: f64| c + a * libm::cos(t) + b * libm::sin(t);
    let (e0, e1) = (at(t0), at(t1));
    let (mut lo, mut hi) = (e0.min(e1), e0.max(e1));
    let m = libm::hypot(a, b);
    let (max, min) = harmonic_extremes(a, b, (t0, t1));
    if max {
        hi = c + m;
    }
    if min {
        lo = c - m;
    }
    (lo, hi)
}

/// [`harmonic_range`]'s reading in interval arithmetic: each end's value
/// enclosed through `props`' transcendental-free `(cos t, sin t)`, each
/// extremum's as `c ± √(a² + b²)`, so the answer encloses the range in
/// floats. Which extrema the span holds is [`harmonic_extremes`]' decision,
/// at `f64`.
fn harmonic_enclosure(c: f64, a: f64, b: f64, (t0, t1): (f64, f64)) -> (f64, f64) {
    let i = Interval::point;
    let at = |t: f64| {
        let (cos, sin) = crate::props::taylor::trig_range(t, t);
        i(c) + i(a) * cos + i(b) * sin
    };
    let (e0, e1) = (at(t0), at(t1));
    let mut lo = min_bound(certified_lo(e0), certified_lo(e1));
    let mut hi = max_bound(certified_hi(e0), certified_hi(e1));
    let m = hyp(i(a), i(b));
    let (max, min) = harmonic_extremes(a, b, (t0, t1));
    if max {
        hi = certified_hi(i(c) + m);
    }
    if min {
        lo = certified_lo(i(c) - m);
    }
    (lo, hi)
}

/// Whether `[t0, t1]` may hold the phase of `a·cos t + b·sin t`'s maximum,
/// and of its minimum ([`geom::periodic_window_may_hold`]).
#[expect(
    clippy::disallowed_methods,
    reason = "a certification file may not name Real (certification-doors): libm's trig, the same function"
)]
fn harmonic_extremes(a: f64, b: f64, (t0, t1): (f64, f64)) -> (bool, bool) {
    use core::f64::consts::{PI, TAU};
    // atan2: harmonic — a harmonic's phase, read once
    let tau = libm::atan2(b, a);
    // period: angle — an angle by construction at f64, where Period::angle() would read the same τ
    (
        geom::periodic_window_may_hold((tau, tau), (t0, t1), TAU),
        geom::periodic_window_may_hold((tau + PI, tau + PI), (t0, t1), TAU),
    )
}

/// Whether every coefficient an image's bound reads is finite. A
/// non-finite one would answer a NaN bound, or a lever read as `0`, so
/// [`Pcurve::speed_bound`](super::Pcurve::speed_bound) refuses it first.
/// A spline image's weights are held positive and finite by its
/// constructor.
pub(super) fn finite_input(image: &super::Pcurve<f64>) -> bool {
    use super::Pcurve;
    let all = |xs: &[f64]| xs.iter().all(|x| x.is_finite());
    let net2 = |c: &geom::NurbsCurve2<f64>| c.control().iter().all(|p| all(&[p.x, p.y]));
    match image {
        Pcurve::Harmonic { u, v } => {
            let (pa, pb, pl) = harmonic_rates_of(*u, *v);
            let start = image.eval(0.0);
            all(&[start.x, start.y, pa.x, pa.y, pb.x, pb.y, pl.x, pl.y])
        }
        Pcurve::IsoLine { line, at0, rate } => all(&[line.value, *at0, *rate]),
        Pcurve::IsoArc {
            line,
            g0,
            gd,
            t0,
            angle,
            ends,
            ..
        } => all(&[line.value, *g0, *gd, *t0, *angle]) && all(ends),
        Pcurve::General(c) => net2(c),
        Pcurve::Fitted(held) => net2(super::held_net::<f64>(held)),
        Pcurve::Spiric {
            major,
            minor,
            offset,
            image,
        } => {
            all(&[*major, *minor, *offset])
                && match *image {
                    SpiricImage::Cap { p0, pm, pa } => all(&[p0.x, p0.y, pm.x, pm.y, pa.x, pa.y]),
                    SpiricImage::Wall { u0, v0, sense, .. } => all(&[u0, v0, sense]),
                }
        }
        Pcurve::FocalSection(i) => {
            let [va, vb, vl] = i.second.rates();
            all(&[i.u0, i.t0, i.second.at(i.t0), va, vb, vl, i.beta, i.sense])
        }
        Pcurve::Projected(p) => {
            let (u_off, v_off, v_sign) = p.deck();
            let chart = match *p.chart() {
                ProjectedChart::Cone {
                    sin, cos, radius, ..
                } => all(&[sin, cos, radius]),
                ProjectedChart::Torus { major } => major.is_finite(),
                ProjectedChart::Spheroid { unstretch } => unstretch.is_finite(),
                ProjectedChart::Plane | ProjectedChart::Cylinder | ProjectedChart::Sphere => true,
            };
            let v3 = |v: Vec3<f64>| all(&[v.x, v.y, v.z]);
            let carrier = match p.carrier() {
                FramedCarrier::Conic {
                    centre,
                    a,
                    b,
                    origin,
                    span,
                } => v3(*centre) && v3(*a) && v3(*b) && all(&[*origin, *span]),
                FramedCarrier::Line {
                    point,
                    dir,
                    origin,
                    span,
                } => v3(*point) && v3(*dir) && all(&[*origin, *span]),
                FramedCarrier::Net(n) => n.control().iter().all(|q| all(&[q.x, q.y, q.z])),
            };
            let pole = p.pole().is_none_or(|pole| pole.at().is_finite());
            chart && carrier && pole && all(&[u_off, v_off, v_sign])
        }
    }
}

/// `image`'s bound over `params` with every part read for this ask and
/// none taken whole. It reads through the same [`NetTable::of`] and
/// [`net_stretches`] as [`net_speeds`], so agreeing with it says that held
/// parts and answers equal fresh ones, and nothing about whether either is
/// the bound: `speed_net_search` holds that against the image.
#[cfg(test)]
pub(super) fn net_speeds_unheld(image: &ProjectedImage<f64>, params: (f64, f64)) -> Speeds {
    let FramedCarrier::Net(net) = image.carrier() else {
        unreachable!("a net's image")
    };
    let read = levers_read(image);
    let mut table = NetTable::of(image, net, read);
    table.spans.iter_mut().for_each(|s| s.parts.clear());
    let stretches = net_stretches(&table, image, net, params, read)?;
    both(channel(&stretches, read[0])?, channel(&stretches, read[1]))
}
