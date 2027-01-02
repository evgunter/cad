//! The analysis lane (ERROR-DESIGN E1): the ONE place a
//! [`Distribution`] is read.
//!
//! **The boundary sentence.** The kernel and geometry lanes never see
//! a probability, and no `Real` instantiation carries one. Everything
//! below this module — expression evaluation, the interval channel,
//! the naming and resolve layers — works on the document's nominal
//! values and on boxes. This module projects a distribution to the
//! consumables that live ABOVE that line: the **analyzed box** for
//! interval and driver work, and **mass** for pricing leaves and tail
//! in reports. Nothing here persists; every value is derived.
//!
//! **Independence** (PL6 / E2): one distribution per parameter, and
//! the joint law is the PRODUCT of the marginals. Two slots driven by
//! the same parameter name share one marginal and comove exactly;
//! distinct names are independent; a derived expression comoves
//! through evaluation and carries no distribution of its own. Joint
//! forms are foreclosed in v1 (E11.2).
//!
//! **Distributions are opt-in, and the analysis varies exactly what
//! the user declared variable.** A continuous parameter with NO
//! distribution is FIXED: it is no axis at all (VARIABLES-DESIGN VR8,
//! [`is_axis`]) but a constant of every lane, read at its nominal.
//! That is a modelling statement, not a fallback — nothing here
//! guesses a spread for a parameter whose author did not state one.
//! `Count` parameters are structural and are not box axes either (E0's
//! term hygiene).
//!
//! **The analyzed box is the analysis's knob, not the distribution's
//! property** (E2). A [`Normal`](Distribution::Normal) has unbounded
//! support; the box is the symmetric quantile interval for
//! [`AnalysisPolicy::quantile_mass`], and the mass outside it is
//! reported by [`tail_mass`] rather than dropped. Moving the knob
//! moves mass between the analyzed and tail columns; it never moves
//! truth.
//!
//! **No ε here.** The bisection below is reporting-lane `f64`
//! arithmetic: it decides no geometric predicate, funnels nothing,
//! and consults no tolerance. Its convergence error only shifts mass
//! between the analyzed and the tail column.
//!
//! **One standard normal, two spellings, no subtraction of ones.**
//! Every normal quantity here — the mass inside an interval, the mass
//! outside it, and the `z` the quantile box is drawn at — goes through
//! [`std_normal_mass`] and [`std_normal_exterior`], which are written
//! so that neither ever forms `1 - x` for a small `x`: the exterior is
//! the SUM of two `erfc` half-lines and the interior differences
//! `erfc` (not `erf`) whenever the interval lies to one side of the
//! mean. That is what makes "reported, never dropped" true in the deep
//! tail, where `1 - 0.5·(erf(hi) - erf(lo))` cancels to a bit-exact
//! zero over mass that is really there. The box door and the tail
//! column consult the SAME pair, so the analyzed interval always holds
//! exactly the mass the tail complements.

use crate::say;
use crate::sentence;
use std::collections::BTreeMap;

use crate::distribution::Distribution;
use crate::doc::{Doc, FreeVar};
use crate::expr::Dimension;
use crate::spoken::SpokenVar;
use crate::var::VarId;

/// The ±3σ convention: the default share of a parameter's mass the
/// analyzed box is asked to cover, per parameter.
///
/// A recorded policy dial (E2), not a constant of nature — a request
/// may name any mass in `(0, 1)`.
pub const DEFAULT_QUANTILE_MASS: f64 = 0.9973;

/// How a run chooses its analyzed box: request configuration, never a
/// global (E2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnalysisPolicy {
    quantile_mass: f64,
}

/// A policy that cannot be honoured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnalysisPolicyError {
    /// `quantile_mass` is not a finite number strictly inside
    /// `(0, 1)`: mass 1 asks for an infinite box, mass 0 for an empty
    /// one, and neither is a box.
    QuantileMassOutOfRange {
        /// The requested mass.
        mass: f64,
    },
}

impl core::fmt::Display for AnalysisPolicyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::QuantileMassOutOfRange { mass } => write!(
                f,
                "analysis quantile mass must be finite and strictly inside (0, 1), got {mass}"
            ),
        }
    }
}

impl Default for AnalysisPolicy {
    fn default() -> Self {
        Self {
            quantile_mass: DEFAULT_QUANTILE_MASS,
        }
    }
}

impl AnalysisPolicy {
    /// A policy asking the box to cover `quantile_mass` of each
    /// unbounded parameter's mass.
    pub fn new(quantile_mass: f64) -> Result<Self, AnalysisPolicyError> {
        if !(quantile_mass.is_finite() && quantile_mass > 0.0 && quantile_mass < 1.0) {
            return Err(AnalysisPolicyError::QuantileMassOutOfRange {
                mass: quantile_mass,
            });
        }
        Ok(Self { quantile_mass })
    }

    /// The requested per-parameter mass.
    pub fn quantile_mass(&self) -> f64 {
        self.quantile_mass
    }
}

/// An offset interval around a parameter's nominal, in the
/// parameter's own dimension. `lo <= 0 <= hi` always.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffsetInterval {
    /// Lower offset (`<= 0`).
    pub lo: f64,
    /// Upper offset (`>= 0`).
    pub hi: f64,
}

impl OffsetInterval {
    /// The width-zero interval at the nominal — a FIXED parameter.
    pub const FIXED: Self = Self { lo: 0.0, hi: 0.0 };

    /// Whether this axis is fixed (width zero at the nominal).
    pub fn is_fixed(&self) -> bool {
        self.lo == 0.0 && self.hi == 0.0
    }

    /// `hi - lo`.
    pub fn width(&self) -> f64 {
        self.hi - self.lo
    }

    /// The overlap with `other`, or `None` when they do not meet.
    /// Not itself an [`OffsetInterval`]: an intersection need not
    /// contain the nominal.
    fn overlap(&self, other: &Self) -> Option<(f64, f64)> {
        let lo = self.lo.max(other.lo);
        let hi = self.hi.min(other.hi);
        (lo <= hi).then_some((lo, hi))
    }
}

/// One axis of the analyzed box: the parameter's nominal, the offset
/// interval the analysis varies it over, and the distribution that
/// interval came from (`None` = a fixed parameter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnalyzedParam {
    /// The parameter's declared dimension.
    pub dim: Dimension,
    /// The document's nominal value — the single source of truth for
    /// the `f64` build (E2).
    pub nominal: f64,
    /// The analyzed offsets around `nominal`.
    pub offsets: OffsetInterval,
    /// The parameter's distribution, if it declared one.
    pub distribution: Option<Distribution>,
}

impl AnalyzedParam {
    /// The analyzed interval in absolute parameter values.
    pub fn absolute(&self) -> (f64, f64) {
        (
            self.nominal + self.offsets.lo,
            self.nominal + self.offsets.hi,
        )
    }
}

/// The analyzed box: one axis per TOLERANCED variable ([`is_axis`]),
/// in id order (VR8: the axes are keyed by identity, so a rename moves
/// none). Derived, never stored.
///
/// Equality is the axes' alone: the spoken forms beside them are how a
/// refusal names a variable, and a rename — which moves no axis — must
/// move no equality either.
#[derive(Debug, Clone, Default)]
pub struct AnalyzedBox {
    params: BTreeMap<VarId, AnalyzedParam>,
    /// The axes in the document's DECLARATION order
    /// ([`crate::Doc::free_vars`], id order): the order they are listed,
    /// drawn and tie-broken in.
    order: Vec<VarId>,
    /// Each axis's variable as the document it was taken of speaks it,
    /// for the refusals that name one. Not part of the box's identity.
    spoken: BTreeMap<VarId, SpokenVar>,
}

impl PartialEq for AnalyzedBox {
    fn eq(&self, other: &Self) -> bool {
        // Exhaustive, so a field added to the box must say whether it
        // is identity; the spoken forms are not.
        let Self {
            params,
            order,
            spoken: _,
        } = self;
        *params == other.params && *order == other.order
    }
}

impl AnalyzedBox {
    /// The axes, by variable.
    pub fn params(&self) -> &BTreeMap<VarId, AnalyzedParam> {
        &self.params
    }

    /// One axis.
    pub fn get(&self, var: VarId) -> Option<&AnalyzedParam> {
        self.params.get(&var)
    }

    /// The axis whose variable the document it was taken of names
    /// `name`, if any: [`crate::Doc::var_named`] over the box's axes.
    pub fn var_named(&self, name: &str) -> Option<VarId> {
        self.spoken.iter().find_map(|(&id, spoken)| {
            spoken
                .name()
                .is_some_and(|held| held.as_str() == name)
                .then_some(id)
        })
    }

    /// The axis `var` as the document it was taken of speaks it.
    pub fn spoken(&self, var: VarId) -> SpokenVar {
        self.spoken
            .get(&var)
            .cloned()
            .unwrap_or_else(|| SpokenVar::new(var, None))
    }

    /// The axes in declaration order.
    pub fn order(&self) -> &[VarId] {
        &self.order
    }

    /// Every axis, in declaration order.
    pub fn in_order(&self) -> impl Iterator<Item = (VarId, &AnalyzedParam)> {
        self.order
            .iter()
            .filter_map(|&id| Some((id, self.params.get(&id)?)))
    }

    /// The axes that actually vary — the box's non-degenerate
    /// dimensions — in declaration order.
    pub fn varying(&self) -> impl Iterator<Item = (VarId, &AnalyzedParam)> {
        self.in_order().filter(|(_, p)| !p.offsets.is_fixed())
    }

    /// The tail mass of ONE named axis: what this box's own interval
    /// for `name` leaves outside. `None` if the document has no such
    /// continuous parameter.
    ///
    /// The reason this exists beside the free [`tail_mass`]: that door
    /// takes a name, a distribution and an interval as three loose
    /// arguments, and nothing stops a caller pairing one parameter's
    /// distribution with another's box — a mistake that produces a
    /// plausible number rather than a refusal. Here the three come
    /// from one axis of one box, so they cannot disagree. The free
    /// doors stay, because a driver pricing a leaf is asking about an
    /// interval that is deliberately NOT the analyzed one.
    ///
    /// A parameter with no tolerance is no axis of the box
    /// [`analyzed_box`] derives (VR8), so this answers `None` for it.
    /// `analyzed_box` builds no axis without a distribution; the `0.0`
    /// arm answers a box assembled otherwise, whose distribution-less
    /// axis is FIXED — nothing was declared to vary, so no tail is left
    /// out.
    pub fn axis_tail_mass(&self, var: VarId) -> Option<Result<f64, MeasureUnavailable>> {
        let axis = self.params.get(&var)?;
        Some(match axis.distribution {
            Some(dist) => tail_mass(&self.spoken(var), &dist, &axis.offsets),
            None => Ok(0.0),
        })
    }

    /// The standard deviation of ONE named axis under the axis's own
    /// distribution — the same pairing guarantee
    /// [`Self::axis_tail_mass`] gives, for the E5 RSS column. `None` if
    /// the document has no such continuous parameter.
    ///
    /// A parameter with no tolerance is no axis of the box
    /// [`analyzed_box`] derives (VR8), and `analyzed_box` builds no axis
    /// without a distribution. The `0.0` arm answers a box assembled
    /// otherwise, whose distribution-less axis is FIXED — a point mass
    /// at its nominal that spreads nothing, so it adds no RSS term.
    pub fn axis_std_deviation(&self, var: VarId) -> Option<Result<f64, MeasureUnavailable>> {
        let axis = self.params.get(&var)?;
        Some(match axis.distribution {
            Some(dist) => std_deviation(&self.spoken(var), &dist),
            None => Ok(0.0),
        })
    }

    /// The mass ONE named axis puts inside `sub`, with the axis's own
    /// distribution — the same pairing guarantee
    /// [`Self::axis_tail_mass`] gives, for the leaf-pricing door.
    /// `None` if the document has no such continuous parameter.
    ///
    /// A parameter with no tolerance is no axis of the box
    /// [`analyzed_box`] derives (VR8). An axis built with no
    /// distribution is a point mass at its nominal, so it answers `1.0`
    /// for any `sub` containing offset zero and `0.0` otherwise.
    pub fn axis_box_mass(
        &self,
        var: VarId,
        sub: (f64, f64),
    ) -> Option<Result<f64, MeasureUnavailable>> {
        let axis = self.params.get(&var)?;
        Some(match axis.distribution {
            Some(dist) => box_mass(&self.spoken(var), &dist, sub),
            None => Ok(if sub.0 <= 0.0 && 0.0 <= sub.1 {
                1.0
            } else {
                0.0
            }),
        })
    }
}

/// **Whether a free variable is an analysis axis** (VR8): a continuous
/// variable that carries a tolerance — a band or a distribution. A
/// variable with none is a constant in every analysis lane: the box,
/// the dual seeds of a stackup, the symbolic lane, Monte Carlo and the
/// stackup's entries all read it at its nominal. Named or anonymous
/// alike: what makes a variable vary is its tolerance, not its name.
/// A query that names a variable itself ([`var_env_over`]'s box, a
/// [`seed_env`] seed, `range`) widens it whatever it carries.
pub fn is_axis(free: &FreeVar) -> bool {
    matches!(
        free,
        FreeVar::Continuous {
            distribution: Some(_),
            ..
        }
    )
}

/// The analyzed box of a document under a policy (E1's first
/// consumable).
///
/// Per axis ([`is_axis`]): the bounded support for
/// [`Band`](Distribution::Band),
/// [`Uniform`](Distribution::Uniform) and
/// [`TruncatedNormal`](Distribution::TruncatedNormal); the symmetric
/// quantile interval `±z·sigma` for [`Normal`](Distribution::Normal).
/// A variable with no tolerance is no axis, and neither is a `Count`
/// parameter: both are constants of the analysis.
pub fn analyzed_box<P>(doc: &Doc<P>, policy: &AnalysisPolicy) -> AnalyzedBox {
    let z = quantile_z(policy.quantile_mass());
    let params: BTreeMap<VarId, AnalyzedParam> = doc
        .free_vars()
        .filter(|(_, p)| is_axis(p))
        .filter_map(|(id, p)| match *p {
            FreeVar::Continuous {
                dim,
                value,
                // Presentation metadata: it enters no evaluation, no
                // key and no predicate, so it enters no analysis either.
                display_unit: _,
                distribution,
            } => {
                let offsets = match distribution {
                    // Not reached: `is_axis` admitted only a toleranced
                    // variable. Kept total rather than asserted.
                    None => OffsetInterval::FIXED,
                    // The bounded forms ARE their own analyzed
                    // interval: the box is the support, and no mass
                    // escapes it.
                    Some(
                        Distribution::Band { lo, hi }
                        | Distribution::Uniform { lo, hi }
                        | Distribution::TruncatedNormal { lo, hi, .. },
                    ) => OffsetInterval { lo, hi },
                    // The one unbounded form: the box is the
                    // analysis's choice, and the mass it leaves out is
                    // `tail_mass`'s to report.
                    Some(Distribution::Normal { sigma }) => OffsetInterval {
                        lo: -z * sigma,
                        hi: z * sigma,
                    },
                };
                Some((
                    id,
                    AnalyzedParam {
                        dim,
                        nominal: value,
                        offsets,
                        distribution,
                    },
                ))
            }
            FreeVar::Count { .. } => None,
        })
        .collect();
    let spoken = params.keys().map(|&id| (id, doc.spoken_var(id))).collect();
    let order = doc
        .free_vars()
        .map(|(id, _)| id)
        .filter(|id| params.contains_key(id))
        .collect();
    AnalyzedBox {
        params,
        order,
        spoken,
    }
}

/// **A scalar that can carry a parameter-box axis** — the door INTO the
/// lane, as [`geom_core::Bounds`] is the door out.
///
/// [`Self::axis`] answers the value of `Self` an axis over the OFFSET
/// span `[lo, hi]` binds, or why it binds none ([`SpanRefusal`]).
/// Offsets rather than absolute values, because the caller adds the
/// nominal in the scalar's own arithmetic: at an enclosing scalar
/// `nominal + [lo, hi]` rounds OUTWARD and therefore encloses the true
/// span, where a pre-rounded `[nominal + lo, nominal + hi]` computed in
/// `f64` may not.
///
/// What each scalar answers is that scalar's claim (DESIGN
/// `[unrepresentable]`):
///
/// - `f64` and `Probe`: one real, so a span of no width alone;
/// - `Interval`: one real at a point, so a span of no width alone. Over
///   a span of width a value is its expression (ERROR-DESIGN E1, E12),
///   and an interval carries none;
/// - `Sym<T>`: a span of width through the NAMED doors
///   ([`Self::axis_of`]) inside a symbolic session, as a parameter symbol
///   whose value channel is `T`'s enclosure of the span ([`AxisValue`]);
///   with no session installed a span of width is refused
///   ([`SpanRefusal::NeedsSession`]), since nothing would read the
///   expression and every decision would be `T`'s alone; the unnamed door
///   ([`Self::axis`]) has no variable to name the symbol by, so it binds
///   what `T` binds;
/// - `Dual<T>`: what `T` binds, with a zero tangent; so `Dual<Interval>`
///   binds a span of no width alone, since its build of record is an
///   `Interval` evaluation over the same box.
///
/// A refusal ([`SpanRefusal`]) refuses the whole evaluation through
/// [`ParamBoxError::AxisUnbound`] rather than silently evaluating at the
/// nominals. The session refusal guards the binding only: a value bound
/// inside a session and read after it ends is read as `T` alone, which
/// the state with no spelling for a session-less span closes
/// (`work/readreach/a-sym-value-bound-in-a-session-is-read-after-it-as-plain-interval.md`).
pub trait AxisScalar: geom_core::Real {
    /// The value an axis over the offset span `[lo, hi]` binds, or why
    /// this scalar does not bind it.
    ///
    /// # Errors
    ///
    /// [`SpanRefusal`]: the scalar has no value for the span, or needs a
    /// symbolic session for it and none is installed.
    fn axis(lo: f64, hi: f64) -> Result<Self, SpanRefusal>;

    /// The same axis, with the VARIABLE'S IDENTITY in hand — the door
    /// [`var_env_over`] calls (E12).
    ///
    /// The default DELEGATES to [`AxisScalar::axis`] and discards the
    /// id. The one implementor that overrides it is `geom_core::Sym<T>`,
    /// whose whole business is that a parameter occurrence is an
    /// IDENTIFIED symbol rather than an anonymous enclosure — two
    /// occurrences of one variable have to be one indeterminate, and
    /// only the identity can say that they are (VR8: a name is not an
    /// identity, so a rename moves no symbol).
    ///
    /// # Errors
    ///
    /// As [`AxisScalar::axis`].
    fn axis_of(var: VarId, lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        let _ = var;
        Self::axis(lo, hi)
    }

    /// [`AxisScalar::axis_of`] for a variable of the document version
    /// `scope` names ([`symbol_scope`]): a parameter symbol keyed by the
    /// version as well as the variable, since two documents mint the
    /// same ids and two versions of one document share them, so a run
    /// that binds a part's variables beside its own never makes two of
    /// them one symbol.
    /// A scalar that binds identities (`Sym`) overrides this as well as
    /// [`AxisScalar::axis_of`]: the default
    /// drops `scope`, which only an anonymous enclosure may.
    ///
    /// # Errors
    ///
    /// As [`AxisScalar::axis`].
    fn axis_of_in(scope: u64, var: VarId, lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        let _ = scope;
        Self::axis_of(var, lo, hi)
    }

    /// **The value of no width that `symbol` binds**: what is no variable
    /// and is still one thing that two readers share, a length of a table of
    /// threads. Anonymous at a scalar that binds no identities.
    ///
    /// # Errors
    ///
    /// As [`AxisScalar::axis`].
    fn symbol(symbol: geom_core::ParamSymbol) -> Result<Self, SpanRefusal> {
        let _ = symbol;
        Self::axis(0.0, 0.0)
    }

    /// The scalar's TYPE as a refusal states it
    /// ([`ParamBoxError::AxisUnbound`]): `Sym<f64>`,
    /// `Dual<Interval>`. Not [`geom_core::Real::NAME`], which names the
    /// arithmetic family a scalar's operations run in (every `Sym<T>` is
    /// "symbolic"), and so cannot say which `Sym` refused — the one
    /// thing this refusal turns on, since `Sym<Interval>` binds the span
    /// `Sym<f64>` refuses.
    fn scalar_name() -> String;
}

/// **Why an axis door does not bind a span** ([`AxisScalar`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanRefusal {
    /// The scalar has no value for the span: a point scalar (`f64`,
    /// `Probe`, `Interval`, `Dual<Interval>`) over a span of width, or
    /// `Sym<T>` over one `T` has no value for
    /// ([`ParamBoxError::AxisUnbound`]).
    Unrepresentable,
    /// `Sym<T>`'s named doors over a span of width with no symbolic
    /// session installed: the scalar carries the span, but over a width a
    /// value is read through its expression, and only a session reads one
    /// ([`ParamBoxError::AxisUnbound`]).
    NeedsSession,
}

/// **Whether the offset span `[lo, hi]` has width** — by BITS, the one
/// spelling every axis door reads ([`AxisValue`] for `f64`, the pair's
/// named door): `[-0.0, 0.0]` has width, since its two ends were written
/// differently (the conservative direction, argued at `f64`'s door).
fn span_has_width(lo: f64, hi: f64) -> bool {
    lo.to_bits() != hi.to_bits()
}

/// **The value channel an axis's carrier is built in**: the tightest
/// value of `Self` enclosing the offset span `[lo, hi]`, or `None` when
/// this scalar has none.
///
/// It is not a door into the lane: no evaluation binds a parameter
/// through it. The pair's named doors ([`AxisScalar::axis_of`] at
/// `Sym<T>`) build the parameter symbol's value half here, so that what
/// `T` encloses and what `T` may bind as a parameter on its own
/// ([`AxisScalar`]) are two claims:
///
/// - `f64` and `Probe`: one real, so a span of no width alone;
/// - `Interval`: every span, rounded outward: the arithmetic a
///   carrier's value channel is computed in.
pub trait AxisValue: geom_core::Real {
    /// The tightest enclosure of the offset span `[lo, hi]`, or `None`.
    fn span(lo: f64, hi: f64) -> Option<Self>;
}

/// The comparison is by BITS — which is STRICTER than `==` and
/// deliberately so. `-0.0` and `0.0` are the same offset arithmetically,
/// so `[-0.0, 0.0]` is a degenerate span that this door nonetheless
/// refuses. That is the conservative direction: a span whose two ends
/// were written differently is refused rather than quietly accepted,
/// the door is asked once per parameter per evaluation so the
/// strictness costs nothing, and a caller who means "fixed" has
/// [`BoxAxis::Fixed`] to say it with.
impl AxisValue for f64 {
    fn span(lo: f64, hi: f64) -> Option<Self> {
        (!span_has_width(lo, hi)).then_some(lo)
    }
}

impl AxisScalar for f64 {
    fn axis(lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        Self::span(lo, hi).ok_or(SpanRefusal::Unrepresentable)
    }

    fn scalar_name() -> String {
        "f64".to_owned()
    }
}

/// The recording scalar is `f64` with a sink attached (`Decide`
/// delegates and records), so it carries exactly what `f64` carries.
#[cfg(feature = "probe")]
impl AxisValue for geom_core::Probe {
    fn span(lo: f64, hi: f64) -> Option<Self> {
        f64::span(lo, hi).map(geom_core::Probe)
    }
}

#[cfg(feature = "probe")]
impl AxisScalar for geom_core::Probe {
    fn axis(lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        Self::span(lo, hi).ok_or(SpanRefusal::Unrepresentable)
    }

    fn scalar_name() -> String {
        "Probe".to_owned()
    }
}

/// [`geom_core::Interval::from_bounds`], the door it exists for.
impl AxisValue for geom_core::Interval {
    fn span(lo: f64, hi: f64) -> Option<Self> {
        Some(geom_core::Interval::from_bounds(lo, hi))
    }
}

/// One real at a point: a span of no width, by `f64`'s rule.
impl AxisScalar for geom_core::Interval {
    fn axis(lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        f64::span(lo, hi)
            .and_then(|_| Self::span(lo, hi))
            .ok_or(SpanRefusal::Unrepresentable)
    }

    fn scalar_name() -> String {
        "Interval".to_owned()
    }
}

/// **The symbolic tier binds the axis as a SYMBOL** — the one door that
/// introduces an indeterminate ([`AxisScalar::axis_of`]).
///
/// The value channel is the base scalar's own offset enclosure
/// ([`AxisValue`]), so the numbers are the ones the base scalar's
/// arithmetic carries; what is added is that `nominal + offset` is an
/// affine expression in a named symbol rather than an opaque interval,
/// which is the whole of what makes an identity cancel downstream.
///
/// [`AxisScalar::axis`] — the unnamed door — mints no PARAMETER symbol,
/// because without a name there is nothing to key one by: two calls
/// could not be recognised as the same parameter, and calling them one
/// symbol would claim an identity nobody stated. It binds what the base
/// scalar binds ([`AxisScalar`] at `T`) through
/// [`geom_core::Sym::opaque`], which gives each call its OWN
/// indeterminate — so everything built from it decides numerically, and
/// two axes minted this way never cancel against each other. A span of
/// width has no value there: with no symbol it would be an interval
/// with no expression.
///
/// That `opaque` clause is load-bearing and it was got wrong once: while
/// `opaque` handed every untracked value one shared id, two `axis`
/// calls were one unknown, and their difference was the zero polynomial
/// — a symbolic `Zero` on two enclosures that are not equal. Distinct
/// unknowns are the only sound answer here; an unnamed axis is
/// something the tier knows NOTHING about, and "nothing" is not
/// "the same as its neighbour".
impl<T: AxisScalar + AxisValue> AxisScalar for geom_core::Sym<T>
where
    geom_core::Sym<T>: geom_core::Real,
{
    fn axis(lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        T::axis(lo, hi).map(geom_core::Sym::opaque)
    }

    fn axis_of(var: VarId, lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        named_span::<T>(geom_core::ParamSymbol::new(var.0.digest()), lo, hi)
    }

    fn axis_of_in(scope: u64, var: VarId, lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        named_span::<T>(symbol_in(scope, var), lo, hi)
    }

    fn symbol(symbol: geom_core::ParamSymbol) -> Result<Self, SpanRefusal> {
        named_span::<T>(symbol, 0.0, 0.0)
    }

    fn scalar_name() -> String {
        format!("Sym<{}>", T::scalar_name())
    }
}

/// **The pair's named door**: `symbol` over the offset span `[lo, hi]`,
/// its value channel `T`'s enclosure of the span ([`AxisValue`]). A
/// span of no width binds with or without a session, as at `T`; a span
/// of width binds only inside a symbolic session
/// ([`SpanRefusal::NeedsSession`]), because with none installed nothing
/// reads the expression and the run would decide as plain `T` over the
/// box (ERROR-DESIGN E1).
fn named_span<T: AxisValue>(
    symbol: geom_core::ParamSymbol,
    lo: f64,
    hi: f64,
) -> Result<geom_core::Sym<T>, SpanRefusal>
where
    geom_core::Sym<T>: geom_core::Real,
{
    let value = T::span(lo, hi).ok_or(SpanRefusal::Unrepresentable)?;
    if span_has_width(lo, hi) && !geom_core::sym::session_installed() {
        return Err(SpanRefusal::NeedsSession);
    }
    // The bracket goes with the value: it is the one value the
    // symbolic tier reads (the decision read, `geom_core::sym`).
    Ok(geom_core::Sym::param_over(symbol, value, lo, hi))
}

/// **A dual carries what `T` carries** ([`AxisScalar`] at `T`), with a
/// ZERO tangent in every slot: a box axis is an enclosure, not a seed.
/// Seeding a parameter is a separate act on the same environment and
/// stays that way — a box that silently seeded would make "the
/// derivative with respect to what" a property of the analysis box.
///
/// So `Dual<Interval>` binds a span of no width alone: over a span of
/// width its build of record would be a plain-`Interval` evaluation
/// over that box (DUAL-DESIGN DL3, [`crate::eval::BoundToRecord`]),
/// which `Interval` cannot represent. What a derivative over a box is
/// read at is open
/// (`work/boxwidth/a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters.md`).
impl<T: AxisScalar, D: geom_core::Tangent<T>> AxisScalar for geom_core::Dual<T, D>
where
    geom_core::Dual<T, D>: geom_core::Real,
{
    fn axis(lo: f64, hi: f64) -> Result<Self, SpanRefusal> {
        T::axis(lo, hi).map(geom_core::Dual::still)
    }

    fn scalar_name() -> String {
        format!("Dual<{}>", T::scalar_name())
    }
}

/// **A scalar that can carry a derivative seed** — the [`AxisScalar`]
/// seam's twin (E4): a compile-time, per-scalar capability behind a
/// scalar-free option ([`crate::eval::EvalOptions::seeding`]).
///
/// [`Self::seed`] answers the ALREADY-LIFTED parameter value with a
/// unit tangent attached in the slot asked for — exactly `1.0` there
/// on the seeded parameter's lift, zero in every other slot — or
/// [`Unseedable`]: no tangent channel, or no such slot. Taking the lifted value rather than
/// the raw `f64` is what makes seeding compose with the parameter box:
/// the value channel already carries what the box bound there (at
/// `Dual<Interval>`, a span of no width, the box's point; [`AxisScalar`]
/// for `Dual<T>`), and the seed
/// touches only the tangent channel beside it.
///
/// A tangentless scalar answers [`Unseedable::NoTangent`], and that is the whole
/// content of the trait there: an `f64` (or `Interval`) evaluation
/// asked to seed a parameter is not a degenerate sensitivity pass, it
/// is a different question in the same shape, and the evaluation
/// service refuses it on every node rather than silently evaluating
/// with the seed dropped — [`ParamBoxError::AxisUnbound`]'s
/// posture, on the derivative axis.
pub trait SeedScalar: geom_core::Real {
    /// `lifted` with a unit tangent in `slot`.
    ///
    /// # Errors
    ///
    /// [`Unseedable`]: this scalar has no tangent channel, or no such slot.
    fn seed(lifted: Self, slot: geom_core::TangentSlot) -> Result<Self, Unseedable>;
}

/// Why a scalar cannot seed a slot ([`SeedScalar::seed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unseedable {
    /// The scalar carries no tangent channel.
    NoTangent,
    /// The scalar's tangent has this many slots, and the one asked for
    /// is past them.
    PastTheCount {
        /// How many slots the scalar's tangent has.
        slots: usize,
    },
}

/// A point scalar carries no tangent channel: every seed refuses.
impl SeedScalar for f64 {
    fn seed(_lifted: Self, _slot: geom_core::TangentSlot) -> Result<Self, Unseedable> {
        Err(Unseedable::NoTangent)
    }
}

/// The recording scalar is `f64` with a sink attached; it carries
/// exactly what `f64` carries — no tangent channel.
#[cfg(feature = "probe")]
impl SeedScalar for geom_core::Probe {
    fn seed(_lifted: Self, _slot: geom_core::TangentSlot) -> Result<Self, Unseedable> {
        Err(Unseedable::NoTangent)
    }
}

/// The interval scalar is an enclosure, not a tangent bundle: a box
/// axis is [`AxisScalar`]'s to carry (at `Interval`, a span of no width
/// alone) and a seed is not, and the two stay
/// separate acts on the same environment (the `AxisScalar` dual impl
/// states the same boundary from the other side).
impl SeedScalar for geom_core::Interval {
    fn seed(_lifted: Self, _slot: geom_core::TangentSlot) -> Result<Self, Unseedable> {
        Err(Unseedable::NoTangent)
    }
}

/// The symbolic tier is an expression channel, not a tangent bundle: it
/// carries whatever its base scalar carries, which for every scalar it
/// is instantiated at is no tangent at all.
impl<T: SeedScalar> SeedScalar for geom_core::Sym<T>
where
    geom_core::Sym<T>: geom_core::Real,
{
    fn seed(_lifted: Self, _slot: geom_core::TangentSlot) -> Result<Self, Unseedable> {
        Err(Unseedable::NoTangent)
    }
}

/// A dual is the tangent bundle (DL1): the seed is [`geom_core::Dual::seeded`]
/// over whatever the value channel already carries — the nominal at
/// `Dual64`, what the box bound at `Dual<Interval>` (a span of no width
/// alone; a span of width refuses at the axis door, [`AxisScalar`] for
/// `Dual<T>`).
impl<T: geom_core::Real, D: geom_core::Tangent<T>> SeedScalar for geom_core::Dual<T, D>
where
    geom_core::Dual<T, D>: geom_core::Real,
{
    fn seed(lifted: Self, slot: geom_core::TangentSlot) -> Result<Self, Unseedable> {
        geom_core::Dual::seeded(lifted.value, slot)
            .ok_or(Unseedable::PastTheCount { slots: D::SLOTS })
    }
}

/// **Which parameter each slot of an evaluation's tangent carries** —
/// the E4 seeding ([`crate::eval::EvalOptions::seeding`]): parameters in
/// slot order, each in one slot, the slot its place in the list. Empty —
/// the default — is every build-path evaluation.
///
/// A reader of a derivative asks for a PARAMETER ([`Self::tangent`])
/// and gets its slot's derivative or [`NotCarried`]; no reader has to
/// know a slot index. Nothing in the tree yet splits a request of more
/// parameters than a scalar's slots: a seeding past the count refuses
/// ([`SeedError::SlotUnrepresentable`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Seeding(Vec<VarId>);

impl Seeding {
    /// One parameter, in slot 0: a one-slot pass.
    #[must_use]
    pub fn one(var: VarId) -> Self {
        Self(vec![var])
    }

    /// `params` in slots `0, 1, …` in the order given, or the first
    /// parameter that repeats.
    ///
    /// # Errors
    ///
    /// A parameter given twice: it would carry one derivative in two
    /// slots, which no reader could tell apart.
    pub fn of(params: impl IntoIterator<Item = VarId>) -> Result<Self, VarId> {
        let mut seeded: Vec<VarId> = Vec::new();
        for var in params {
            if seeded.contains(&var) {
                return Err(var);
            }
            seeded.push(var);
        }
        Ok(Self(seeded))
    }

    /// No parameter is seeded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The (slot, parameter) pairs, in slot order.
    pub fn pairs(&self) -> impl Iterator<Item = (geom_core::TangentSlot, VarId)> + '_ {
        self.0
            .iter()
            .enumerate()
            .map(|(i, &var)| (geom_core::TangentSlot(i), var))
    }

    /// The slot `var` is carried in, or [`NotCarried`].
    ///
    /// # Errors
    ///
    /// [`NotCarried`] when this seeding does not seed `var`.
    pub fn slot_of(&self, var: VarId) -> Result<geom_core::TangentSlot, NotCarried> {
        self.0
            .iter()
            .position(|&v| v == var)
            .map(geom_core::TangentSlot)
            .ok_or(NotCarried { var })
    }

    /// The derivative of `x` with respect to `var`: the slot this
    /// seeding carries `var` in, read off `x`'s tangent.
    ///
    /// # Errors
    ///
    /// [`NotCarried`] when this seeding does not seed `var` (or `x`'s
    /// tangent has no such slot, which an evaluation this seeding bound
    /// cannot produce).
    pub fn tangent<T: geom_core::Real, D: geom_core::Tangent<T>>(
        &self,
        x: &geom_core::Dual<T, D>,
        var: VarId,
    ) -> Result<T, NotCarried> {
        x.slot(self.slot_of(var)?).ok_or(NotCarried { var })
    }
}

/// A derivative asked for with respect to a parameter the evaluation
/// did not seed: no slot carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotCarried {
    /// The parameter asked for.
    pub var: VarId,
}

/// A seed that cannot be bound — refused at env construction, before
/// any node runs (the [`ParamBoxError`] posture, on the derivative
/// axis).
#[derive(Debug, Clone, PartialEq)]
pub enum SeedError {
    /// The seed names a variable the document does not hold.
    UnknownVar {
        /// The unmatched variable.
        var: SpokenVar,
    },
    /// The seed names a `Count` variable. Structural parameters are
    /// fixed under any error analysis (E11.3): there is no derivative
    /// axis to seed, and refusing is the typed spelling of that.
    CountVar {
        /// The structural variable.
        var: SpokenVar,
    },
    /// The seed names a variable that is not free: a defined one, whose
    /// derivative is the pushforward of its inputs' (VR3), or an
    /// operation's output (D10). Neither has an axis of its own: seed a
    /// free variable it is a function of.
    SeedOnNonFreeVar {
        /// The variable.
        var: SpokenVar,
    },
    /// The evaluation scalar carries no tangent channel — a seeded
    /// `f64` (or `Interval`) evaluation would be a sensitivity question
    /// with the seed silently dropped, so it refuses instead.
    TangentUnrepresentable {
        /// The variable that was asked for.
        var: SpokenVar,
    },
    /// The seeding puts a variable in a slot past the evaluation
    /// scalar's count: that scalar carries fewer derivatives per number.
    SlotUnrepresentable {
        /// The variable that was asked for.
        var: SpokenVar,
        /// The slot it was asked in, counted from zero.
        slot: usize,
        /// How many slots the scalar has.
        slots: usize,
    },
}

impl crate::Say for SeedError {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        use crate::sentence::Recourse;
        match self {
            Self::UnknownVar { var } => say!(
                f,
                "the seed names ",
                by.var(var),
                format_args!(
                    ", which is not a variable of this document. {}",
                    Recourse("seed a free length, angle or scalar variable the document holds")
                )
            ),
            Self::CountVar { var } => say!(
                f,
                "the seed names ",
                by.var(var),
                format_args!(
                    ", a Count parameter — structural parameters are fixed \
                 under any error analysis and carry no derivative axis. {}",
                    Recourse("seed a length, angle or scalar parameter")
                )
            ),
            Self::SeedOnNonFreeVar { var } => say!(
                f,
                "the seed names ",
                by.var(var),
                sentence!(
                    ", which is not a free variable and so is no axis of its \
                 own: a defined variable's derivative is its inputs' pushforward, and an \
                 operation's output is a value its operation gives. ",
                    Recourse(sentence!(
                        "seed a free variable ",
                        by.var(var),
                        " is a function of"
                    ))
                )
            ),
            Self::TangentUnrepresentable { var } => say!(
                f,
                "parameter ",
                by.var(var),
                format_args!(
                    " is seeded and this evaluation scalar carries no tangent \
                 channel. {}",
                    Recourse("evaluate at a dual scalar, or drop the seed")
                )
            ),
            Self::SlotUnrepresentable { var, slot, slots } => say!(
                f,
                "parameter ",
                by.var(var),
                format_args!(
                    " is parameter {} of the seeding and this evaluation scalar \
                 carries {slots} derivatives per number. {}",
                    slot + 1,
                    Recourse("seed at most as many parameters as the scalar carries slots")
                )
            ),
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for SeedError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// Attaches the E4 seeding to an already-built parameter environment:
/// each seeded parameter's lift gains a unit tangent in its slot; every
/// other binding — unseeded parameters and, through `T::from_f64`,
/// every literal — keeps a zero tangent by construction.
///
/// The environment is whichever door built it ([`crate::Doc::var_env`]
/// or [`var_env_over`]), so seeding composes with the parameter box by
/// doing nothing besides the tangent writes. A [`Seeding`] seeds each
/// parameter in one slot and each slot with one parameter, so no
/// binding is seeded twice.
///
/// # Errors
///
/// [`SeedError`] for the first pair, in slot order, that cannot bind:
/// checked against the DOCUMENT first so an unknown or structural name
/// refuses identically at every scalar, and the per-scalar capability
/// refusals (no tangent; no such slot) come only after the name is real.
pub fn seed_env<T: SeedScalar + geom_core::predicate::Decide, P>(
    doc: &Doc<P>,
    mut env: crate::expr::VarEnv<T>,
    seeding: &Seeding,
) -> Result<crate::expr::VarEnv<T>, SeedError> {
    for (slot, seed) in seeding.pairs() {
        let spoken = doc.spoken_var(seed);
        if doc.var(seed).is_some_and(|v| v.free().is_none()) {
            return Err(SeedError::SeedOnNonFreeVar { var: spoken });
        }
        match doc.free(seed) {
            None => return Err(SeedError::UnknownVar { var: spoken }),
            Some(FreeVar::Count { .. }) => return Err(SeedError::CountVar { var: spoken }),
            Some(FreeVar::Continuous { .. }) => {
                // Both environment doors bind every document parameter,
                // so a continuous document parameter always has a
                // continuous binding; answering `UnknownVar` on a broken
                // pairing (a caller's env built from a different
                // document) is fail-honest, never a wrong number.
                let Some(crate::expr::ParamValue::Continuous { value, .. }) =
                    env.bindings.get_mut(&seed)
                else {
                    return Err(SeedError::UnknownVar { var: spoken });
                };
                *value = T::seed(*value, slot).map_err(|why| match why {
                    Unseedable::NoTangent => SeedError::TangentUnrepresentable {
                        var: spoken.clone(),
                    },
                    Unseedable::PastTheCount { slots } => SeedError::SlotUnrepresentable {
                        var: spoken.clone(),
                        slot: slot.0,
                        slots,
                    },
                })?;
            }
        }
    }
    // The defined variables re-bind over the seeded inputs, so each
    // carries its derivatives: the pushforward.
    if !seeding.is_empty() {
        doc.bind_definitions(&mut env);
    }
    Ok(env)
}

/// One axis of a [`ParamBox`]: the offsets the box spans on that
/// parameter, around the document's nominal.
///
/// **`Fixed` is spelled, never omitted.** A parameter with no
/// distribution contributes mass 1 to every leaf, and that is a
/// modelling statement (E2's opt-in rule) rather than a convention each
/// consumer re-derives from a missing entry — so the box type carries
/// the distinction and [`ParamBox::mass`] reads it off the type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoxAxis {
    /// The parameter does not vary: the axis is the nominal point, and
    /// its mass is 1 under every measure.
    Fixed,
    /// The parameter varies over these offsets. Unlike
    /// [`OffsetInterval`] this need NOT contain zero: a leaf of the
    /// subdivision generally sits off the nominal.
    Varying {
        /// Lower offset.
        lo: f64,
        /// Upper offset.
        hi: f64,
    },
}

impl BoxAxis {
    /// The offsets this axis spans (`(0, 0)` when fixed).
    pub fn span(&self) -> (f64, f64) {
        match *self {
            Self::Fixed => (0.0, 0.0),
            Self::Varying { lo, hi } => (lo, hi),
        }
    }

    /// `hi - lo` (`0.0` when fixed).
    pub fn width(&self) -> f64 {
        let (lo, hi) = self.span();
        hi - lo
    }

    /// Whether this axis's span holds the nominal — offset zero — on
    /// its CLOSED span: exact comparisons on stored offsets, no ε. A
    /// fixed axis holds it by definition.
    pub fn contains_nominal(&self) -> bool {
        let (lo, hi) = self.span();
        lo <= 0.0 && 0.0 <= hi
    }

    /// The axis midpoint, [`geom::mid_param`] of the two endpoints —
    /// a pure function of them, so the same axis bisects the same way on every
    /// machine and in every schedule (D9).
    ///
    /// ONE home, because two consumers must not drift apart:
    /// [`ParamBox::split`] cuts here, and the driver's K-telemetry
    /// replay samples here. The second is only meaningful because it is
    /// the same point as the first — the margins it feeds the funnel
    /// are "where refinement stopped", which is a claim about where
    /// the splits were.
    pub fn midpoint(&self) -> f64 {
        let (lo, hi) = self.span();
        geom::mid_param(lo, hi)
    }

    /// The two halves of this axis's span, lower first, cut at
    /// [`Self::midpoint`]. `None` for a fixed axis, and for one too
    /// narrow to split: a midpoint that lands on an endpoint, the `f64`
    /// grid's own floor. [`ParamBox::split`] and the range search both
    /// halve through here.
    pub fn halves(&self) -> Option<[(f64, f64); 2]> {
        let Self::Varying { lo, hi } = *self else {
            return None;
        };
        let mid = self.midpoint();
        (lo < mid && mid < hi).then_some([(lo, mid), (mid, hi)])
    }
}

/// A sub-box of the [`AnalyzedBox`]: one [`BoxAxis`] per continuous
/// document variable, listed in the analyzed box's DECLARATION order
/// (its split tie-break reads that order). Derived, never stored.
///
/// The root box is [`ParamBox::of`] an analyzed box; every other box is
/// a [`ParamBox::split`] descendant of one. `Count` parameters are not
/// axes (E0's term hygiene) and never appear here.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParamBox {
    axes: BTreeMap<VarId, BoxAxis>,
    /// The axes in declaration order — [`AnalyzedBox::order`], carried
    /// to every split descendant.
    order: Vec<VarId>,
}

/// A box that cannot be turned into an environment.
#[derive(Debug, Clone, PartialEq)]
pub enum ParamBoxError {
    /// The box names a parameter the document does not carry as a
    /// continuous parameter.
    UnknownParam {
        /// The unmatched variable.
        param: SpokenVar,
    },
    /// The evaluation scalar does not bind this axis ([`AxisScalar`]),
    /// for the reason `why` names: it has no value for the span (a point
    /// scalar, `Interval` among them, over a box with width in it), or it
    /// carries the span only inside a symbolic session and none is
    /// installed (`Sym<T>` over a span of width). Refused rather than
    /// narrowed: evaluating at the nominals would answer a different
    /// question in the same shape.
    AxisUnbound {
        /// The axis the run could not bind.
        param: SpokenVar,
        /// The scalar, by name ([`AxisScalar::scalar_name`]).
        scalar: String,
        /// The lower offset asked for.
        lo: f64,
        /// The upper offset asked for.
        hi: f64,
        /// Why the scalar's door did not bind it.
        why: SpanRefusal,
    },
    /// The evaluation was asked to bind every variable a symbol and to
    /// widen some over a box: two environments, and a run has one.
    SymbolsOverABox,
}

impl ParamBoxError {
    /// [`Self::AxisUnbound`] for `param` over `[lo, hi]` at `T`, for the
    /// reason `T`'s door answered.
    fn unbound<T: AxisScalar>(param: SpokenVar, lo: f64, hi: f64, why: SpanRefusal) -> Self {
        Self::AxisUnbound {
            param,
            scalar: T::scalar_name(),
            lo,
            hi,
            why,
        }
    }
}

impl crate::Say for ParamBoxError {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownParam { param } => say!(
                f,
                "the parameter box names ",
                by.var(param),
                ", which is not a free continuous variable of \
                 this document"
            ),
            Self::AxisUnbound {
                param,
                scalar,
                lo,
                hi,
                why: SpanRefusal::Unrepresentable,
            } => say!(
                f,
                "parameter ",
                by.var(param),
                format_args!(
                    " spans offsets [{lo}, {hi}], which the scalar {scalar} cannot represent: \
                     over a span of width a value is its expression, carried at Sym<Interval> \
                     inside a symbolic session"
                )
            ),
            Self::AxisUnbound {
                param,
                scalar,
                lo,
                hi,
                why: SpanRefusal::NeedsSession,
            } => say!(
                f,
                "parameter ",
                by.var(param),
                format_args!(
                    " spans offsets [{lo}, {hi}]; at {scalar} a value over a span of width is \
                     read through its expression, which only a symbolic session reads, and none \
                     is installed. {}",
                    crate::sentence::Recourse(
                        "evaluate inside a session (geom_core::sym::with_session and its \
                         siblings), as a drive's leaf does"
                    )
                )
            ),
            Self::SymbolsOverABox => write!(
                f,
                "the evaluation was asked to bind every variable a symbol and to widen some over \
                 a box, and a run has one environment. {}",
                crate::sentence::Recourse("evaluate symbolically and over the box in two runs")
            ),
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for ParamBoxError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl ParamBox {
    /// The root box of an analyzed box: every axis at its full analyzed
    /// offsets, and every axis with zero width [`BoxAxis::Fixed`] (a
    /// parameter with no tolerance is no axis, [`is_axis`]).
    pub fn of(analyzed: &AnalyzedBox) -> Self {
        let axes = analyzed
            .params()
            .iter()
            .map(|(&id, p)| {
                let axis = if p.offsets.is_fixed() {
                    BoxAxis::Fixed
                } else {
                    BoxAxis::Varying {
                        lo: p.offsets.lo,
                        hi: p.offsets.hi,
                    }
                };
                (id, axis)
            })
            .collect();
        Self {
            axes,
            order: analyzed.order().to_vec(),
        }
    }

    /// A box from explicit axes — the door for a box that is not a
    /// [`Self::split`] descendant of an analyzed box (the driver's
    /// degenerate midpoint box, for one). Its axes are ordered as
    /// `order` lists them; an axis `order` leaves out follows, by id.
    pub fn from_axes_in(axes: BTreeMap<VarId, BoxAxis>, order: &[VarId]) -> Self {
        let mut listed: Vec<VarId> = order
            .iter()
            .copied()
            .filter(|id| axes.contains_key(id))
            .collect();
        listed.extend(axes.keys().copied().filter(|id| !order.contains(id)));
        Self {
            axes,
            order: listed,
        }
    }

    /// [`Self::from_axes_in`] with no order given: the axes by id. For a
    /// box of one axis, or one whose split order does not matter.
    pub fn from_axes(axes: BTreeMap<VarId, BoxAxis>) -> Self {
        Self::from_axes_in(axes, &[])
    }

    /// **This box collapsed to the nominal**: every varying axis spans
    /// `[0, 0]`, every fixed one stays fixed, in the same order. Its
    /// values are the nominal's, but it still varies its axes, so an
    /// evaluation over it binds what the box's own leaves bind at its
    /// centre: a drive's witness and a Monte Carlo run's nominal build,
    /// whose verdicts the leaves' and the samples' are read against.
    #[must_use]
    pub fn at_nominal(&self) -> Self {
        let axes = self
            .axes
            .iter()
            .map(|(&id, axis)| {
                let at = match axis {
                    BoxAxis::Fixed => BoxAxis::Fixed,
                    BoxAxis::Varying { .. } => BoxAxis::Varying { lo: 0.0, hi: 0.0 },
                };
                (id, at)
            })
            .collect();
        Self::from_axes_in(axes, &self.order)
    }

    /// The axes in declaration order.
    pub fn order(&self) -> &[VarId] {
        &self.order
    }

    /// The axes, by variable.
    pub fn axes(&self) -> &BTreeMap<VarId, BoxAxis> {
        &self.axes
    }

    /// One axis.
    pub fn get(&self, var: VarId) -> Option<&BoxAxis> {
        self.axes.get(&var)
    }

    /// The axes that vary — the box's non-degenerate dimensions — in
    /// declaration order.
    pub fn varying(&self) -> impl Iterator<Item = (VarId, f64, f64)> + '_ {
        self.order
            .iter()
            .filter_map(|&n| match *self.axes.get(&n)? {
                BoxAxis::Fixed => None,
                BoxAxis::Varying { lo, hi } => Some((n, lo, hi)),
            })
    }

    /// The DETERMINISTIC split axis (D9): of the varying axes `among`
    /// admits, the one of greatest width RELATIVE to `root`'s width on
    /// that axis, ties broken to the EARLIEST-DECLARED variable, the
    /// least id — the order every box iterates in. `None` when `among`
    /// admits no varying axis.
    ///
    /// Relative rather than absolute because axes carry different
    /// dimensions and different spreads: a 10 mm band and a 0.01°
    /// band are not comparable as numbers, and bisecting the numerically
    /// widest would subdivide one axis forever. Relative width is
    /// dimensionless and is 1 on every axis of the root box, so the
    /// recursion refines the admitted axes uniformly.
    pub fn split_axis(&self, root: &Self, among: impl Fn(VarId) -> bool) -> Option<VarId> {
        let mut best: Option<(VarId, f64)> = None;
        for (name, lo, hi) in self.varying().filter(|&(name, _, _)| among(name)) {
            let full = root.get(name).map_or(0.0, BoxAxis::width);
            // A varying axis of a box whose root axis is degenerate has
            // no relative width to speak of; rank it by its own width so
            // it is still splittable rather than silently unsplittable.
            let rel = if full > 0.0 {
                (hi - lo) / full
            } else {
                hi - lo
            };
            // STRICTLY greater keeps the tie on the earlier axis, which
            // is the tie-break the rule names.
            if best.as_ref().is_none_or(|(_, b)| rel > *b) {
                best = Some((name, rel));
            }
        }
        best.map(|(n, _)| n)
    }

    /// The two halves of this box across `name`, bisected at the axis
    /// midpoint ([`BoxAxis::halves`]). `None` when the axis is absent,
    /// fixed, or too narrow to split.
    ///
    /// The midpoint is [`BoxAxis::midpoint`]'s, so the same box splits
    /// into the same two halves on every machine and in every schedule
    /// (D9).
    pub fn split(&self, name: VarId) -> Option<(Self, Self)> {
        let [(lo, mid), (_, hi)] = self.axes.get(&name)?.halves()?;
        let mut a = self.clone();
        let mut b = self.clone();
        a.axes.insert(name, BoxAxis::Varying { lo, hi: mid });
        b.axes.insert(name, BoxAxis::Varying { lo: mid, hi });
        Some((a, b))
    }

    /// This box's mass under the product measure (E2's independence):
    /// the product over axes of each axis's own mass.
    ///
    /// A [`BoxAxis::Fixed`] axis contributes exactly 1 — the typed
    /// spelling of E2's opt-in rule, read off the axis rather than
    /// inferred. A [`Band`](Distribution::Band) axis refuses, naming the
    /// parameter, unless this box covers its whole support or misses it
    /// entirely: pricing is where a band stops, never certification.
    pub fn mass(&self, analyzed: &AnalyzedBox) -> Result<f64, MeasureUnavailable> {
        let mut m = 1.0;
        for (name, axis) in &self.axes {
            m *= match *axis {
                BoxAxis::Fixed => 1.0,
                BoxAxis::Varying { lo, hi } => match analyzed.axis_box_mass(*name, (lo, hi)) {
                    Some(r) => r?,
                    // AN AXIS `analyzed` DOES NOT CARRY PRICES ZERO,
                    // and that is a contract on the caller rather than
                    // a measure claim: this door prices a box against
                    // the analyzed box it is a sub-box OF, and a name
                    // the analyzed box has never heard of is not a
                    // parameter of that document. Unreachable through
                    // [`crate::drive::drive`], which only ever prices
                    // `split` descendants of `ParamBox::of(analyzed)`;
                    // reachable by pairing a [`ParamBox::from_axes`]
                    // box with a foreign `analyzed`, which is a caller
                    // error, and zero is the answer that makes it show
                    // up as missing mass rather than as invented mass.
                    None => 0.0,
                },
            };
        }
        Ok(m)
    }

    /// Whether this box holds the nominal — offset zero on EVERY axis,
    /// each on its closed span ([`BoxAxis::contains_nominal`]). The
    /// predicate the chamber mark is minted on: a certified leaf that
    /// answers `true` here is a certificate at the nominal.
    pub fn contains_nominal(&self) -> bool {
        self.axes.values().all(BoxAxis::contains_nominal)
    }

    /// Whether this box touches the boundary of `root` — some axis of it
    /// sits at one of the root axis's own endpoints.
    ///
    /// The free predicate E2's chamber-containment amendment asks for:
    /// containment holds when every boundary-touching leaf is
    /// `FlipCrossing`-refused.
    /// An axis `root` does not carry reads as the degenerate span
    /// `(0.0, 0.0)`, so any varying axis of `self` counts as touching
    /// it — the same caller contract [`Self::mass`] states, resolved in
    /// the same conservative direction (a box whose root is not its own
    /// root is reported as reaching the boundary, never as interior).
    pub fn touches_boundary_of(&self, root: &Self) -> bool {
        self.varying().any(|(name, lo, hi)| {
            let (rlo, rhi) = root.get(name).map_or((0.0, 0.0), |a| a.span());
            lo <= rlo || hi >= rhi
        })
    }
}

/// The parameter environment of `doc`'s nominals WIDENED by `box_` —
/// the parameter box's door (E6's leaf replay reads through this, at
/// `Sym<Interval>`; a scalar that cannot carry an axis's span refuses).
///
/// Each VARYING axis binds `nominal + [lo, hi]` through the identified
/// door ([`AxisScalar::axis_of`]), formed in the scalar's own arithmetic
/// so the enclosure rounds outward — at `Sym`, a parameter symbol.
/// `Count` parameters bind exactly as [`Doc::var_env`] binds them (they
/// are structural, never axes). A variable the box HOLDS — a
/// [`BoxAxis::Fixed`] axis — binds its nominal plus a zero offset: the
/// bits the axis door binds at every numeric scalar, and at `Sym` a
/// constant, so the symbolic lane reads it as a number, not a symbol. A
/// toleranced parameter the box does not name binds its nominal as an
/// axis of no width through the identified door, so at `Sym` it is its
/// id's symbol (VR8). A parameter with no tolerance the box does not name
/// is no axis ([`is_axis`]) and binds its nominal as a constant, as
/// [`Doc::var_env`] binds it.
///
/// # Errors
///
/// [`ParamBoxError::UnknownParam`] when the box names a parameter the
/// document does not have; [`ParamBoxError::AxisUnbound`] when
/// `T` cannot carry a widened axis.
pub fn var_env_over<T: AxisScalar + geom_core::predicate::Decide, P>(
    doc: &Doc<P>,
    box_: &ParamBox,
) -> Result<crate::expr::VarEnv<T>, ParamBoxError> {
    for &id in box_.axes.keys() {
        if !matches!(doc.free(id), Some(FreeVar::Continuous { .. })) {
            return Err(ParamBoxError::UnknownParam {
                param: doc.spoken_var(id),
            });
        }
    }
    let mut bindings = BTreeMap::new();
    for (id, p) in doc.free_vars() {
        // Bound by id, as `Doc::var_env` binds it: the two environment
        // doors read one iteration base.
        let v = match *p {
            FreeVar::Continuous { dim, value, .. } if box_.get(id).is_none() && !is_axis(p) => {
                crate::expr::ParamValue::Continuous {
                    dim,
                    value: crate::expr::authored(value),
                }
            }
            // HELD at its nominal: a `Fixed` axis. Its value is the
            // nominal plus a zero offset, bit for bit what the axis door
            // binds at every numeric scalar (`-0.0` lands on `+0.0` there
            // too) — and at `Sym` a CONSTANT, not a parameter symbol. A
            // held variable is not free to vary, so no identity may be
            // proved over it as if it were; a caller that wants it a
            // symbol says so with a varying axis (`Varying { lo: x, hi: x
            // }`) or with `symbols`. A toleranced variable the box does
            // not name is still an axis of no width through the
            // identified door below, and so a symbol at `Sym` (VR8: a
            // toleranced variable is an axis and a symbol).
            FreeVar::Continuous { dim, value, .. }
                if matches!(box_.get(id), Some(BoxAxis::Fixed)) =>
            {
                crate::expr::ParamValue::Continuous {
                    dim,
                    value: crate::expr::authored::<T>(value) + T::from_f64(0.0),
                }
            }
            FreeVar::Continuous { dim, value, .. } => {
                let (lo, hi) = box_.get(id).map_or((0.0, 0.0), BoxAxis::span);
                // The IDENTIFIED door (E12): a scalar that tracks
                // parameter occurrences symbolically needs to know which
                // variable this is; every other scalar's default
                // discards the id and binds exactly what it bound before.
                let offset = T::axis_of(id, lo, hi)
                    .map_err(|why| ParamBoxError::unbound::<T>(doc.spoken_var(id), lo, hi, why))?;
                crate::expr::ParamValue::Continuous {
                    dim,
                    value: crate::expr::authored::<T>(value) + offset,
                }
            }
            FreeVar::Count { value } => crate::expr::ParamValue::Count(value),
        };
        bindings.insert(id, v);
    }
    let mut env = crate::expr::VarEnv {
        bindings: bindings.into(),
        ..crate::expr::VarEnv::default()
    };
    // A defined variable is no axis: it binds its definition over the
    // widened inputs, so it carries their enclosure.
    doc.bind_definitions(&mut env);
    Ok(env)
}

/// **Every continuous free variable a symbol of its own** (D10; the
/// `unproven-coincidence` door's environment): each binds `nominal +
/// offset`, the offset a symbol keyed by the document version and the
/// variable's id ([`AxisScalar::axis_of_in`] over the zero span), whatever tolerance it
/// carries or lacks. Two variables typed to one value are two symbols,
/// so their difference is not zero as a polynomial: the question here
/// is structure, not number, which is why this is not
/// [`var_env_over`], where an untoleranced variable binds its nominal
/// as a constant. `Count` variables bind exactly, as everywhere.
///
/// # Errors
///
/// [`ParamBoxError::AxisUnbound`] where `T` cannot carry an
/// axis.
pub fn var_env_symbolic<T: AxisScalar + geom_core::predicate::Decide, P>(
    doc: &Doc<P>,
) -> Result<crate::expr::VarEnv<T>, ParamBoxError> {
    var_env_symbolic_pinned(doc, None)
}

/// **Which document version a symbol belongs to**: the document's id
/// and, for a part, the version its reference pins (`None` for the
/// document being evaluated, which is no pinned version), folded to one
/// word by FNV-1a over their bytes.
pub fn symbol_scope(id: crate::ident::DocumentId, pin: Option<&crate::ident::ContentPin>) -> u64 {
    let pinned = pin.map_or(&[][..], |p| &p.0[..]);
    id.0.to_le_bytes()
        .iter()
        .chain([u8::from(pin.is_some())].iter())
        .chain(pinned)
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

/// **The symbol `var` enters a run as**, in the document version
/// `scope` names ([`symbol_scope`]).
pub(crate) fn symbol_in(scope: u64, var: VarId) -> geom_core::ParamSymbol {
    geom_core::ParamSymbol::new(var.0.digest() ^ scope)
}

/// [`var_env_symbolic`] for the version `pin` names: a part's document
/// at the pin its reference holds.
pub fn var_env_symbolic_pinned<T: AxisScalar + geom_core::predicate::Decide, P>(
    doc: &Doc<P>,
    pin: Option<&crate::ident::ContentPin>,
) -> Result<crate::expr::VarEnv<T>, ParamBoxError> {
    let scope = symbol_scope(doc.id(), pin);
    let mut bindings = BTreeMap::new();
    for (id, p) in doc.free_vars() {
        let v = match *p {
            FreeVar::Continuous { dim, value, .. } => {
                let offset = T::axis_of_in(scope, id, 0.0, 0.0).map_err(|why| {
                    ParamBoxError::unbound::<T>(doc.spoken_var(id), 0.0, 0.0, why)
                })?;
                crate::expr::ParamValue::Continuous {
                    dim,
                    value: crate::expr::authored::<T>(value) + offset,
                }
            }
            FreeVar::Count { value } => crate::expr::ParamValue::Count(value),
        };
        bindings.insert(id, v);
    }
    // A length that a table holds is a symbol too, one for every size that
    // names its row: two rows may list one number, and no more follows from
    // that than from one number typed twice.
    let mut rows = BTreeMap::new();
    for (size, def) in doc.sizes() {
        let bind = |which, written: quantity::WrittenLength| {
            let Some(row) = def.row_length(which) else {
                return Ok(None);
            };
            let symbol = T::symbol(row.symbol_in(scope))
                .map_err(|why| ParamBoxError::unbound::<T>(doc.spoken_var(size), 0.0, 0.0, why))?;
            Ok(Some(crate::expr::authored::<T>(written.meters()) + symbol))
        };
        let Some((name, row)) = doc.row_of(def) else {
            continue;
        };
        let diameter = bind(crate::ThreadLength::Diameter, row.diameter)?;
        let pitch = bind(crate::ThreadLength::Pitch, row.pitch)?;
        if let (Some(diameter), Some(pitch)) = (diameter, pitch) {
            let lengths = crate::ThreadLengths { diameter, pitch };
            rows.insert((def.table(), name.clone()), lengths);
        }
    }
    let mut env = crate::expr::VarEnv {
        bindings: bindings.into(),
        rows: rows.into(),
        ..crate::expr::VarEnv::default()
    };
    doc.bind_definitions(&mut env);
    Ok(env)
}

/// Why a mass could not be computed.
///
/// Equality is the variable's identity alone: the spoken form is how
/// the refusal names it, and a rename moves no mass, so it moves no
/// equality either (the [`AnalyzedBox`] rule).
#[derive(Debug, Clone)]
pub enum MeasureUnavailable {
    /// The parameter carries a [`Band`](Distribution::Band): limits
    /// without a shape. "I know the limits but not the shape" is real
    /// information, and no report may quietly promote it to uniform
    /// (E2) — so anything needing a measure over this parameter
    /// refuses, naming it.
    BandHasNoMeasure {
        /// The variable whose band blocked the pricing.
        param: SpokenVar,
    },
}

impl PartialEq for MeasureUnavailable {
    fn eq(&self, other: &Self) -> bool {
        let (Self::BandHasNoMeasure { param: a }, Self::BandHasNoMeasure { param: b }) =
            (self, other);
        a.id() == b.id()
    }
}

impl MeasureUnavailable {
    /// This refusal with its variable spoken again from `doc`, a later
    /// version of the document it was raised over
    /// ([`SpokenVar::respoken`]).
    #[must_use]
    pub fn respoken<P>(&self, doc: &crate::doc::Doc<P>) -> Self {
        match self {
            Self::BandHasNoMeasure { param } => Self::BandHasNoMeasure {
                param: param.respoken(doc),
            },
        }
    }
}

impl crate::Say for MeasureUnavailable {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::BandHasNoMeasure { param } => say!(
                f,
                "parameter ",
                by.var(param),
                " carries a band: worst-case limits with no shape, so it \
                 prices nothing — state a distribution to ask for mass"
            ),
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for MeasureUnavailable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// The mass a distribution puts OUTSIDE `analyzed` (E1's third
/// consumable, tail half; E2's tail-mass accounting).
///
/// Exactly `0.0` for a bounded form whose support `analyzed`
/// contains — including a [`Band`](Distribution::Band), where zero is
/// the one answer EVERY measure consistent with the band agrees on,
/// and therefore not a shape claim. A band whose support escapes the
/// interval refuses: how much of it escapes is precisely what a band
/// does not say.
pub fn tail_mass(
    param: &SpokenVar,
    dist: &Distribution,
    analyzed: &OffsetInterval,
) -> Result<f64, MeasureUnavailable> {
    exterior_mass(param, dist, (analyzed.lo, analyzed.hi))
}

/// The mass a distribution puts INSIDE `sub` — the leaf-pricing door
/// (E1's third consumable, leaf half; E6 consumes it).
///
/// `sub` is any interval of offsets, typically a driver leaf inside
/// the analyzed box. [`Band`](Distribution::Band) refuses, naming the
/// parameter, unless `sub` covers its whole support (mass 1) or misses
/// it entirely (mass 0) — the two answers that hold for every measure
/// on the band.
pub fn box_mass(
    param: &SpokenVar,
    dist: &Distribution,
    sub: (f64, f64),
) -> Result<f64, MeasureUnavailable> {
    interval_mass(param, dist, sub)
}

/// **The offset a distribution puts at quantile `u`** — inverse-
/// transform sampling's one door, and the E11.1 advisory lane's only
/// way to draw a parameter value.
///
/// `u` is a uniform draw in `[0, 1)`. The result is an OFFSET from the
/// nominal, in the parameter's own dimension, exactly as every other
/// door in this module speaks offsets.
///
/// **Inverse transform rather than a shaped generator**, and the reason
/// is the one this module is built on: the quantile is derived from
/// [`std_normal_mass`] — the SAME measure `box_mass` and `tail_mass`
/// report — by the same monotone bisection [`quantile_z`] uses, so a
/// sample lands in a sub-box with exactly the frequency `box_mass` says
/// it should. A Box–Muller pair would be a second implementation of the
/// normal law sitting beside the first, and the two would agree only by
/// luck.
///
/// **It draws from the WHOLE law, never from the analyzed box.** That
/// is what the MC lane adds over the certified one (E11.1): the tail
/// the box excludes is exactly the region the certified answer does not
/// cover, so an estimator that also clipped it would be estimating the
/// same restriction twice.
///
/// # Errors
///
/// [`MeasureUnavailable::BandHasNoMeasure`] for a band: limits without
/// a shape cannot be sampled, and promoting one to uniform is the E2
/// violation this whole module refuses.
pub fn sample_offset(
    param: &SpokenVar,
    dist: &Distribution,
    u: f64,
) -> Result<f64, MeasureUnavailable> {
    match *dist {
        Distribution::Band { .. } => Err(MeasureUnavailable::BandHasNoMeasure {
            param: param.clone(),
        }),
        Distribution::Uniform { lo, hi } => Ok(lo + (hi - lo) * u),
        Distribution::Normal { sigma } => Ok(sigma * std_normal_quantile(u)),
        Distribution::TruncatedNormal { sigma, lo, hi } => {
            // The truncated law's own inverse CDF: bisect the standard
            // normal's mass over `[a, z]` against `u` of the window's
            // total, so the draw is conditioned on the window rather
            // than rejected into it. Rejection sampling would be the
            // other route and it is not deterministic in the count of
            // draws it makes, which D9 forbids.
            let (a, b) = (lo / sigma, hi / sigma);
            let total = std_normal_mass(a, b);
            if total <= 0.0 || total.is_nan() {
                // A window of zero mass is the degenerate point: the
                // one offset every measure on it agrees about.
                return Ok(lo);
            }
            let target = u * total;
            let (mut z_lo, mut z_hi) = (a, b);
            loop {
                let mid = geom::mid_param(z_lo, z_hi);
                if mid <= z_lo || mid >= z_hi {
                    return Ok(sigma * z_hi);
                }
                if std_normal_mass(a, mid) >= target {
                    z_hi = mid;
                } else {
                    z_lo = mid;
                }
            }
        }
    }
}

/// `Φ⁻¹(u)` in standard deviations, by the same monotone bisection
/// [`quantile_z`] runs and over the same measure.
///
/// Saturates at ±[`Z_BRACKET`], which is honest rather than a clamp
/// hiding a failure: a `u` beyond what 16σ resolves is a draw the `f64`
/// uniform grid cannot distinguish from the extreme itself.
fn std_normal_quantile(u: f64) -> f64 {
    let target = u.clamp(0.0, 1.0);
    let (mut lo, mut hi) = (-Z_BRACKET, Z_BRACKET);
    loop {
        let mid = geom::mid_param(lo, hi);
        if mid <= lo || mid >= hi {
            return hi;
        }
        if std_normal_mass(-Z_BRACKET, mid) >= target {
            hi = mid;
        } else {
            lo = mid;
        }
    }
}

/// The standard deviation a distribution puts around its own mean —
/// the σ the E5 RSS column consumes (`√Σ(∂m/∂pᵢ·σᵢ)²` is a statement
/// about spreads, and this is the one place a spread is read off a
/// distribution).
///
/// [`Band`](Distribution::Band) refuses, naming the parameter: limits
/// without a shape have no standard deviation, and no report may
/// quietly promote them to uniform (E2). A partial RSS is still a lie,
/// so the consumer's obligation is to refuse the WHOLE column when any
/// contributor lands here.
///
/// Reporting-lane `f64` arithmetic like everything in this module: it
/// decides no predicate and consults no tolerance. The truncated
/// normal's σ is about the truncated law's OWN mean — under asymmetric
/// truncation that mean is off the nominal, and the advisory RSS
/// consumes the spread, not the shift.
pub fn std_deviation(param: &SpokenVar, dist: &Distribution) -> Result<f64, MeasureUnavailable> {
    match *dist {
        Distribution::Band { .. } => Err(MeasureUnavailable::BandHasNoMeasure {
            param: param.clone(),
        }),
        // Uniform on a width-w support: σ = w / √12; a zero-width
        // uniform is the point mass and spreads nothing.
        Distribution::Uniform { lo, hi } => Ok((hi - lo) / f64::sqrt(12.0)),
        Distribution::Normal { sigma } => Ok(sigma),
        Distribution::TruncatedNormal { sigma, lo, hi } => {
            // The two-sided truncation formula, in standard deviations
            // of the underlying normal: with α = lo/σ, β = hi/σ and
            // Z = Φ(β) − Φ(α),
            //   Var/σ² = 1 + (α·φ(α) − β·φ(β))/Z − ((φ(α) − φ(β))/Z)².
            // Z goes through `std_normal_mass` — the same measure the
            // mass doors report — so the σ and the masses describe one
            // law. A zero-mass window (the degenerate point) spreads
            // nothing.
            let (a, b) = (lo / sigma, hi / sigma);
            let z = std_normal_mass(a, b);
            if z > 0.0 {
                let var = 1.0 + (a * std_normal_pdf(a) - b * std_normal_pdf(b)) / z
                    - ((std_normal_pdf(a) - std_normal_pdf(b)) / z).powi(2);
                // Rounding can push the variance a few ulps negative
                // where the truncation is extreme; a variance is
                // non-negative, so clamp before the root.
                Ok(sigma * var.max(0.0).sqrt())
            } else {
                Ok(0.0)
            }
        }
    }
}

/// The standard normal density `φ(x) = exp(−x²/2)/√(2π)` —
/// [`std_deviation`]'s truncation arm is its only consumer.
fn std_normal_pdf(x: f64) -> f64 {
    // period: constant — a 2π that is no period
    libm::exp(-0.5 * x.powi(2)) / f64::sqrt(2.0 * core::f64::consts::PI)
}

/// The shared kernel of both mass doors: `P(offset ∈ [lo, hi])`.
fn interval_mass(
    param: &SpokenVar,
    dist: &Distribution,
    (lo, hi): (f64, f64),
) -> Result<f64, MeasureUnavailable> {
    // An empty interval holds no mass, whichever measure it is under.
    if lo > hi {
        return Ok(0.0);
    }
    match *dist {
        Distribution::Band { lo: blo, hi: bhi } => {
            if lo <= blo && bhi <= hi {
                // The whole support is inside: every measure on the
                // band answers 1.
                Ok(1.0)
            } else if hi < blo || bhi < lo {
                // Disjoint from the support: every measure answers 0.
                Ok(0.0)
            } else {
                Err(MeasureUnavailable::BandHasNoMeasure {
                    param: param.clone(),
                })
            }
        }
        Distribution::Uniform { lo: ulo, hi: uhi } => {
            let support = OffsetInterval { lo: ulo, hi: uhi };
            let Some((a, b)) = support.overlap(&OffsetInterval { lo, hi }) else {
                return Ok(0.0);
            };
            let width = support.width();
            // A zero-width uniform is a point mass at the nominal;
            // the overlap either contains it or does not.
            Ok(if width > 0.0 {
                clamp_unit((b - a) / width)
            } else {
                1.0
            })
        }
        Distribution::Normal { sigma } => Ok(clamp_unit(normal_mass(sigma, lo, hi))),
        Distribution::TruncatedNormal {
            sigma,
            lo: tlo,
            hi: thi,
        } => {
            let Some((a, b)) =
                (OffsetInterval { lo: tlo, hi: thi }).overlap(&OffsetInterval { lo, hi })
            else {
                return Ok(0.0);
            };
            let total = normal_mass(sigma, tlo, thi);
            // The truncation window carries positive normal mass
            // whenever it has positive width, and `check` forbids
            // `sigma <= 0`; a zero-width window is the point mass at
            // the nominal, which every window containing it holds
            // whole.
            Ok(if total > 0.0 {
                clamp_unit(normal_mass(sigma, a, b) / total)
            } else {
                1.0
            })
        }
    }
}

/// The mass a distribution puts OUTSIDE `[lo, hi]`, computed from the
/// exterior itself rather than as `1 - inside`.
///
/// The two are the same number in exact arithmetic and are NOT the
/// same number in `f64`: `1 - inside` has no relative precision left
/// once `inside` rounds to 1, which for a normal happens while there
/// is still real mass outside the interval. Every arm below therefore
/// sums the pieces that lie outside.
fn exterior_mass(
    param: &SpokenVar,
    dist: &Distribution,
    (lo, hi): (f64, f64),
) -> Result<f64, MeasureUnavailable> {
    // An empty interval leaves everything outside, whichever measure.
    if lo > hi {
        return Ok(1.0);
    }
    match *dist {
        // The band's two set-theoretic answers, complemented: the
        // partial overlap that `interval_mass` refuses is refused
        // here too, and for the same reason.
        Distribution::Band { .. } => Ok(1.0 - interval_mass(param, dist, (lo, hi))?),
        Distribution::Uniform { lo: ulo, hi: uhi } => {
            let support = OffsetInterval { lo: ulo, hi: uhi };
            let width = support.width();
            if width > 0.0 {
                // The support's own two exterior pieces, measured and
                // added — never one minus the middle.
                let below = (lo.min(uhi).max(ulo) - ulo).max(0.0);
                let above = (uhi - hi.max(ulo).min(uhi)).max(0.0);
                Ok(clamp_unit((below + above) / width))
            } else {
                // A point mass at the nominal: it is inside or it is
                // not.
                Ok(if lo <= ulo && ulo <= hi { 0.0 } else { 1.0 })
            }
        }
        Distribution::Normal { sigma } => {
            Ok(clamp_unit(std_normal_exterior(lo / sigma, hi / sigma)))
        }
        Distribution::TruncatedNormal {
            sigma,
            lo: tlo,
            hi: thi,
        } => {
            let support = OffsetInterval { lo: tlo, hi: thi };
            let Some((a, b)) = support.overlap(&OffsetInterval { lo, hi }) else {
                return Ok(1.0);
            };
            let total = std_normal_mass(tlo / sigma, thi / sigma);
            if total > 0.0 {
                // The truncation window minus the overlap is two
                // sub-windows; each is measured directly, so the
                // numerator never subtracts two near-equal masses.
                let outside = std_normal_mass(tlo / sigma, a / sigma)
                    + std_normal_mass(b / sigma, thi / sigma);
                Ok(clamp_unit(outside / total))
            } else {
                // A zero-width window is the point mass at the
                // nominal, held whole by any window containing it.
                Ok(0.0)
            }
        }
    }
}

/// `P(lo <= X <= hi)` for `X ~ N(0, sigma²)`.
fn normal_mass(sigma: f64, lo: f64, hi: f64) -> f64 {
    std_normal_mass(lo / sigma, hi / sigma)
}

/// `1 / √2`, the argument scale that turns standard deviations into
/// `erf`/`erfc` arguments.
const ERF_SCALE: f64 = core::f64::consts::FRAC_1_SQRT_2;

/// `P(z_lo <= Z <= z_hi)` for the STANDARD normal `Z`, in standard
/// deviations.
///
/// Three branches, one reason: `erf` loses its relative precision
/// where it saturates and `erfc` loses its where it approaches 1, so
/// each half-line is measured by whichever of the two is still
/// resolving there. An interval on one side of the mean differences
/// `erfc` (both terms small, no cancellation); an interval straddling
/// the mean adds two `erf` values (both positive, no cancellation).
fn std_normal_mass(z_lo: f64, z_hi: f64) -> f64 {
    // A degenerate or empty interval holds no mass of a continuous
    // measure.
    if z_hi <= z_lo {
        return 0.0;
    }
    if z_lo >= 0.0 {
        0.5 * (libm::erfc(z_lo * ERF_SCALE) - libm::erfc(z_hi * ERF_SCALE))
    } else if z_hi <= 0.0 {
        0.5 * (libm::erfc(-z_hi * ERF_SCALE) - libm::erfc(-z_lo * ERF_SCALE))
    } else {
        0.5 * (libm::erf(-z_lo * ERF_SCALE) + libm::erf(z_hi * ERF_SCALE))
    }
}

/// `P(Z < z_lo) + P(Z > z_hi)` for the STANDARD normal `Z` — the mass
/// the interval `[z_lo, z_hi]` leaves out, as the SUM of its two
/// exterior half-lines.
///
/// This is the whole point of the pair: `erfc` keeps its relative
/// precision arbitrarily far into the tail, so a `±9σ` box reports the
/// `~2e-19` of mass it excludes instead of the bit-exact zero that
/// `1 - erf(9/√2)` rounds to. The number under-flows to zero only when
/// the mass itself under-flows, at roughly `±38σ`.
fn std_normal_exterior(z_lo: f64, z_hi: f64) -> f64 {
    0.5 * (libm::erfc(-z_lo * ERF_SCALE) + libm::erfc(z_hi * ERF_SCALE))
}

/// Rounding can push a probability a few ulps outside `[0, 1]`; the
/// accounting columns are reported as probabilities, so clamp.
fn clamp_unit(p: f64) -> f64 {
    p.clamp(0.0, 1.0)
}

/// The half-width, in standard deviations, of the symmetric interval
/// holding `mass` of a normal: the `z` solving
/// `erf(z / √2) = mass`.
///
/// Monotone bisection on [`std_normal_mass`] — the SAME measure the
/// mass doors report, so the box this draws holds exactly the mass
/// [`box_mass`] will later say it holds, and [`tail_mass`] complements
/// exactly that. Deterministic, dependency-free, and with no tolerance
/// in sight: the bracket halves to the `f64` grid and the loop runs
/// until it can no longer be split, so the result is the smallest `f64`
/// the predicate admits rather than an ε-decided approximation.
///
/// The bracket is FIXED rather than found by doubling, and that closes
/// the one failure this function could have had. `mass` is a policy
/// value already checked into `(0, 1)`, and `std_normal_mass(-z, z)`
/// reaches exactly `1.0` in `f64` by `z ≈ 8.3`, so [`Z_BRACKET`]
/// satisfies the predicate for EVERY admissible mass: there is no
/// "the bracket ran out" branch to fall out of with a silently wrong
/// `z`.
fn quantile_z(mass: f64) -> f64 {
    let holds = |z: f64| std_normal_mass(-z, z) >= mass;
    debug_assert!(
        holds(Z_BRACKET),
        "the fixed bracket must satisfy every mass a policy admits"
    );
    let (mut lo, mut hi) = (0.0, Z_BRACKET);
    loop {
        let mid = geom::mid_param(lo, hi);
        if mid <= lo || mid >= hi {
            return hi;
        }
        if holds(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
}

/// The upper end of [`quantile_z`]'s bracket, in standard deviations.
///
/// Comfortably past the `z ≈ 8.3` where a standard normal's symmetric
/// interval mass rounds to exactly `1.0` in `f64`, so it holds any
/// mass strictly below 1. Widening it costs one bisection step and
/// nothing else.
const Z_BRACKET: f64 = 16.0;
