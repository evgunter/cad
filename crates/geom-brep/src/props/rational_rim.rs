//! **Certified vector area of a rational spline rim** — the plane cap a
//! `Curve3::Nurbs` with varying weights bounds
//! (`a-planar-face-bounded-by-a-rational-spline-rim-has-no-vector-area`, closed by PR 5689).
//!
//! A plane's flux and area are read off its boundary's vector area `A⃗`
//! and its strip's sum (`super::planar`, [`rational_strip`]), so the cap
//! needs each edge's vector-area term `(1/2)∫(P − ref) × P′ dt`. On a
//! rational carrier `P = A/w` this is, with the homogeneous numerator
//! about the reference `B = A − ref·w`,
//!
//! ```text
//! (P − ref) × P′ = B × B′ / w²
//! ```
//!
//! (`P − ref = B/w`, `P′ = (B′w − Bw′)/w²`, and `B × B = 0`) — a
//! rational function per knot span, which no fixed Gauss rule
//! integrates exactly: the closed-form lane (`super::loop_vector_area`)
//! keeps its typed refusal, and this lane reads it through the curved
//! rims' certified rule ([`super::taylor`]: a Taylor node per piece and
//! the Lagrange remainder over it, the width falling as `h⁵`). The
//! integrand's operations are ring operations, the square of `w` and its
//! reciprocal. `w` is a convex combination of the weights on every piece,
//! so where they are positive it is too; its enclosure over a piece is
//! wider than its range, and where that enclosure reaches zero the
//! reciprocal is unbounded and the round reads no enclosure, which a finer
//! round, whose pieces are narrower, removes.
//!
//! # Built once per call, read per piece
//!
//! [`rational_edge_q`] extracts the carrier's Bézier spans over the edge's
//! carrier interval through geom-core's certified decomposition
//! ([`geom_core::spline::SplineCoeffs::bernstein_spans`], the edge's ends
//! as extra breaks): `B`'s three channels and `w`, each span a Bernstein
//! row, turned once into the form its degree is read in ([`SpanForms`]).
//! Up to [`POWER_DEGREE_MAX`] that is a power form about the span's
//! centre. A round carries it to each piece by a Taylor shift and a scale
//! ([`piece_form`]), in `v = (t − p)/(q − p) − ½`, so Horner's argument is
//! never more than half a piece wide and its coefficients are the piece's
//! own: what a whole span's power series, read over the piece's interval,
//! loses to dependency on a high degree or a wide weight spread. The
//! shift's work is the degree's square per piece. Past that degree the
//! span keeps the Bernstein rows of its Taylor coefficients, and a piece
//! reads each at its middle by one sum over the row ([`span_jets`]): its
//! work is the degree's own, and so is its rounding. Nothing is rebuilt
//! as one call's schedule doubles the pieces; a sign walk that re-enters
//! the cap per round window rebuilds the edge per window, as it does a
//! spiric's.
//!
//! Each span is integrated in `t` over its part of the edge's carrier
//! interval, whose ends are knots or the edge's own parameters, exact
//! `f64` values: the rule's endpoint-bracket pad is never paid.

use geom::NurbsCurve3;
use geom_core::Point3;
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::spline::KnotVector;
use geom_core::spline::pieces::binomial_at;

use super::PropsError;
use super::bernstein::{Place, TaylorRows};
use super::bracket::pt;
use super::quad::RVec3;
use super::taylor::{Jet, ORDER};

/// One Bézier span `[a, b]` of a rational rim, inside the edge's carrier
/// interval: `B`'s three channels and `w`, as its degree is read
/// ([`SpanForms`]).
#[derive(Clone, Debug)]
pub struct RationalSpanQ {
    a: f64,
    b: f64,
    forms: SpanForms,
}

/// The greatest degree a span is read at as power forms. A power form's
/// terms cancel, so its rounding grows about threefold per degree and no
/// piece count removes it: at this degree it leaves a unit quarter arc's
/// area `2·10⁻¹¹` wide, at 16 `6·10⁻⁹` and at 29 `9·10⁻³`.
// work-bound: construction — a span past it is read in Bernstein form, with other bits
const POWER_DEGREE_MAX: usize = 11;

/// The degree each cut piece of a [`SpanForms::Bernstein`] span is as
/// narrow as ([`RationalEdgeQ::cut`]).
// work-bound: unspendable — no loop: divides a degree into cuts
const CUT_DEGREE: usize = 7;

/// The Taylor orders a [`SpanForms::Bernstein`] span holds: one past the
/// rule's, which the derivative's jet reads.
// work-bound: unspendable — no loop: the coefficients of a jet, and one
const HELD: usize = ORDER + 1;

/// How a span's four channels, `B`'s three and `w`, are held.
#[derive(Clone, Debug)]
enum SpanForms {
    /// Each as its power form about the span's centre ([`centred_power`]
    /// of its Bernstein row), carried to a piece by [`piece_form`]: the
    /// cheapest reading of a low degree.
    Power([Vec<Interval>; 4]),
    /// Each as the Bernstein rows of its Taylor coefficients on the span
    /// ([`TaylorRows`]), read anywhere in it by a sum of basis values,
    /// whose rounding grows with the degree and not with a power of it.
    Bernstein(Box<[TaylorRows<HELD>; 4]>),
}

impl SpanForms {
    /// The four channels' Bernstein rows on the span, as their degree is
    /// read.
    fn of(rows: [&[Interval]; 4]) -> Self {
        if rows[3].len() <= POWER_DEGREE_MAX + 1 {
            Self::Power(rows.map(centred_power))
        } else {
            Self::Bernstein(Box::new(rows.map(TaylorRows::of)))
        }
    }
}

/// A rational rim edge for the cap's rule: its spans over the edge's
/// carrier interval, its degree and its traversal sense.
#[derive(Clone, Debug)]
pub struct RationalEdgeQ {
    spans: Vec<RationalSpanQ>,
    degree: usize,
    forward: bool,
}

impl RationalEdgeQ {
    /// How many Bézier spans the edge integrates over, each at the
    /// round's piece count.
    #[must_use]
    pub fn span_count(&self) -> usize {
        self.spans.len()
    }

    /// How many equal pieces each piece asked for is read as. One through
    /// [`POWER_DEGREE_MAX`]. Past it a piece's width comes from the span's
    /// own hull of the fifth coefficient ([`span_jets`]), which a high
    /// degree makes large, as about `(degree·h)⁵` of the row's unevenness
    /// on a piece `h` of the span wide: the cut keeps `degree·h` at what
    /// degree [`CUT_DEGREE`] has, so a round starts as narrow at a high
    /// degree as at a low one.
    fn cut(&self) -> usize {
        if self.degree <= POWER_DEGREE_MAX {
            1
        } else {
            self.degree.div_ceil(CUT_DEGREE)
        }
    }

    /// The carrier's degree, which a piece's cost grows with.
    #[must_use]
    pub fn degree(&self) -> usize {
        self.degree
    }
}

/// A Bernstein row on `[0, 1]` as the power form about `½`:
/// `Σ dⱼ vʲ` with `v = u − ½`, in interval arithmetic. `dⱼ` is the row's
/// `j`-th differences read at the middle, `C(p, j)·Σᵢ C(p−j, i)·2^(j−p)·Δʲbᵢ`:
/// a mean of them, so a coefficient rounds as one difference does, `2ʲ·C(p, j)`
/// of the row's rounding, and the form `2ᵖ` of it over the span. (Taken about
/// `0` and shifted to the middle it is `3ᵖ`.) Every factor is exact or the
/// enclosure of its integer ([`binomial_at`]).
fn centred_power(row: &[Interval]) -> Vec<Interval> {
    let p = row.len() - 1;
    let mut differences = row.to_vec();
    (0..=p)
        .map(|j| {
            if j > 0 {
                differences = differences.windows(2).map(|w| w[1] - w[0]).collect();
            }
            let left = p - j;
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
            let share = pt(0.5f64.powi(left as i32));
            let mean = (differences.iter().enumerate()).fold(Interval::zero(), |acc, (i, &d)| {
                acc + d * (binomial_at::<Interval>(left, i) * share)
            });
            mean * binomial_at(p, j)
        })
        .collect()
}

/// The power form's derivative: `(k + 1)·c_{k+1}`.
fn slope_form(power: &[Interval]) -> Vec<Interval> {
    #[allow(clippy::cast_precision_loss)]
    (1..power.len()).map(|k| power[k] * pt(k as f64)).collect()
}

/// `Σ cⱼ vʲ` at the linear jet `v = v₀ + v₁·s`.
fn horner<const K: usize>(coeffs: &[Interval], [v0, v1]: [Interval; 2]) -> Jet<K> {
    coeffs
        .iter()
        .rev()
        .fold(Jet::cst(Interval::zero()), |acc, &c| {
            acc.mul_linear(v0, v1).add(Jet::cst(c))
        })
}

/// **A rational rim edge, ready for the rule**: the carrier's Bézier
/// spans over `[t0, t1]`, each span's `B = A − ref·w` and `w` about
/// `reference` as Bernstein rows (module docs).
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] where the carrier interval's
/// ends or the carrier's knots are not exact parameters, or the
/// decomposition refuses a row.
pub fn rational_edge_q(
    curve: &NurbsCurve3<Interval>,
    t0: Interval,
    t1: Interval,
    forward: bool,
    reference: Point3<Interval>,
) -> Result<RationalEdgeQ, PropsError> {
    rational_edge_q_split(curve, (t0, t1), forward, reference, &[])
}

/// [`rational_edge_q`] with its spans cut further at every `extra`
/// parameter strictly inside `[t0, t1]`: a projected image's sector
/// breaks, which the rotational lane's pieces refine.
///
/// # Errors
///
/// As [`rational_edge_q`].
pub fn rational_edge_q_split(
    curve: &NurbsCurve3<Interval>,
    (t0, t1): (Interval, Interval),
    forward: bool,
    reference: Point3<Interval>,
    extra: &[f64],
) -> Result<RationalEdgeQ, PropsError> {
    let mut spans = Vec::new();
    bernstein_rows(curve, (t0, t1), reference, extra, |(a, b), rows| {
        spans.push(RationalSpanQ {
            a,
            b,
            forms: SpanForms::of(rows),
        });
    })?;
    Ok(RationalEdgeQ {
        spans,
        degree: curve.degree(),
        forward,
    })
}

/// Each Bézier span of `curve` over `[t0, t1]`, cut further at `extra`, and
/// its four channels' Bernstein rows there: `B = A − ref·w`'s three, then
/// `w`.
fn bernstein_rows(
    curve: &NurbsCurve3<Interval>,
    (t0, t1): (Interval, Interval),
    reference: Point3<Interval>,
    extra: &[f64],
    mut span: impl FnMut((f64, f64), [&[Interval]; 4]),
) -> Result<(), PropsError> {
    let exact = super::bracket::exact_point;
    // The 3-D carrier's own parameters, not a chart image's ends.
    let (Some(t0), Some(t1)) = (exact(t0), exact(t1)) else {
        return Err(PropsError::QuadratureUnsupported {
            what: "a rational rim edge whose carrier interval ends are not exact parameters",
        });
    };
    let degree = curve.degree();
    // The held knots, each an exact parameter: a wider one refuses.
    let refused = PropsError::QuadratureUnsupported {
        what: "a rational rim whose knots are not exact parameters, or whose Bézier \
               decomposition refuses",
    };
    let kv = curve
        .knot_values()
        .values()
        .iter()
        .map(|&k| exact(k))
        .collect::<Option<Vec<f64>>>()
        .and_then(|knots| KnotVector::clamped(knots, degree).ok())
        .ok_or(refused.clone())?;
    // The carrier in homogeneous coordinates about the reference, one
    // channel per row: `B`'s three, then `w`.
    let r = reference;
    let channels: [Vec<Interval>; 4] = core::array::from_fn(|c| {
        curve
            .control()
            .iter()
            .zip(curve.held_weights())
            .map(|(p, &w)| match c {
                0 => (p.x - r.x) * w,
                1 => (p.y - r.y) * w,
                2 => (p.z - r.z) * w,
                _ => w,
            })
            .collect()
    });
    let breaks_at: Vec<f64> = [t0, t1]
        .into_iter()
        .chain(extra.iter().copied().filter(|&x| t0 < x && x < t1))
        .collect();
    let mut decomposed = Vec::with_capacity(4);
    for channel in &channels {
        decomposed.push(
            kv.with_coeffs(channel)
                .ok_or(refused.clone())?
                .bernstein_spans(&breaks_at),
        );
    }
    let breaks = decomposed[0].breaks().to_vec();
    for j in 0..breaks.len() - 1 {
        let (a, b) = (breaks[j], breaks[j + 1]);
        if a < t0 || b > t1 || a >= b {
            continue;
        }
        let rows: [&[Interval]; 4] = core::array::from_fn(|c| &decomposed[c].spans()[j][..]);
        if rows.iter().copied().flatten().any(|x| !x.is_certified()) {
            return Err(refused);
        }
        span((a, b), rows);
    }
    Ok(())
}

/// **A non-rational spline's vector area about `about` over `[t0, t1]`,
/// `½∫(x − about) × dx`, enclosed to the rounding of its control points**:
/// on each Bézier span the exact bilinear form of its Bernstein row `b`,
/// read from `about`,
///
/// ```text
/// ∫ b × db = b₀ × (b_p − b₀) + Σ_{i<j} m_ij·(eᵢ × eⱼ),   eᵢ = bᵢ − b₀,
/// m_ij = ∫(Nᵢ·Nⱼ′ − Nⱼ·Nᵢ′)
/// ```
///
/// Every product but the first is of the span's own size. A Gauss rule in
/// interval arithmetic reads the basis at each node over the span's knot
/// gap, so its width grows as the spans shorten
/// ([`super::loop_vector_area`]), and a marched chord has hundreds.
///
/// `None` where the interval's ends or the knots are not exact, the
/// decomposition refuses, or the carrier is rational.
#[must_use]
pub fn spline_vector_area(
    curve: &NurbsCurve3<Interval>,
    (t0, t1): (Interval, Interval),
    about: Point3<Interval>,
) -> Option<geom_core::Vec3<Interval>> {
    let weight = pt(curve.constant_weight()?);
    if super::bracket::exact_point(t0)? > super::bracket::exact_point(t1)? {
        return None;
    }
    let p = curve.degree();
    let over = |n: usize, k: usize| binomial_at::<Interval>(n, k);
    // `∫ Nᵢ·Nⱼ′` at degree `p`, over ½.
    let moment = |i: usize, j: usize| {
        let term = |k: usize| over(p - 1, k) / over(2 * p - 1, i + k);
        let below = if j > 0 { term(j - 1) } else { Interval::zero() };
        let above = if j < p { term(j) } else { Interval::zero() };
        over(p, i) * (below - above)
    };
    let moments: Vec<(usize, usize, Interval)> = (1..p)
        .flat_map(|i| (i + 1..=p).map(move |j| (i, j)))
        .map(|(i, j)| (i, j, (moment(i, j) - moment(j, i)) * pt(0.5)))
        .collect();
    let mut twice = geom_core::Vec3::<Interval>::zero();
    bernstein_rows(curve, (t0, t1), about, &[], |_, rows| {
        let b = |i: usize| geom_core::Vec3::new(rows[0][i], rows[1][i], rows[2][i]);
        let first = b(0);
        let e: Vec<_> = (0..=p).map(|i| b(i) - first).collect();
        let sum = moments.iter().fold(first.cross(e[p]), |acc, &(i, j, m)| {
            acc + e[i].cross(e[j]) * m
        });
        twice = twice + sum;
    })
    .ok()?;
    Some(twice * (pt(0.5) / weight.sqr()))
}

/// What one piece `[p, q]` of a span reads.
enum PieceForm<'e> {
    /// The span's power forms carried to the piece.
    Power(PiecePower),
    /// The span's own Bernstein rows, which a piece reads where it lies:
    /// the span's start, `1/(b − a)` and the rows.
    Span(Interval, Interval, &'e [TaylorRows<HELD>; 4]),
}

/// `B` and `dB/dv` and `w` as power forms about the piece's centre, in
/// `v = (t − p)/(q − p) − ½`, and `1/(q − p)`.
struct PiecePower {
    p: f64,
    inv_len: Interval,
    numer: [Vec<Interval>; 3],
    slope: [Vec<Interval>; 3],
    weight: Vec<Interval>,
    weight_slope: Vec<Interval>,
}

/// A span's centred forms carried to the piece `[p, q]`: in the span's
/// own `s = (t − a)/(b − a)`, the piece is `s = ½ + δ + h·v` with
/// `δ = (s₀ + s₁)/2 − ½` and `h = s₁ − s₀`, so each form `Σ dₖ (s − ½)ᵏ`
/// becomes `Σ eⱼ vʲ`, `eⱼ = hʲ·Σ_{k≥j} C(k, j)·δ^(k−j)·dₖ` (the Taylor
/// shift by `δ`, then the scale by `h`). `δ` and `h` are enclosed, so
/// each `eⱼ` encloses the exact one.
fn piece_form(span: &RationalSpanQ, p: f64, q: f64) -> PieceForm<'_> {
    let (a, len) = (pt(span.a), pt(span.b) - pt(span.a));
    let forms = match &span.forms {
        SpanForms::Power(forms) => forms,
        SpanForms::Bernstein(rows) => return PieceForm::Span(a, Interval::one() / len, rows),
    };
    let (s0, s1) = ((pt(p) - a) / len, (pt(q) - a) / len);
    let delta = geom::mid_param(s0, s1) - pt(0.5);
    let h = s1 - s0;
    // `δᵏ`, shared by the four channels, each as long as the degree's.
    let n = forms[3].len();
    let mut powers = Vec::with_capacity(n);
    let mut x = Interval::one();
    for _ in 0..n {
        powers.push(x);
        x = x * delta;
    }
    let local = |d: &[Interval]| -> Vec<Interval> {
        let n = d.len();
        let mut scale = Interval::one();
        (0..n)
            .map(|j| {
                let e = (j..n).fold(Interval::zero(), |acc, k| {
                    acc + d[k] * powers[k - j] * binomial_at(k, j)
                });
                let out = e * scale;
                scale = scale * h;
                out
            })
            .collect()
    };
    let numer: [Vec<Interval>; 3] = core::array::from_fn(|c| local(&forms[c]));
    let weight = local(&forms[3]);
    PieceForm::Power(PiecePower {
        p,
        inv_len: Interval::one() / (pt(q) - pt(p)),
        slope: core::array::from_fn(|c| slope_form(&numer[c])),
        numer,
        weight_slope: slope_form(&weight),
        weight,
    })
}

/// The jets of `B`, `dB/dt`, `w` and `dw/dt` on a piece, at the
/// enclosure `t` of the rule's node or of the whole piece, carried to
/// `K` coefficients.
fn piece_jets<const K: usize>(f: &PieceForm<'_>, t: Interval) -> RationalJets<K> {
    let f = match f {
        PieceForm::Power(f) => f,
        PieceForm::Span(a, inv_len, rows) => return span_jets(rows, (*a, *inv_len), t),
    };
    // `v = (t − p)/(q − p) − ½`, enclosed: the centre the forms are
    // about, whatever `f64` the rule's node rounds to.
    let v = [(t - pt(f.p)) * f.inv_len - pt(0.5), f.inv_len];
    let b: [Jet<K>; 3] = core::array::from_fn(|c| horner(&f.numer[c], v));
    // `dB/dt = dB/dv · dv/dt`.
    let db: [Jet<K>; 3] = core::array::from_fn(|c| horner(&f.slope[c], v).scale(f.inv_len));
    RationalJets {
        b,
        db,
        w: horner(&f.weight, v),
        dw: horner(&f.weight_slope, v).scale(f.inv_len),
    }
}

/// [`piece_jets`] off the span's own rows ([`SpanForms::Bernstein`]), `a`
/// the span's start and `inv_len` its `1/(b − a)`, in the span's own
/// `s = (t − a)/(b − a)`. At the middle of `t` each coefficient is its
/// row's sum `Σ cᵢ·sⁱ·(1 − s)ⁿ⁻ⁱ`. Over the whole of `t` each is in
/// its row's hull, and each but the last is its value at the middle plus
/// its slope times the reach: `(f⁽ᵏ⁾/k!)′ = (k + 1)·f⁽ᵏ⁺¹⁾/(k + 1)!`, by the
/// mean value theorem. In `t` the coefficient of order `k` is over
/// `(b − a)ᵏ`, and the derivative's is `k + 1` times the next one up.
fn span_jets<const K: usize>(
    rows: &[TaylorRows<HELD>; 4],
    (a, inv_len): (Interval, Interval),
    t: Interval,
) -> RationalJets<K> {
    const { assert!(K <= ORDER) }
    let place = Place::of((t - a) * inv_len, rows[3].degree());
    let jets = |channel: &TaylorRows<HELD>| -> (Jet<K>, Jet<K>) {
        let mut at = channel.over(&place);
        let mut scale = Interval::one();
        for x in &mut at {
            *x = *x * scale;
            scale = scale * inv_len;
        }
        (
            Jet(core::array::from_fn(|k| at[k])),
            #[allow(clippy::cast_precision_loss)]
            Jet(core::array::from_fn(|k| at[k + 1] * pt((k + 1) as f64))),
        )
    };
    let [x, y, z, w] = rows.each_ref().map(jets);
    RationalJets {
        b: [x.0, y.0, z.0],
        db: [x.1, y.1, z.1],
        w: w.0,
        dw: w.1,
    }
}

/// A rational carrier's homogeneous point on a piece as jets: the
/// numerator `B`, its derivative, the weight `w` and its derivative.
pub(super) struct RationalJets<const K: usize = ORDER> {
    pub(super) b: [Jet<K>; 3],
    pub(super) db: [Jet<K>; 3],
    pub(super) w: Jet<K>,
    pub(super) dw: Jet<K>,
}

/// **`∫ g(B, B′, w, w′) dt` over the edge's carrier interval**, span by
/// span at `pieces(i)` pieces on span `i` ([`super::taylor::composite_each`]), for `N` integrands of
/// the carrier's homogeneous numerator `B`, its derivative and its
/// weight `w`, each handed as jets; with per integrand the part of its
/// width a later round removes. The traversal is NOT folded in.
pub(super) fn rational_integrals_each<const N: usize>(
    e: &RationalEdgeQ,
    pieces: impl Fn(usize) -> usize,
    g: impl Fn(&RationalJets) -> [Jet; N],
) -> ([Interval; N], [f64; N]) {
    super::taylor::composite_each(
        e.spans
            .iter()
            .enumerate()
            .map(|(i, s)| (s.a, s.b, s, pieces(i) * e.cut())),
        |s, p, q| piece_form(s, p, q),
        |f, t| g(&piece_jets(f, t)),
    )
}

/// **[`super::taylor::primitive_each`] over the edge's spans**: the rule
/// with a running primitive `y`, from `start` at the carrier interval's
/// start, at `pieces(i)` pieces on span `i`. The traversal is NOT folded
/// in.
pub(super) fn rational_primitive_each<const N: usize>(
    e: &RationalEdgeQ,
    pieces: impl Fn(usize) -> usize,
    start: Interval,
    g: impl Fn(&RationalJets) -> super::taylor::Integrand<N>,
) -> super::taylor::Primitive<N> {
    super::taylor::primitive_each(
        e.spans
            .iter()
            .enumerate()
            .map(|(i, s)| (s.a, s.b, s, pieces(i) * e.cut())),
        start,
        |s, p, q| piece_form(s, p, q),
        |f, t| g(&piece_jets(f, t)),
    )
}

/// Per span, the fewest pieces (a power of two up to `most`) on each of
/// which `fits(B, B′, w, w′, h)` holds, the jets enclosing the piece
/// carried to the `K` coefficients `fits` reads
/// ([`super::taylor::pieces_where`]).
pub(super) fn rational_span_pieces<const K: usize>(
    e: &RationalEdgeQ,
    most: usize,
    fits: impl Fn(&RationalJets<K>, f64) -> bool,
) -> Vec<usize> {
    e.spans
        .iter()
        .map(|s| {
            super::taylor::pieces_where(
                (s.a, s.b),
                most,
                |p, q| piece_form(s, p, q),
                |f, t, h| fits(&piece_jets(f, t), h),
            )
        })
        .collect()
}

/// **`Σ h·bound(B, B′, w, w′)` over the edge's pieces**, `pieces` per span
/// ([`super::taylor::rate_bound_over`]): `bound` reads the jets enclosing
/// the piece, carried to the `K` coefficients it reads, and answers an
/// upper bound of a nonnegative rate over it.
pub(super) fn rational_rate_bound<const K: usize>(
    e: &RationalEdgeQ,
    pieces: usize,
    bound: impl Fn(&RationalJets<K>) -> f64,
) -> f64 {
    super::taylor::rate_bound_over(
        e.spans.iter().map(|s| (s.a, s.b, s)),
        pieces * e.cut(),
        |s, p, q| piece_form(s, p, q),
        |f, t| bound(&piece_jets(f, t)),
    )
}

/// One rational rim edge's vector-area term `(1/2)∫ B × B′/w² dt` at
/// `pieces` per span, traversal folded in, and per component the part of
/// its width a later round removes.
#[must_use]
pub fn rational_vector_area_split(e: &RationalEdgeQ, pieces: usize) -> (RVec3, [f64; 3]) {
    rational_vector_area_each(e, |_| pieces)
}

/// [`rational_vector_area_split`] at `pieces(i)` pieces on span `i`.
pub(super) fn rational_vector_area_each(
    e: &RationalEdgeQ,
    pieces: impl Fn(usize) -> usize,
) -> (RVec3, [f64; 3]) {
    let (va, removable) = rational_integrals_each(e, pieces, |j| {
        let (b, db) = (j.b, j.db);
        let scale = j.w.sqr().recip().scale(pt(0.5));
        [
            b[1].mul(db[2]).sub(b[2].mul(db[1])),
            b[2].mul(db[0]).sub(b[0].mul(db[2])),
            b[0].mul(db[1]).sub(b[1].mul(db[0])),
        ]
        .map(|c| c.mul(scale))
    });
    (if e.forward { va } else { va.map(|x| -x) }, removable)
}

/// **One rational rim edge's strip sum `∫ h dω`** over the plane whose
/// normal is `normal` and which the reference stands `offset` over
/// (`super::planar`), at `pieces` per span, traversal folded in, and the
/// part of its width a later round removes: with `h = offset + N·B/w` and
/// `dω = N·(B × B′)/w² dt`, the integrand is
/// `(offset·w + N·B)·(N·(B × B′))/w³`.
pub(super) fn rational_strip(
    e: &RationalEdgeQ,
    (normal, offset): (&RVec3, Interval),
    pieces: usize,
) -> (Interval, f64) {
    let along = |v: &[Jet; 3]| {
        v[0].scale(normal[0])
            .add(v[1].scale(normal[1]))
            .add(v[2].scale(normal[2]))
    };
    let ([sum], [removable]) = rational_integrals_each(
        e,
        |_| pieces,
        |j| {
            let (b, db) = (j.b, j.db);
            let rate = [
                b[1].mul(db[2]).sub(b[2].mul(db[1])),
                b[2].mul(db[0]).sub(b[0].mul(db[2])),
                b[0].mul(db[1]).sub(b[1].mul(db[0])),
            ];
            let height = along(&b).add(j.w.scale(offset));
            [height.mul(along(&rate)).mul(j.w.mul(j.w.sqr()).recip())]
        },
    );
    (if e.forward { sum } else { -sum }, removable)
}

#[cfg(test)]
// The truths are quoted at the reference's 40 digits, rounded at the parse.
#[allow(clippy::unwrap_used, clippy::panic, clippy::excessive_precision)]
mod tests {
    use super::*;

    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;

    fn iv(x: f64) -> Interval {
        pt(x)
    }

    /// A planar rational carrier at the interval scalar, `z = 0`.
    fn carrier(
        knots: Vec<f64>,
        degree: usize,
        pts: &[[f64; 2]],
        w: &[f64],
    ) -> NurbsCurve3<Interval> {
        let points = pts
            .iter()
            .map(|p| Point3::new(iv(p[0]), iv(p[1]), iv(0.0)))
            .collect();
        carrier_through(knots, degree, points, w)
    }

    fn carrier_through(
        knots: Vec<f64>,
        degree: usize,
        points: Vec<Point3<Interval>>,
        w: &[f64],
    ) -> NurbsCurve3<Interval> {
        NurbsCurve3::new(
            geom_core::spline::Knots::from(KnotVector::clamped(knots, degree).unwrap())
                .fixture_at(geom_core::Real::from_f64),
            points,
            w.iter().map(|&x| iv(x)).collect(),
        )
        .unwrap()
    }

    fn domain(c: &NurbsCurve3<Interval>) -> (f64, f64) {
        let k = c.knot_values().values();
        (k[c.degree()].lo(), k[k.len() - 1 - c.degree()].lo())
    }

    fn z_area(c: &NurbsCurve3<Interval>, pieces: usize) -> (Interval, f64) {
        let r = c.control()[0];
        let (lo, hi) = domain(c);
        let e = rational_edge_q(c, iv(lo), iv(hi), true, r).unwrap();
        let (va, rem) = rational_vector_area_split(&e, pieces);
        assert!(
            va[0].mag() == 0.0 && va[1].mag() == 0.0,
            "a planar rim's vector area is along z: {va:?}"
        );
        (va[2], rem[2])
    }

    /// Composite Simpson on the definition at `f64`, 2¹⁶ panels over the domain:
    /// a reference independent of the lane's algebra (it reads `P` and
    /// `P′` off the carrier's own evaluator, not `B × B′/w²`).
    fn simpson(c: &NurbsCurve3<Interval>) -> f64 {
        let f = c.fixture_at(|x: Interval| x.lo());
        let r = f.control()[0];
        let (lo, hi) = domain(c);
        let g = |t: f64| {
            let (p, d) = f.ders1(t);
            0.5 * ((p.x - r.x) * d.y - (p.y - r.y) * d.x)
        };
        let m = 1 << 16;
        #[allow(clippy::cast_precision_loss)]
        let h = (hi - lo) / m as f64;
        let mut acc = g(lo) + g(hi);
        for i in 1..m {
            #[allow(clippy::cast_precision_loss)]
            let t = lo + i as f64 * h;
            acc += if i % 2 == 1 { 4.0 } else { 2.0 } * g(t);
        }
        acc * h / 3.0
    }

    /// **A rational rim's strip sum encloses its definition**,
    /// `∫ h·N·((P − r) × P′) dt` over a plane leaning well off the rim's
    /// own, against composite Simpson at `f64` off the carrier's own
    /// evaluator; the reversed edge reads its negative. The planar cases are
    /// read about their first control point, and one that leaves its plane
    /// about a point off the curve.
    #[test]
    fn a_rational_rims_strip_encloses_its_definition() {
        let (n, offset) = (geom_core::Vec3::new(0.125, -0.25, 1.0), 0.375);
        let normal = [iv(n.x), iv(n.y), iv(n.z)];
        let mut read_about: Vec<_> = cases()
            .into_iter()
            .map(|(name, c)| (name, c.control()[0], c))
            .collect();
        let skew = [[1.0, 0.0, -0.5], [1.5, 1.2, 0.75], [-0.2, 1.0, 0.25]];
        read_about.push((
            "a quadratic out of its plane",
            Point3::new(iv(0.5), iv(-1.0), iv(0.25)),
            carrier_through(
                vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                2,
                skew.iter()
                    .map(|p| Point3::new(iv(p[0]), iv(p[1]), iv(p[2])))
                    .collect(),
                &[1.0, 0.6, 1.3],
            ),
        ));
        for (name, about, c) in read_about {
            let f = c.fixture_at(|x: Interval| x.lo());
            let (r, (lo, hi)) = (about.map(|x: Interval| x.lo()), domain(&c));
            let g = |t: f64| {
                let (p, d) = f.ders1(t);
                (offset + n.dot(p - r)) * n.dot((p - r).cross(d))
            };
            let panels = 1 << 12;
            let h = (hi - lo) / f64::from(panels);
            let sum: f64 = (1..panels)
                .map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * g(lo + f64::from(i) * h))
                .sum();
            let want = (g(lo) + g(hi) + sum) * h / 3.0;
            let read = |forward, pieces| {
                let e = rational_edge_q(&c, iv(lo), iv(hi), forward, about).unwrap();
                rational_strip(&e, (&normal, iv(offset)), pieces).0
            };
            let (mut last, mut got) = (f64::INFINITY, iv(0.0));
            for pieces in [16, 32, 64, 128, 256] {
                got = read(true, pieces);
                assert!(
                    got.lo() <= want && want <= got.hi(),
                    "{name} at {pieces} pieces: {got:?} must hold {want:e}"
                );
                assert!(
                    got.width() < last,
                    "{name}: the enclosure tightens as the pieces double"
                );
                last = got.width();
            }
            let back = read(false, 256);
            assert!(
                last < 1e-9,
                "{name}: at 256 pieces the enclosure is {last:e} wide"
            );
            assert_eq!((back.lo(), back.hi()), (-got.hi(), -got.lo()), "{name}");
        }
    }

    /// **A spline's vector area is enclosed to its control points'
    /// rounding, however short its spans**: a cubic of 400 spans round a
    /// skew closed-form curve, a metre from the point it is read about,
    /// against composite Simpson of the definition.
    #[test]
    fn a_splines_vector_area_keeps_its_digits_over_short_spans() {
        let n = 403_u32;
        let point = |i: u32| {
            let t = 0.7 * f64::from(i) / f64::from(n);
            Point3::new(iv(1.0 + t.cos()), iv(t.sin()), iv(0.3 * t * t))
        };
        let mut knots = vec![0.0; 4];
        knots.extend((1..n - 3).map(f64::from));
        knots.extend(vec![f64::from(n - 3); 4]);
        let curve = NurbsCurve3::new(
            geom_core::spline::Knots::from(KnotVector::clamped(knots, 3).unwrap())
                .fixture_at(geom_core::Real::from_f64),
            (0..n).map(point).collect(),
            vec![iv(1.0); n as usize],
        )
        .unwrap();
        let ends = (3.25, 390.5);
        let got = spline_vector_area(&curve, (iv(ends.0), iv(ends.1)), Point3::origin()).unwrap();
        let f = curve.fixture_at(|x: Interval| x.lo());
        let panels = 1 << 12;
        let h = (ends.1 - ends.0) / f64::from(panels);
        let g = |i: i32| {
            let (p, d) = f.ders1(ends.0 + f64::from(i) * h);
            (p - Point3::origin()).cross(d) * 0.5
        };
        let inner = (1..panels).fold(g(0) + g(panels), |acc, i| {
            acc + g(i) * if i % 2 == 1 { 4.0 } else { 2.0 }
        });
        let want = inner * (h / 3.0);
        for (got, want) in [(got.x, want.x), (got.y, want.y), (got.z, want.z)] {
            assert!(
                got.lo() - 1e-13 <= want && want <= got.hi() + 1e-13 && got.width() < 1e-12,
                "{got:?}, {:e} wide, against {want:e}",
                got.width()
            );
        }
    }

    /// **A jet carried to fewer coefficients holds the full jet's
    /// leading ones, bit for bit** (`Jet`'s docs): every piece of the
    /// cases' carriers, at its node and over it, at one and two
    /// coefficients against the rule's five.
    #[test]
    fn a_shorter_jet_is_the_full_jets_leading_coefficients() {
        /// Every jet's first `n` coefficients' bits.
        fn lead<const K: usize>(j: &RationalJets<K>, n: usize) -> Vec<(u64, u64)> {
            [j.b[0], j.b[1], j.b[2], j.db[0], j.db[1], j.db[2], j.w, j.dw]
                .iter()
                .flat_map(|jet| {
                    jet.0[..n]
                        .iter()
                        .map(|x| (x.lo().to_bits(), x.hi().to_bits()))
                })
                .collect()
        }
        let mut read = 0;
        for (label, c) in cases() {
            let (lo, hi) = domain(&c);
            let e = rational_edge_q(&c, iv(lo), iv(hi), true, c.control()[0]).unwrap();
            for s in &e.spans {
                for pieces in [1, 3] {
                    for i in 0..pieces {
                        let (p, q) = (
                            super::super::taylor::node(s.a, s.b, pieces, i),
                            super::super::taylor::node(s.a, s.b, pieces, i + 1),
                        );
                        let f = piece_form(s, p, q);
                        for t in [pt(geom::bracket_mid((p, q))), Interval::from_bounds(p, q)] {
                            let full = piece_jets::<5>(&f, t);
                            assert_eq!(
                                lead(&piece_jets::<1>(&f, t), 1),
                                lead(&full, 1),
                                "{label}: one coefficient"
                            );
                            assert_eq!(
                                lead(&piece_jets::<2>(&f, t), 2),
                                lead(&full, 2),
                                "{label}: two coefficients"
                            );
                            read += 1;
                        }
                    }
                }
            }
        }
        assert!(read > 0, "no piece read");
    }

    const R: f64 = 1.029_25;

    /// The vase's rim: a quarter circle of radius `R` as a rational
    /// quadratic (weights `1, √2/2, 1`), whose segment about its start is
    /// `R²·(π/2 − 1)/2` exactly.
    fn quarter() -> NurbsCurve3<Interval> {
        carrier(
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
            &[[R, 0.0], [R, R], [0.0, R]],
            &[1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        )
    }

    fn cases() -> Vec<(&'static str, NurbsCurve3<Interval>)> {
        let ab = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        vec![
            ("the vase's quarter circle", quarter()),
            (
                "an ellipse-type quadratic (w₁² < w₀w₂)",
                carrier(
                    ab.clone(),
                    2,
                    &[[1.0, 0.0], [1.5, 1.2], [-0.2, 1.0]],
                    &[1.0, 0.6, 1.3],
                ),
            ),
            (
                "a hyperbola-type quadratic (w₁² > w₀w₂)",
                carrier(
                    ab,
                    2,
                    &[[1.0, 0.0], [1.5, 1.2], [-0.2, 1.0]],
                    &[1.0, 1.8, 1.3],
                ),
            ),
            (
                "a rational cubic over two spans",
                carrier(
                    vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0],
                    3,
                    &[[0.0, 0.0], [1.0, 2.0], [2.0, -1.0], [3.0, 1.0], [2.5, 2.5]],
                    &[1.0, 2.0, 0.5, 1.0, 1.5],
                ),
            ),
        ]
    }

    /// **Every rational rim the class holds measures, and its enclosure
    /// holds the truth**: the vase's quarter circle against its closed
    /// segment, and an ellipse-type and a hyperbola-type quadratic and a
    /// rational cubic across a simple interior knot against Simpson on
    /// the definition, at the piece counts a schedule visits. The
    /// enclosure tightens as `h⁵` (32× per doubling at the finest two).
    #[test]
    fn every_rational_rim_measures_and_its_enclosure_holds_the_truth() {
        let exact = 0.5 * R * R * (core::f64::consts::FRAC_PI_2 - 1.0);
        for (name, c) in cases() {
            let truth = if name.starts_with("the vase") {
                exact
            } else {
                simpson(&c)
            };
            let mut last = f64::INFINITY;
            for pieces in [16, 32, 64, 128, 256] {
                let (z, _) = z_area(&c, pieces);
                assert!(
                    z.is_certified() && z.lo() <= truth && truth <= z.hi(),
                    "{name}, {pieces} pieces: {z:?} must hold {truth:e}"
                );
                assert!(
                    z.width() < last,
                    "{name}: the enclosure tightens as the pieces double"
                );
                last = z.width();
            }
            assert!(
                last < 1e-8 * truth.abs(),
                "{name}: at 256 pieces the enclosure is {last:e} wide"
            );
        }
    }

    /// **The width the rule leaves is its remainder's**: at a resolution
    /// where the round reports what a later one removes, that removable
    /// part is all but the rounding of the enclosure — the remainder term
    /// is what holds the truth, so a rule without it would not.
    #[test]
    fn the_remainder_is_what_the_width_holds() {
        let c = quarter();
        let (z, removable) = z_area(&c, 16);
        assert!(
            removable > 0.0 && removable <= z.width(),
            "{removable:e} of {:e}",
            z.width()
        );
        assert!(
            removable >= 0.99 * z.width(),
            "{removable:e} of {:e}",
            z.width()
        );
    }

    /// Reversed traversal negates the term, to the bit.
    #[test]
    fn reversed_traversal_negates() {
        let c = quarter();
        let r = c.control()[0];
        let fwd = rational_edge_q(&c, iv(0.0), iv(1.0), true, r).unwrap();
        let rev = rational_edge_q(&c, iv(0.0), iv(1.0), false, r).unwrap();
        let (a, _) = rational_vector_area_split(&fwd, 32);
        let (b, _) = rational_vector_area_split(&rev, 32);
        assert_eq!(
            [a[2].lo(), a[2].hi()].map(f64::to_bits),
            [(-b[2]).lo(), (-b[2]).hi()].map(f64::to_bits)
        );
    }

    /// A part of the carrier interval: the span is clipped to it, and the
    /// quarter's first half holds the circular segment `R²·(θ − sin θ)/2`
    /// of the angle `θ` that `P(0.5)` subtends (the arc's parameter is not
    /// its angle, so `θ` is read off the point).
    #[test]
    fn a_part_of_the_carrier_interval_is_clipped() {
        let c = quarter();
        let r = c.control()[0];
        let e = rational_edge_q(&c, iv(0.0), iv(0.5), true, r).unwrap();
        let (va, _) = rational_vector_area_split(&e, 128);
        let f = c.fixture_at(|x: Interval| x.lo());
        let p = f.eval(0.5);
        // About the start, the region between the chord to `P(0.5)` and
        // the arc: the circular segment of the angle it subtends.
        let theta = p.y.atan2(p.x);
        let truth = 0.5 * R * R * (theta - theta.sin());
        assert!(
            va[2].lo() <= truth && truth <= va[2].hi(),
            "{:?} ∌ {truth:e}",
            va[2]
        );
    }

    /// **An edge that starts a rounding before a knot measures as one that
    /// starts on it**: its first span holds fewer numbers than it is cut in
    /// pieces, and those of no width add nothing.
    #[test]
    fn an_edge_that_starts_a_rounding_before_a_knot_measures() {
        let (_, c) = (cases().into_iter())
            .find(|(name, _)| name.contains("cubic"))
            .unwrap();
        let knots = c.knot_values().values().to_vec();
        let end = knots[knots.len() - 1].lo();
        let knot = (knots.iter().map(|k| k.lo()))
            .find(|&k| k > knots[0].lo() && k < end)
            .unwrap();
        let from = |t0: f64| {
            let e = rational_edge_q(&c, iv(t0), iv(end), true, c.control()[0]).unwrap();
            let (area, _) = rational_vector_area_split(&e, 64);
            // A bound of the numerator's speed, a finite rate on every piece.
            let speed = |j: &RationalJets<2>| j.db[0].0[0].mag();
            let fits = |j: &RationalJets<2>, _: f64| j.db[0].0[0].is_certified();
            (
                area[2],
                rational_rate_bound::<2>(&e, 4, speed),
                rational_span_pieces::<2>(&e, 64, fits),
            )
        };
        let (on, before) = (from(knot), from(knot.next_down()));
        assert_eq!(
            (on.2.len() + 1, &on.2[..]),
            (before.2.len(), &before.2[1..])
        );
        assert_eq!(before.2[0], 1);
        assert!(
            before.0.is_certified() && before.0.width() < 1.01 * on.0.width(),
            "{:?}",
            before.0
        );
        assert!(before.0.lo() < on.0.hi() && on.0.lo() < before.0.hi());
        assert!(
            (before.1 - on.1).abs() < 1e-9 * on.1,
            "{} {}",
            before.1,
            on.1
        );
    }

    /// A rational carrier in space at the interval scalar.
    fn carrier3(
        knots: &[f64],
        degree: usize,
        pts: &[[f64; 3]],
        w: &[f64],
    ) -> NurbsCurve3<Interval> {
        NurbsCurve3::new(
            geom_core::spline::Knots::from(KnotVector::clamped(knots.to_vec(), degree).unwrap())
                .fixture_at(geom_core::Real::from_f64),
            pts.iter()
                .map(|p| Point3::new(iv(p[0]), iv(p[1]), iv(p[2])))
                .collect(),
            w.iter().map(|&x| iv(x)).collect(),
        )
        .unwrap()
    }

    #[allow(clippy::type_complexity)]
    fn hard_cases() -> Vec<(
        &'static str,
        NurbsCurve3<Interval>,
        [f64; 3],
        (f64, f64),
        [f64; 3],
    )> {
        let q = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let base = [[1.0, 0.0, 0.0], [1.5, 1.2, 0.0], [-0.2, 1.0, 0.0]];
        let deg7: Vec<f64> = [0.0; 8].into_iter().chain([2.0; 8]).collect();
        vec![
            (
                "degree 7, weights 0.1 to 9",
                carrier3(
                    &deg7,
                    7,
                    &[
                        [0.0, 0.0, 0.0],
                        [1.0, 2.0, 0.0],
                        [2.0, -1.0, 0.0],
                        [3.0, 1.0, 0.0],
                        [2.5, 2.5, 0.0],
                        [1.0, 3.0, 0.0],
                        [0.0, 2.0, 0.0],
                        [-1.0, 1.0, 0.0],
                    ],
                    &[1.0, 9.0, 0.1, 4.0, 0.3, 6.0, 0.2, 1.0],
                ),
                [0.0, 0.0, 0.0],
                (0.0, 2.0),
                [0.0, 0.0, 2.992_793_367_736_956_826],
            ),
            (
                "a quintic over a double knot, weights 0.05 to 50",
                carrier3(
                    &[
                        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
                    ],
                    5,
                    &[
                        [0.0, 0.0, 0.0],
                        [1.0, 2.0, 0.1],
                        [2.0, -1.0, 0.0],
                        [3.0, 1.0, -0.2],
                        [2.5, 2.5, 0.0],
                        [1.0, 3.0, 0.0],
                        [0.0, 2.0, 0.3],
                        [-1.0, 1.0, 0.0],
                        [-0.5, 0.0, 0.0],
                    ],
                    &[1.0, 50.0, 0.05, 3.0, 0.2, 10.0, 0.5, 7.0, 1.0],
                ),
                [0.2, 0.3, 0.0],
                (0.0, 1.0),
                [
                    0.053_010_271_318_522_123_5,
                    0.119_777_451_817_015_245_7,
                    3.552_025_280_598_975_693,
                ],
            ),
            (
                "an end weight of 1e-6",
                carrier3(&q, 2, &base, &[1e-6, 1.0, 1.0]),
                [1.0, 0.0, 0.0],
                (0.0, 1.0),
                [0.0, 0.0, 0.969_993_597_114_767_398_7],
            ),
            (
                "a middle weight of 1e3",
                carrier3(&q, 2, &base, &[1.0, 1e3, 1.3]),
                [1.0, 0.0, 0.0],
                (0.0, 1.0),
                [0.0, 0.0, 0.969_991_841_666_348_673_7],
            ),
        ]
    }

    /// The edge's term about `r` over `[t0, t1]` at `pieces`.
    fn term(c: &NurbsCurve3<Interval>, r: [f64; 3], (t0, t1): (f64, f64), pieces: usize) -> RVec3 {
        let r = Point3::new(iv(r[0]), iv(r[1]), iv(r[2]));
        let e = rational_edge_q(c, iv(t0), iv(t1), true, r).unwrap();
        rational_vector_area_split(&e, pieces).0
    }

    /// The unit quarter circle's homogeneous rows raised to degree `p` by
    /// `factor`, a positive polynomial's row, which moves no point: `x·w`,
    /// `y·w`, `0`, `w`.
    fn raised_quarter(factor: &[f64]) -> [Vec<f64>; 4] {
        let s = core::f64::consts::FRAC_1_SQRT_2;
        [[1.0, s, 0.0], [0.0, s, 1.0], [0.0; 3], [1.0, s, 1.0]]
            .map(|row| geom_core::spline::derivative::row_product(&row, factor).unwrap())
    }

    /// **A rim's reading holds its closed form at every degree, and one
    /// round's width does not grow with it.** The quarter circle about its
    /// start encloses the segment `(π/2 − 1)/2`; raised by a constant it is
    /// the one polynomial at every degree, so 64 pieces read it at the
    /// degree-2 arc's width, through the last degree held as power forms
    /// and past it. Raised by an uneven factor the row's high differences
    /// are large: it starts a round at 16 pieces within ten times what
    /// degree 11 does, and still holds the value.
    #[test]
    fn a_high_degree_rims_reading_is_as_tight_as_a_low_ones() {
        let exact = 0.5 * (core::f64::consts::FRAC_PI_2 - 1.0);
        let read = |factor: &[f64], pieces: usize| {
            let [x, y, z, w] = raised_quarter(factor);
            let about = |row: &[f64], start: f64| -> Vec<Interval> {
                row.iter()
                    .zip(&w)
                    .map(|(&c, &w)| iv(c) - iv(w) * iv(start))
                    .collect()
            };
            let rows = [
                about(&x, 1.0),
                about(&y, 0.0),
                about(&z, 0.0),
                about(&w, 0.0),
            ];
            let degree = factor.len() + 1;
            let e = RationalEdgeQ {
                spans: vec![RationalSpanQ {
                    a: 0.0,
                    b: 1.0,
                    forms: SpanForms::of(rows.each_ref().map(|row| &row[..])),
                }],
                degree,
                forward: true,
            };
            let area = rational_vector_area_split(&e, pieces).0[2];
            // The rows are `f64` products, each within a few ulps of the
            // raised net's own.
            assert!(
                area.lo() <= exact + 1e-14 && exact - 1e-14 <= area.hi(),
                "degree {degree}: {area:?} misses {exact}"
            );
            area.width()
        };
        let low = read(&[1.0], 64);
        for degree in [POWER_DEGREE_MAX, POWER_DEGREE_MAX + 1, 29, 57, 200] {
            let width = read(&vec![1.0; degree - 1], 64);
            assert!(width <= 1.5 * low, "degree {degree}: {width:e}, {low:e}");
        }
        let uneven = |degree: usize| {
            let factor: Vec<f64> = (0..degree - 1).map(|i| [1.0, 1.25, 0.875][i % 3]).collect();
            read(&factor, 16)
        };
        let low = uneven(POWER_DEGREE_MAX);
        for degree in [POWER_DEGREE_MAX + 1, 14, 21, 29, 57] {
            let width = uneven(degree);
            assert!(width <= 10.0 * low, "degree {degree}: {width:e}, {low:e}");
        }
    }

    /// **A span's jets enclose the exact ones over the whole of `t`**
    /// ([`span_jets`]): a rough row of degree 13 and of 20 on a span two
    /// long, its Taylor coefficients and its derivative's at five places
    /// in each `t`, against exact rationals. Narrow and wide `t` both: at a
    /// narrow one the mean-value step is what bounds a coefficient, at a
    /// wide one its hull is. Red where the step's `k + 1` is left out.
    #[test]
    fn a_spans_jets_enclose_the_exact_ones() {
        use crate::exact_q::Q;
        use num_bigint::BigInt;
        let choose = |n: usize, k: usize| {
            (0..k).fold(BigInt::from(1), |c, j| {
                c * BigInt::from(n - j) / BigInt::from(j + 1)
            })
        };
        for p in [13_usize, 20] {
            // The row in eighths.
            let row: Vec<i32> = (0..=p)
                .map(|i| i32::try_from((i * 7 + 3) % 11).unwrap())
                .collect();
            let held: Vec<Interval> = row.iter().map(|&x| iv(f64::from(x) / 8.0)).collect();
            let rows = [&held, &held, &held, &held].map(|r| TaylorRows::of(r));
            // Order `k`'s coefficient at `s = m/1024`, over `2ᵏ`.
            let exact = |k: usize, m: i32| {
                let mut c: Vec<BigInt> = row.iter().map(|&x| BigInt::from(x)).collect();
                for _ in 0..k {
                    c = c.windows(2).map(|w| &w[1] - &w[0]).collect();
                }
                let n = p - k;
                let power = |x: i32, e: usize| BigInt::from(x).pow(u32::try_from(e).unwrap());
                let sum: BigInt = c
                    .iter()
                    .enumerate()
                    .map(|(i, c)| c * choose(n, i) * power(m, i) * power(1024 - m, n - i))
                    .sum();
                Q::whole(sum * choose(p, k)).div(&Q::whole(power(1024, n) * power(2, k + 3)))
            };
            // `t = 2s`, so its ends in 512ths are `m`'s.
            for (lo, hi) in [(384, 384), (384, 388), (128, 192), (0, 1024)] {
                let at = |m: i32| f64::from(m) / 512.0;
                let t = Interval::from_bounds(at(lo), at(hi));
                let jets: RationalJets<ORDER> = span_jets(&rows, (iv(0.0), iv(0.5)), t);
                for step in 0..=4 {
                    let m = lo + (hi - lo) / 4 * step;
                    let holds = |x: Interval, want: &Q, what: &str| {
                        assert!(
                            Q::of(x.lo()).le(want) && want.le(&Q::of(x.hi())),
                            "degree {p}, t in {t:?}, at {}: {what} {x:?}",
                            at(m)
                        );
                    };
                    for k in 0..ORDER {
                        holds(jets.w.0[k], &exact(k, m), "the row's");
                        let next = exact(k + 1, m).mul(&Q::whole((k + 1).into()));
                        holds(jets.dw.0[k], &next, "the derivative's");
                    }
                }
            }
        }
    }

    /// **The power form encloses the exact one past the binomials an
    /// `f64` holds.** A Bernstein row of ones is the constant one, whose
    /// power form is `1, 0, 0, …`: every coefficient holds its value at
    /// degrees either side of 56, and at 130, past what a `u128` holds.
    #[test]
    fn the_power_form_of_one_holds_at_every_degree() {
        for p in [7, 56, 57, 58, 130] {
            let power = centred_power(&vec![Interval::one(); p + 1]);
            assert_eq!(power.len(), p + 1);
            for (k, c) in power.iter().enumerate() {
                let want = if k == 0 { 1.0 } else { 0.0 };
                assert!(
                    c.is_certified() && c.lo() <= want && want <= c.hi(),
                    "degree {p}, coefficient {k}: {c:?}"
                );
            }
        }
    }

    /// **A power form rounds as its row's own differences do**: over the
    /// span, a row of numbers near one reads within `2ᵖ` of a sum's
    /// rounding of its `p + 1` points. Red where the form is taken about an
    /// end of the span and shifted to the middle, `3ᵖ`: seven times that at
    /// degree 5, and eighty at 11.
    #[test]
    fn a_power_form_rounds_as_its_rows_differences_do() {
        for p in 3..=POWER_DEGREE_MAX {
            #[allow(clippy::cast_precision_loss)]
            let row: Vec<Interval> = (0..=p).map(|i| pt(1.0 + 0.1 * (i as f64).sin())).collect();
            let over_the_span: f64 = (centred_power(&row).iter().zip(0..))
                .map(|(c, j)| c.width() * 0.5f64.powi(j))
                .sum();
            #[allow(clippy::cast_precision_loss)]
            let sum = (p + 1) as f64 * f64::EPSILON;
            let factor = over_the_span / sum / 2f64.powi(i32::try_from(p).unwrap());
            println!("degree {p}: {factor}");
            assert!(factor <= 4.0, "degree {p}: {factor} times 2^p of a sum's");
        }
    }

    /// **A rim of degree past 3, or of weights spread over decades, holds
    /// its 40-digit truth at every resolution, and narrows** (the truths:
    /// mpmath at 40 digits on the carrier's own Cox–de Boor evaluation,
    /// the quadrature split at its knots). A degree-7 span with weights
    /// from 0.1 to 9 is under `1e-3` wide by 256 pieces (`6.6e-8` by 1024,
    /// measured); a quintic over a double knot with weights from 0.05 to 50
    /// under `1e-3` by 1024 (`5.9e-8` by 4096); a quadratic of middle
    /// weight `1e3` under `0.02` by 4096 (`4.5e-6` by 16384). Read as one
    /// power series over the whole span, the degree-7 span had no finite
    /// enclosure below 1024 pieces. An end weight of `1e-6` holds its truth
    /// but is not live within the schedule's reach: `1/w²` peaks near
    /// `1e12` over about `1e-6` of the parameter, which equal pieces do not
    /// resolve
    /// (`work/quad/a-rational-rim-with-a-near-zero-weight-is-not-live-on-equal-pieces.md`).
    #[test]
    fn a_high_degree_or_wide_weight_rim_holds_its_truth_and_narrows() {
        for (name, c, r, ends, truth) in hard_cases() {
            let (finest, width) = match name {
                n if n.starts_with("degree 7") => (256, 1e-3),
                n if n.starts_with("a quintic") => (1024, 1e-3),
                n if n.starts_with("a middle weight") => (4096, 0.02),
                _ => (64, f64::INFINITY),
            };
            let mut pieces = 16;
            while pieces <= finest {
                let va = term(&c, r, ends, pieces);
                for k in 0..3 {
                    assert!(
                        va[k].is_certified() && va[k].lo() <= truth[k] && truth[k] <= va[k].hi(),
                        "{name}, {pieces} pieces, component {k}: {:?} ∌ {}",
                        va[k],
                        truth[k]
                    );
                }
                if pieces == finest {
                    assert!(
                        va[2].width() < width,
                        "{name}: {:e} wide at {pieces} pieces",
                        va[2].width()
                    );
                }
                pieces *= 4;
            }
        }
    }

    /// **A carrier with two distinct interior knots holds its 40-digit
    /// truth** in every component, read about a reference 2e4 away over
    /// a part of its interval that ends inside a span at each end: the
    /// spans' extraction, their breaks at the knots and at the edge's ends,
    /// and the restriction to each piece all have to land where the knots
    /// are. The truth agrees with a reviewer's independent mpmath reading
    /// to every digit printed.
    #[test]
    fn two_interior_knots_hold_the_40_digit_truth() {
        let c = carrier3(
            &[0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 1.0, 1.0, 1.0, 1.0],
            3,
            &[
                [0.0, 0.0, 0.0],
                [1.0, 2.0, 0.5],
                [2.0, -1.0, 0.0],
                [3.0, 1.0, 1.0],
                [2.5, 2.5, 0.0],
                [1.0, 3.0, -1.0],
            ],
            &[1.0, 2.0, 0.5, 1.0, 1.5, 0.8],
        );
        let truth = [
            -6_941.638_973_648_976_952,
            -5_715.356_377_599_417_599,
            -14_975.945_515_598_630_74,
        ];
        let va = term(&c, [1e4, -2e4, 3e3], (0.1, 0.95), 64);
        for k in 0..3 {
            assert!(
                va[k].is_certified() && va[k].lo() <= truth[k] && truth[k] <= va[k].hi(),
                "component {k}: {:?} ∌ {}",
                va[k],
                truth[k]
            );
        }
    }

    /// Ends that are not exact parameters refuse typed.
    #[test]
    fn inexact_ends_refuse_typed() {
        let c = quarter();
        let r = c.control()[0];
        assert!(matches!(
            rational_edge_q(&c, Interval::from_bounds(0.0, 1e-9), iv(1.0), true, r),
            Err(PropsError::QuadratureUnsupported { .. })
        ));
    }
}
