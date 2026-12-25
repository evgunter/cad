//! **Certified vector area of a rational spline rim** — the plane cap a
//! `Curve3::Nurbs` with varying weights bounds
//! (`a-planar-face-bounded-by-a-rational-spline-rim-has-no-vector-area`, closed by PR 5689).
//!
//! A plane's flux is `anchor·A⃗` and its area `‖A⃗‖`, so the cap needs
//! only each edge's vector-area term `(1/2)∫(P − ref) × P′ dt`. On a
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

use std::sync::Arc;

use geom::NurbsCurve3;
use geom_core::Point3;
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::spline::KnotVector;
use geom_core::spline::pieces::{binomial_at, binomials};

use super::PropsError;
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
    forms: SpanForms<4>,
    /// The reduced radial `G` the span's azimuth reads in place of `B`'s
    /// first two channels, as its own degree is read, on a span a projected
    /// image's end on its chart's singular set reads
    /// ([`RationalEdgeQ::with_radials`]).
    radial: Option<SpanForms<2>>,
}

/// The greatest degree a span is read at as power forms. A power form's
/// terms cancel, so its rounding grows about threefold per degree and no
/// piece count removes it: at this degree it leaves a unit quarter arc's
/// area `2·10⁻¹¹` wide, at 16 `6·10⁻⁹` and at 29 `9·10⁻³`.
const POWER_DEGREE_MAX: usize = 11;

/// The degree each cut piece of a [`SpanForms::Bernstein`] span is as
/// narrow as ([`RationalEdgeQ::cut`]).
const CUT_DEGREE: usize = 7;

/// How `N` of a span's channels are held: its four, `B`'s three and `w`, or
/// its reduced radial's two.
#[derive(Clone, Debug)]
enum SpanForms<const N: usize> {
    /// Each as its power form about the span's centre ([`centred_power`]
    /// of its Bernstein row), carried to a piece by [`piece_form`]: the
    /// cheapest reading of a low degree.
    Power([Vec<Interval>; N]),
    /// Each as the Bernstein rows of its Taylor coefficients on the span
    /// ([`TaylorRows`]), read anywhere in it by a sum of basis values,
    /// whose rounding grows with the degree and not with a power of it.
    /// The interval is the one the rows are over: the span's own, or the
    /// wider one it was cut from ([`SpanForms::part`]).
    Bernstein((f64, f64), Arc<[TaylorRows; N]>),
}

impl<const N: usize> SpanForms<N> {
    /// The channels' Bernstein rows on the span `over`, as their degree is
    /// read.
    fn of(over: (f64, f64), rows: [&[Interval]; N]) -> Self {
        if rows[0].len() <= POWER_DEGREE_MAX + 1 {
            Self::Power(rows.map(centred_power))
        } else {
            Self::Bernstein(over, Arc::new(rows.map(taylor_rows)))
        }
    }

    /// The channels over the part `[p, q]` of the span `[a, b]` they are
    /// held over: power forms carried to it, and Bernstein rows as they
    /// are, which are read anywhere in their own interval.
    fn part(&self, span: (f64, f64), (p, q): (f64, f64)) -> Self {
        match (self, channels_form(self, span, (p, q))) {
            (_, ChannelsForm::Power(form)) => Self::Power(form.value),
            (held, ChannelsForm::Span(..)) => held.clone(),
        }
    }

    /// How far the vector of the first two channels moves from its value at
    /// the middle of the span `[a, b]`, over it, and that value's length,
    /// each number read at its midpoint. Of a power form `Σ dₖ·vᵏ`,
    /// `|v| ≤ ½`, it is at most `Σ_{k≥1} |dₖ|·2⁻ᵏ`; of Bernstein rows the
    /// same sum of the Taylor coefficients at the middle, the last of them
    /// as large as its hull.
    fn moves(&self, (a, b): (f64, f64)) -> (f64, f64) {
        // The planar size of each order's coefficient, and half the span in
        // the variable they are in.
        let (sizes, half): (Vec<f64>, f64) = match self {
            Self::Power(forms) => {
                let size = |k: usize| {
                    let mid = |c: usize| super::bracket::mid(forms[c][k]);
                    libm::hypot(mid(0), mid(1))
                };
                ((0..forms[0].len()).map(size).collect(), 0.5)
            }
            Self::Bernstein((c, d), rows) => {
                let at = row_powers(pt((geom::bracket_mid((a, b)) - c) / (d - c)), &rows[0]);
                let size = |k: usize| {
                    let [x, y] = [&rows[0], &rows[1]].map(|row| {
                        if k == ORDER {
                            row.hulls[k].mag()
                        } else {
                            super::bracket::mid(row.at(k, &at))
                        }
                    });
                    libm::hypot(x, y)
                };
                ((0..=ORDER).map(size).collect(), 0.5 * (b - a) / (d - c))
            }
        };
        let (moved, _) = sizes[1..].iter().fold((0.0, half), |(sum, scale), size| {
            (sum + size * scale, scale * half)
        });
        (moved, sizes[0])
    }
}

/// A polynomial's Taylor coefficients of order `0..=ORDER` as functions of
/// where they are taken: each its Bernstein row on the span, held for
/// [`span_jets`].
#[derive(Clone, Debug)]
struct TaylorRows {
    /// Order `k`'s row `c`, each entry times its basis binomial
    /// `C(p − k, i)`; empty past the polynomial's degree, where the
    /// coefficient is zero.
    terms: [Vec<Interval>; ORDER + 1],
    /// Order `k`'s hull, which holds that coefficient everywhere on the
    /// span.
    hulls: [Interval; ORDER + 1],
}

impl TaylorRows {
    /// Order `k`'s coefficient at the `s` whose [`row_powers`] are given:
    /// its row's sum `Σ cᵢ·sⁱ·(1 − s)ⁿ⁻ⁱ`.
    fn at(&self, k: usize, (up, down): &(Vec<Interval>, Vec<Interval>)) -> Interval {
        let row = &self.terms[k];
        row.iter()
            .enumerate()
            .fold(Interval::zero(), |sum, (i, &c)| {
                sum + c * up[i] * down[row.len() - 1 - i]
            })
    }
}

/// The powers of `s` and of `1 − s` that a row's sums at `s` read
/// ([`TaylorRows::at`]).
fn row_powers(s: Interval, row: &TaylorRows) -> (Vec<Interval>, Vec<Interval>) {
    let p = row.terms[0].len() - 1;
    (powers(s, p), powers(Interval::one() - s, p))
}

/// [`TaylorRows`] of a Bernstein row of degree `p` on `[0, 1]`: order `k`
/// is `f⁽ᵏ⁾/k!`, of row `C(p, k)·Δᵏb`, a degree-`p − k` row.
fn taylor_rows(row: &[Interval]) -> TaylorRows {
    let p = row.len() - 1;
    let mut difference = row.to_vec();
    let mut hulls = [Interval::zero(); ORDER + 1];
    let terms = core::array::from_fn(|k| {
        if k > p {
            return Vec::new();
        }
        if k > 0 {
            difference = difference.windows(2).map(|w| w[1] - w[0]).collect();
        }
        let scale: Interval = binomial_at(p, k);
        let coefficients = difference.iter().map(|&x| x * scale);
        hulls[k] = coefficients
            .clone()
            .reduce(Interval::hull)
            .unwrap_or_else(Interval::zero);
        coefficients
            .zip(binomials::<Interval>(p - k))
            .map(|(c, n)| c * n)
            .collect()
    });
    TaylorRows { terms, hulls }
}

/// `x⁰ ..= xⁿ`.
fn powers(x: Interval, n: usize) -> Vec<Interval> {
    core::iter::successors(Some(Interval::one()), |&y| Some(y * x))
        .take(n + 1)
        .collect()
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

    /// The edge with its azimuth read off `radial` where it answers: per
    /// span `[a, b]`, the Bernstein rows over it of a polynomial `G` whose
    /// direction is the image's azimuth there, as a projected net's end
    /// span on its chart's singular set reads it.
    pub(super) fn with_radials(
        mut self,
        radial: impl Fn((f64, f64)) -> Option<[Vec<Interval>; 2]>,
    ) -> Self {
        for span in &mut self.spans {
            let over = (span.a, span.b);
            span.radial =
                radial(over).map(|rows| SpanForms::of(over, rows.each_ref().map(|r| &r[..])));
        }
        self
    }

    /// The edge, where it comes by the chart's axis, with its spans cut in
    /// halves until none moves past [`HALVED_TO`] of its distance from the
    /// axis ([`moves_past`]), or [`AXIS_HALVINGS`] deep. An edge comes by
    /// the axis where one of its spans moves past [`BY_THE_AXIS`] of that
    /// distance, or ends on the axis and reads a reduced radial, whose
    /// length is then the distance.
    ///
    /// The rule reads a span in equal pieces, and the azimuth's rate and
    /// its derivatives divide by powers of that distance. A span that runs
    /// from `ρ` off the axis out to `L` would need `L/ρ` equal pieces, and
    /// needs only about `log₂(L/ρ)` halves. Every span of the edge is asked,
    /// since on a net of short spans those that turn most lie between the
    /// two shares. Any cut tiles the interval, so this is a schedule and
    /// guards no soundness; an edge clear of the axis is not touched.
    pub(super) fn graded_off_the_axis(mut self) -> Self {
        if !(self.spans.iter()).any(|s| s.radial.is_some() || moves_past(s, BY_THE_AXIS)) {
            return self;
        }
        let mut spans = Vec::with_capacity(self.spans.len());
        for span in self.spans {
            // The halves still to read, the one nearest the start last.
            let mut rest = vec![(span, 0)];
            while let Some((s, depth)) = rest.pop() {
                let mid = geom::bracket_mid((s.a, s.b));
                if depth == AXIS_HALVINGS || !(s.a < mid && mid < s.b) || !moves_past(&s, HALVED_TO)
                {
                    spans.push(s);
                    continue;
                }
                let part = |p: f64, q: f64| RationalSpanQ {
                    a: p,
                    b: q,
                    forms: s.forms.part((s.a, s.b), (p, q)),
                    radial: s.radial.as_ref().map(|g| g.part((s.a, s.b), (p, q))),
                };
                let (near, far) = (part(s.a, mid), part(mid, s.b));
                rest.push((far, depth + 1));
                rest.push((near, depth + 1));
            }
        }
        self.spans = spans;
        self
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

/// How many times [`RationalEdgeQ::graded_off_the_axis`] halves a span.
///
/// **Part of the construction, and no cap** (`docs/DESIGN.md` `[failure]`):
/// a part this deep is read as it stands, by the round's pieces.
const AXIS_HALVINGS: u32 = 40;

/// The share of its distance from the axis a span moves by for its edge to
/// come by the axis. A choice: an edge each of whose spans turns through
/// less than about half a radian is never cut.
const BY_THE_AXIS: f64 = 0.5;

/// The share the spans of an edge by the axis are cut down to: the rule's
/// remainder over a part falls as this share's fifth power. A choice, at
/// which a disc missing the pole by `10⁻³` or `10⁻⁴` reads its area at
/// round 0 to a few thousandths of itself
/// (`swap_rows::sphere::a_disc_by_the_pole_reads_its_area_closely_at_round_0`).
const HALVED_TO: f64 = 0.125;

/// Whether the vector a span's azimuth is the direction of, its reduced
/// radial or else its planar numerator, moves over the span by more than
/// `share` of its length at the span's middle ([`SpanForms::moves`]).
fn moves_past(span: &RationalSpanQ, share: f64) -> bool {
    let over = (span.a, span.b);
    let (moved, length) = match &span.radial {
        Some(g) => g.moves(over),
        None => span.forms.moves(over),
    };
    moved > share * length
}

/// A Bernstein row on `[0, 1]` as the power form about `½`:
/// `Σ dⱼ vʲ` with `v = u − ½`, in interval arithmetic. First the power
/// form about `0`, `cₖ = C(p, k)·Σᵢ (−1)^(k−i)·C(k, i)·bᵢ`, then the shift
/// `dⱼ = Σ_{k≥j} C(k, j)·2^(j−k)·cₖ`, every factor exact or
/// the enclosure of its integer ([`binomial_at`]).
fn centred_power(row: &[Interval]) -> Vec<Interval> {
    let p = row.len() - 1;
    let c: Vec<Interval> = (0..=p)
        .map(|k| {
            let sum = (0..=k).fold(Interval::zero(), |acc, i| {
                let sign = if (k - i) % 2 == 0 { 1.0 } else { -1.0 };
                acc + row[i] * (pt(sign) * binomial_at(k, i))
            });
            sum * binomial_at(p, k)
        })
        .collect();
    (0..=p)
        .map(|j| {
            (j..=p).fold(Interval::zero(), |acc, k| {
                #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
                let half = 0.5f64.powi((k - j) as i32);
                acc + c[k] * (binomial_at::<Interval>(k, j) * pt(half))
            })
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
            .zip(curve.weights())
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
    let mut spans = Vec::new();
    for j in 0..breaks.len() - 1 {
        let (a, b) = (breaks[j], breaks[j + 1]);
        if a < t0 || b > t1 || a >= b {
            continue;
        }
        let rows: [&[Interval]; 4] = core::array::from_fn(|c| &decomposed[c].spans()[j][..]);
        if rows.iter().copied().flatten().any(|x| !x.is_certified()) {
            return Err(refused);
        }
        spans.push(RationalSpanQ {
            a,
            b,
            forms: SpanForms::of((a, b), rows),
            radial: None,
        });
    }
    Ok(RationalEdgeQ {
        spans,
        degree,
        forward,
    })
}

/// What one piece `[p, q]` of a span reads: its four channels, and its
/// reduced radial's two where it holds one.
struct PieceForm<'e> {
    forms: ChannelsForm<'e, 4>,
    radial: Option<ChannelsForm<'e, 2>>,
}

/// What one piece reads of `N` channels.
enum ChannelsForm<'e, const N: usize> {
    /// The span's power forms carried to the piece.
    Power(PiecePower<N>),
    /// The channels' own Bernstein rows, which a piece reads where it lies:
    /// the start `c` of the interval `[c, d]` they are over, `1/(d − c)` and
    /// the rows.
    Span(Interval, Interval, &'e [TaylorRows; N]),
}

/// Channels and their `d/dv` as power forms about the piece's centre, in
/// `v = (t − p)/(q − p) − ½`, and `1/(q − p)`.
struct PiecePower<const N: usize> {
    p: f64,
    inv_len: Interval,
    value: [Vec<Interval>; N],
    slope: [Vec<Interval>; N],
}

/// The piece `[p, q]` of a span ([`channels_form`]).
fn piece_form(span: &RationalSpanQ, p: f64, q: f64) -> PieceForm<'_> {
    let over = (span.a, span.b);
    PieceForm {
        forms: channels_form(&span.forms, over, (p, q)),
        radial: (span.radial.as_ref()).map(|g| channels_form(g, over, (p, q))),
    }
}

/// Channels held over the span `[a, b]`, on the piece `[p, q]`. Centred
/// forms are carried to it: in the span's own `s = (t − a)/(b − a)`, the
/// piece is `s = ½ + δ + h·v` with `δ = (s₀ + s₁)/2 − ½` and `h = s₁ − s₀`,
/// so each form `Σ dₖ (s − ½)ᵏ` becomes `Σ eⱼ vʲ`,
/// `eⱼ = hʲ·Σ_{k≥j} C(k, j)·δ^(k−j)·dₖ` (the Taylor shift by `δ`, then the
/// scale by `h`). `δ` and `h` are enclosed, so each `eⱼ` encloses the exact
/// one.
fn channels_form<const N: usize>(
    held: &SpanForms<N>,
    (a, b): (f64, f64),
    (p, q): (f64, f64),
) -> ChannelsForm<'_, N> {
    let forms = match held {
        SpanForms::Power(forms) => forms,
        SpanForms::Bernstein((c, d), rows) => {
            return ChannelsForm::Span(pt(*c), Interval::one() / (pt(*d) - pt(*c)), rows);
        }
    };
    let (a, len) = (pt(a), pt(b) - pt(a));
    let (s0, s1) = ((pt(p) - a) / len, (pt(q) - a) / len);
    let delta = geom::mid_param(s0, s1) - pt(0.5);
    let h = s1 - s0;
    // `δᵏ`, shared by the channels, each as long as the degree's.
    let n = forms[0].len();
    let powers = powers(delta, n - 1);
    let local = |d: &Vec<Interval>| -> Vec<Interval> {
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
    let value = forms.each_ref().map(local);
    ChannelsForm::Power(PiecePower {
        p,
        inv_len: Interval::one() / (pt(q) - pt(p)),
        slope: value.each_ref().map(|form| slope_form(form)),
        value,
    })
}

/// The jets of `B`, `dB/dt`, `w` and `dw/dt` on a piece, and of the vector
/// its azimuth is the direction of, at the enclosure `t` of the rule's node
/// or of the whole piece, carried to `K` coefficients.
fn piece_jets<const K: usize>(f: &PieceForm<'_>, t: Interval) -> RationalJets<K> {
    let [x, y, z, w] = channel_jets(&f.forms, t);
    let [gx, gy] = match &f.radial {
        Some(g) => channel_jets(g, t),
        None => [x, y],
    };
    RationalJets {
        b: [x.0, y.0, z.0],
        db: [x.1, y.1, z.1],
        w: w.0,
        dw: w.1,
        radial: [[gx.0, gy.0], [gx.1, gy.1]],
    }
}

/// Each channel's jet and its derivative's on a piece, in `t`.
fn channel_jets<const N: usize, const K: usize>(
    f: &ChannelsForm<'_, N>,
    t: Interval,
) -> [(Jet<K>, Jet<K>); N] {
    let f = match f {
        ChannelsForm::Power(f) => f,
        ChannelsForm::Span(a, inv_len, rows) => return span_jets(rows, (*a, *inv_len), t),
    };
    // `v = (t − p)/(q − p) − ½`, enclosed: the centre the forms are
    // about, whatever `f64` the rule's node rounds to.
    let v = [(t - pt(f.p)) * f.inv_len - pt(0.5), f.inv_len];
    // `dB/dt = dB/dv · dv/dt`.
    core::array::from_fn(|c| {
        (
            horner(&f.value[c], v),
            horner(&f.slope[c], v).scale(f.inv_len),
        )
    })
}

/// [`channel_jets`] off the channels' own rows ([`SpanForms::Bernstein`]),
/// `a` the start of the interval they are over and `inv_len` its
/// `1/(b − a)`, in its own `s = (t − a)/(b − a)`. At the middle of `t` each
/// coefficient is its row's sum ([`TaylorRows::at`]). Over the whole of `t`
/// each is in its row's hull, and each but the last is its value at the
/// middle plus its slope times the reach:
/// `(f⁽ᵏ⁾/k!)′ = (k + 1)·f⁽ᵏ⁺¹⁾/(k + 1)!`, by the mean value theorem. In `t`
/// the coefficient of order `k` is over `(b − a)ᵏ`, and the derivative's is
/// `k + 1` times the next one up.
fn span_jets<const N: usize, const K: usize>(
    rows: &[TaylorRows; N],
    (a, inv_len): (Interval, Interval),
    t: Interval,
) -> [(Jet<K>, Jet<K>); N] {
    const { assert!(K <= ORDER) }
    let s = (t - a) * inv_len;
    let mid = pt(super::bracket::mid(s));
    let reach = s - mid;
    let at_mid = row_powers(mid, &rows[0]);
    rows.each_ref().map(|channel| {
        let mut at = channel.hulls;
        for k in (0..ORDER).rev() {
            #[allow(clippy::cast_precision_loss)]
            let slope = at[k + 1] * pt((k + 1) as f64);
            at[k] = at[k].meet_sound(channel.at(k, &at_mid) + slope * reach);
        }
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
    })
}

/// A rational carrier's homogeneous point on a piece as jets: the
/// numerator `B`, its derivative, the weight `w` and its derivative, and
/// the planar vector the azimuth is the direction of, with its derivative:
/// `B`'s first two channels, or the span's own `G`
/// ([`RationalEdgeQ::with_radials`]).
pub(super) struct RationalJets<const K: usize = ORDER> {
    pub(super) b: [Jet<K>; 3],
    pub(super) db: [Jet<K>; 3],
    pub(super) w: Jet<K>,
    pub(super) dw: Jet<K>,
    pub(super) radial: [[Jet<K>; 2]; 2],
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
        NurbsCurve3::new(
            geom_core::spline::Knots::from(KnotVector::clamped(knots, degree).unwrap())
                .fixture_at(geom_core::Real::from_f64),
            pts.iter()
                .map(|p| Point3::new(iv(p[0]), iv(p[1]), iv(0.0)))
                .collect(),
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
                    forms: SpanForms::of((0.0, 1.0), rows.each_ref().map(|row| &row[..])),
                    radial: None,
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
            let rows = [&held, &held, &held, &held].map(|r| taylor_rows(r));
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
                let [.., (w, dw)] = span_jets::<4, ORDER>(&rows, (iv(0.0), iv(0.5)), t);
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
                        holds(w.0[k], &exact(k, m), "the row's");
                        let next = exact(k + 1, m).mul(&Q::whole((k + 1).into()));
                        holds(dw.0[k], &next, "the derivative's");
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
