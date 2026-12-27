//! Trilean sign classification — the single door from numbers to
//! decisions (Q1 in `docs/DESIGN.md`).
//!
//! Every topology-determining branch in the kernel is a *sign decision
//! about a margin*: a scalar quantity m (a signed distance, a dot
//! product, a discriminant) classified against the run's global
//! [`Tolerance`](crate::tolerance::Tolerance). This module owns that classification primitive; the
//! geometry layers build *named predicates* (side-of-plane,
//! transversality, …) on top of it and never compare scalars directly.
//! Evaluation code — generic over [`Real`](crate::real::Real) — can only compute: `Real`
//! deliberately carries no comparisons. Code that needs to branch takes
//! the separate [`Decide`] bound, and its two decisions are the only
//! passage from scalar values to control flow: [`Decide::sign_within`],
//! and [`Decide::hull_bound_within`], the same verdict of a [`HullBound`].
//!
//! # Trichotomy, not boolean
//!
//! Q1 sketches predicates as `Result<bool, Indeterminate>`; the primitive
//! implemented here is the full sign trichotomy
//! `Result<SettledSign, OpenSign>`, whose error the deciding door names
//! ([`Indeterminate`]). This is a deliberate generalization:
//! side-of-surface tests need all three outcomes, and every boolean
//! predicate is a projection of a sign ([`Sign::is_zero`] and friends
//! compose with [`Decide::sign_within`] via `?` and `map`). Flagged for
//! ratification in this PR's design conversation.
//!
//! # The ambiguity band is semantic, not numerical
//!
//! A [`Band`] carries two thresholds: `zero` (the coincidence threshold —
//! ε for a linear margin, or the derived angle ε/r for an angular margin at
//! lever arm r) and `escalate` (= K·`zero`, with K the run-configured multiplier [`Tol::k`](crate::tolerance::Tol), default [`DEFAULT_K`] = 10).
//! Classification at `f64`:
//!
//! - |m| ≤ `zero` — **coincident**: [`Sign::Zero`].
//! - |m| ≥ `escalate` — **definite**: [`Sign::Negative`] or
//!   [`Sign::Positive`] by the sign of m.
//! - `zero` < |m| < `escalate` — the **ambiguity band**: the typed
//!   [`OpenSign`] outcome, an [`Indeterminate`] once its decision is
//!   named. Never a guess.
//!
//! The open band (ε, K·ε) is a *design statement*, not a noise model: a
//! margin inside it means "distinct, but too close to the coincidence
//! threshold to build sound geometry from" — sliver faces and
//! near-degenerate features, D4 ¶3's "almost always a modeling mistake".
//! The band is indeterminate *even under exact arithmetic*; consistently,
//! the interval instantiation treats an enclosure inside the band as
//! indeterminate even when it is a single point.
//!
//! **f64 rounding is the run's, not the predicate's** (DESIGN
//! `[simple.conditioned]`). The rule: every margin is posed
//! well-conditioned where its sign is decided, and at `f64` is then read
//! as if exact; a predicate does not charge, pad or estimate its own
//! rounding. The production sites outside geom-core that still do each
//! carry a `// bare-rounding:` marker with a class and a reason, which
//! `scripts/gates/bare-rounding-allowlist.sh` requires. The one
//! statement about rounding is the run's admission rule
//! ([`crate::tolerance::admissible`]): a run is admitted only where the
//! headroom `(K − 1)·ε` covers the rounding of a short, division-free
//! chain on in-box coordinates, so a margin that rounds across ε lands in
//! the band rather than past it. A margin whose error a vanishing
//! quantity amplifies (a division by a sine, a squared residual over a
//! small `2r`) is a defect, re-posed (a pose decided first, a distance
//! form), and never covered by K. The `Interval` lane accounts for
//! rounding where a result must, and an ill-posed margin's enclosure lands
//! in the band, which is terminal.
//!
//! The consequence users see here: a model whose true margin lands in
//! (ε, K·ε) fails loudly rather than building; the fix is to widen the
//! feature or shrink ε.
//!
//! # Constructing bands, deciding predicates
//!
//! A [`Band`] is a parameter to [`Decide::sign_within`], not something a
//! predicate constructs on the fly. The idiom: an **operation** builds its
//! band(s) once, at operation entry — `Band::linear(tol)?` /
//! `Band::angular_at(tol, r)?` (a suite pinning its own scale has
//! `Band::linear_at(tol, eps)?` as well) — where the operation's own richer error enum can
//! absorb a [`BandError`] (a misconfigured tolerance is the operation's
//! problem to report), and then threads the `Band` down into the
//! predicates it evaluates. Predicates and the classifier take the band as
//! given and only ever return [`Indeterminate`] and [`OpenSign`].
//!
//! [`Band::linear`] takes the run's tolerance witness
//! ([`Tol`]) and reads ε through it — so a function
//! that builds a band says so in its own signature, and one that does not
//! is visibly ε-free. [`Band::linear_at`] takes the witness and an ε of
//! the caller's own — the run's K over a named scale, for a probe that
//! pins its ε and still wants the run's escalation; it is `#[doc(hidden)]`
//! because that is an instrument, not a production door. [`Band::angular_at`] takes the same witness plus a
//! lever arm r, and derives its coincidence threshold as the angle
//! ε/r — there is deliberately **no** global angular tolerance (D4 ¶1, as
//! revised 2026-07-16): an angle's tolerance is meaningless without the
//! length scale it acts through, so every angular threshold is derived per
//! predicate from ε and the arm the decision turns on.
//!
//! # The rate pair, beside the doors
//!
//! Parameter space crosses to model space only through a per-kind
//! metric rate, and the rate's **bound direction** is the semantic
//! content of that crossing, not a detail of how it was derived.
//! [`SupSpeed`] and [`InfSpeed`] — metres per parameter unit — carry
//! the direction in the type, so the two metric doors
//! ([`Margin::metered`], [`Margin::metered_sup`]) are told apart by
//! the compiler rather than by a paragraph. **This is the rule's one
//! home**; every door, type and conversion below points here rather
//! than restating it:
//!
//! - **sup certifies smallness**: a certified UPPER bound over-states
//!   the length, so a `Zero` read through it — an overshoot within the
//!   band, an escape that did not happen, an extent that is metrically
//!   a whole turn — is sound, and a definite verdict through it can
//!   only refuse;
//! - **a definite verdict past the band needs inf**: a certified LOWER
//!   bound under-states the length, so it is what certifies "definitely
//!   apart" (and cannot certify a sliver);
//! - **where the two disagree, the decision escalates** — a quantity
//!   read through both whose readings straddle the band
//!   ([`crate::k_stats::straddle`]; [`crate::period`]'s turn rule is the
//!   shared form).
//!
//! Both are transparent tags rather than positivity witnesses: a rate
//! of zero, infinity or poison means something different at each site
//! and each keeps its own guard. Their conversions are one operation
//! each, so typing a site moves no margin's bits.
//!
//! There is deliberately **no** `From<BandError> for Indeterminate`: a
//! misconfigured band (K·ε overflowed, thresholds inverted) is not an
//! indeterminate margin. They are different failures with different types
//! — one is "this run's tolerance cannot form a band", the other is "this
//! margin is too close to call". Consequently a `Band::linear(tol)?` written
//! inside a `fn … -> Result<_, Indeterminate>` does *not* compile: that is
//! the type system pointing out that band construction belongs at the
//! operation layer, above the predicate, not inside a function whose only
//! error is the in-band verdict.
//!
//! Naming (see [`OpenSign::named`]): a predicate's static
//! name identifies the *decision* that classified the margin, and the
//! site that asks the decision attaches it — the leaf predicate at its
//! own definition, or a caller of a shared rule, which passes its own
//! name into the rule ([`crate::period::TurnRows`]) so each site's
//! population stays separable. Composite predicates do not rename —
//! higher layers add context through their own typed error wrappers
//! (D4 ¶3), never by overwriting the name a decision was asked under.
//!
//! # Boundary and special-value semantics (f64)
//!
//! Both closures are chosen so the definite regions are exactly the
//! defined ones: `Zero` is closed at |m| = `zero` because D4 *defines*
//! coincidence as |m| ≤ ε, and the definite signs are closed at
//! |m| = `escalate` because a margin of exactly K·ε has the full designed
//! clearance. NaN margins yield [`OpenSign`] with
//! [`MarginKind::Invalid`] — a poisoned computation never takes a branch
//! (the totality/NaN policy in [`crate::real`]). Infinite margins are
//! definite (an infinite margin is maximally clear of both thresholds),
//! and both signed zeros classify as `Zero` (the sign of a floating-point
//! zero is a representation artifact, not geometry).

use core::fmt;

use crate::k_stats::one_sample;
use crate::real::Witness;
use crate::spline::SpanLocate;
use crate::told::{self, Dimension, Tell, Told};
use crate::tolerance::{Tol, eps_min};
use quantity::Notation;

/// The **default** ambiguity multiplier K = 10, re-exported from the
/// tolerance module: a band's `escalate` threshold is K times its
/// `zero` threshold (K·ε for [`Band::linear`], K·(ε/r) for
/// [`Band::angular_at`] at lever arm r).
///
/// Since M2 PR 7 (Ev-directed) K is an ε-style once-per-run
/// configured value — [`Tol::k`](crate::tolerance::Tol), overridable
/// via [`crate::tolerance::ENV_K`] — exactly the growth path this
/// constant's original doc anticipated ("piggyback on the tolerance
/// env mechanism later only if the experiments demand per-run
/// variation"). The default remains the ratified 10 (the M2 K report
/// found no empirical pressure to move it — `docs/K-REPORT.md`), and
/// that finding is **re-measured on every build by `ci.yml`'s
/// `k-lint (gate)`** rather than left as a dated observation — see
/// [`crate::tolerance::DEFAULT_K`] for the register and what fires.
pub use crate::tolerance::DEFAULT_K;

/// The definite outcome of a sign classification: which side of zero a
/// margin certifiably lies on, at the tolerance's resolution.
///
/// `Zero` is a *positive* claim of coincidence (|m| ≤ ε), not a failure
/// to decide — the failure outcome is the typed [`Indeterminate`] error.
///
/// The variant order gives a derived [`Ord`]: `Negative < Zero <
/// Positive`. This is a *post-decision* ordering — it compares
/// already-made classifications, not the scalar values behind them. It is
/// exactly the natural sign order (below zero < at zero < above zero), and
/// it is the order the monotonicity property is stated against (a larger
/// margin never classifies strictly lower). Comparing `Sign`s is never a
/// back door to comparing scalars — the scalar has already passed through
/// the [`Decide`] door and been reduced to one of three decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sign {
    /// The margin is certifiably negative: m ≤ −`escalate`.
    Negative,
    /// The margin is coincident with zero: |m| ≤ `zero`.
    Zero,
    /// The margin is certifiably positive: m ≥ `escalate`.
    Positive,
}

impl Sign {
    /// The sign of the negated margin: swaps `Negative` and `Positive`,
    /// fixes `Zero`. `sign_within(-m)` and `sign_within(m).flip()` agree
    /// whenever both are definite (under test).
    pub fn flip(self) -> Self {
        match self {
            Self::Negative => Self::Positive,
            Self::Zero => Self::Zero,
            Self::Positive => Self::Negative,
        }
    }

    /// Whether the sign is `Negative` — the boolean projection for
    /// strictly-below predicates.
    pub fn is_negative(self) -> bool {
        self == Self::Negative
    }

    /// Whether the sign is `Zero` — the boolean projection for
    /// coincidence predicates (Q1's `Result<bool, Indeterminate>` shape
    /// is `sign_within(..).map(Sign::is_zero)`).
    pub fn is_zero(self) -> bool {
        self == Self::Zero
    }

    /// Whether the sign is `Positive` — the boolean projection for
    /// strictly-above predicates.
    pub fn is_positive(self) -> bool {
        self == Self::Positive
    }

    /// The definite side, or `None` at `Zero`: where a caller that has
    /// decided a sign states its own refusal of `Zero`.
    #[must_use]
    pub fn nonzero(self) -> Option<NonzeroSign> {
        match self {
            Self::Negative => Some(NonzeroSign::Negative),
            Self::Zero => None,
            Self::Positive => Some(NonzeroSign::Positive),
        }
    }
}

/// **A definite sign**: [`Sign`] without `Zero`, what a
/// [`crate::k_stats::decide_nonzero`] decision admits and [`Sign::nonzero`]
/// reads. `Zero` is not one of its values, which is what lets a caller
/// match the gate's outcome exhaustively without an arm for an answer
/// the gate escalated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonzeroSign {
    /// The margin classified definitely positive.
    Positive,
    /// The margin classified definitely negative.
    Negative,
}

impl NonzeroSign {
    /// **The decided side's unit value**, `+1` or `−1` at `T`: the one
    /// spelling of a ±1 read off a sign already decided. Its hull twin,
    /// read off a value rather than a decision, is
    /// [`crate::Real::unit_sign`].
    #[must_use]
    pub fn unit<T: crate::Real>(self) -> T {
        match self {
            Self::Positive => T::one(),
            Self::Negative => -T::one(),
        }
    }

    /// The other side.
    #[must_use]
    pub fn flip(self) -> Self {
        match self {
            Self::Positive => Self::Negative,
            Self::Negative => Self::Positive,
        }
    }
}

impl From<NonzeroSign> for Sign {
    fn from(side: NonzeroSign) -> Self {
        match side {
            NonzeroSign::Positive => Self::Positive,
            NonzeroSign::Negative => Self::Negative,
        }
    }
}

impl fmt::Display for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Negative => "negative",
            Self::Zero => "zero",
            Self::Positive => "positive",
        })
    }
}

/// Which [`Band`] threshold a [`BandError::InvalidValue`] refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandField {
    /// The coincidence threshold (`zero`).
    Zero,
    /// The escalation threshold (`escalate`).
    Escalate,
}

impl BandField {
    /// The field's name in error messages.
    fn name(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::Escalate => "escalate",
        }
    }
}

/// Typed error from [`Band`] construction (D9: every failure is a typed
/// error, never a panic).
#[derive(Debug, Clone, Copy, PartialEq)]
// The variant roster `topo`'s sample-coverage row reads (this
// crate's `test-support` feature, test builds only).
#[cfg_attr(
    feature = "test-support",
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(BandErrorKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum BandError {
    /// A threshold of the attempted `Band` is not finite and strictly
    /// positive.
    InvalidValue {
        /// The offending threshold.
        field: BandField,
        /// The rejected value.
        value: f64,
    },
    /// The lever arm handed to [`Band::angular_at`] is not finite and
    /// strictly positive. Reported directly against the caller's input —
    /// the call site named a lever arm, so the error names that lever arm
    /// rather than the derived angular threshold ε/r it would have produced
    /// (a direct, actionable diagnostic instead of a downstream one).
    InvalidLeverArm {
        /// The rejected lever arm.
        value: f64,
    },
    /// The thresholds are individually valid but `zero` ≥ `escalate`, so
    /// the open ambiguity band (`zero`, `escalate`) is empty *over the
    /// reals* and the definite regions would meet or overlap. The band
    /// must be a nonempty open interval of real numbers — a
    /// zero-or-negative-width band is a different design (no escalation at
    /// all, or inverted) and is rejected.
    ///
    /// The nonemptiness this enforces is a statement about *real numbers*,
    /// not representable ones. `Band::new(t, t.next_up())` is accepted: at
    /// f64 the open interval `(t, t.next_up())` contains no representable
    /// value — de-facto empty at f64, so no f64 margin ever classifies as
    /// indeterminate against it — yet it is a mathematically nonempty
    /// hairline band and a principled configuration. The interval
    /// instantiation (M0 PR 4) can still be indeterminate over it: an
    /// enclosure that straddles the hairline is not a single representable
    /// point. Only the *exactly*-empty band (`zero` ≥ `escalate`, where
    /// the reals themselves offer nothing between the thresholds) is
    /// rejected here.
    Empty {
        /// The attempted coincidence threshold.
        zero: f64,
        /// The attempted escalation threshold.
        escalate: f64,
    },
}

impl BandError {
    /// What was refused, without its recourse ([`Self::recourse`]), for a
    /// holder that ends it at its own door.
    pub fn payload(&self) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| match self {
            Self::InvalidValue { field, value } => write!(
                f,
                "the band's {} threshold is {value:e}, and must be finite and positive",
                field.name()
            ),
            Self::InvalidLeverArm { value } => write!(
                f,
                "the band's lever arm is {value:e}, and must be finite and positive"
            ),
            Self::Empty { zero, escalate } => write!(
                f,
                "the band's zero threshold {zero:e} is not below its escalate threshold \
                 {escalate:e}, so the band is empty"
            ),
        })
    }

    /// The recourse of a band built by its caller, whose thresholds or
    /// lever arm the caller named.
    #[must_use]
    pub const fn recourse(&self) -> &'static str {
        match self {
            Self::InvalidValue { .. } => {
                "Recourse: for a band derived from the tolerance, set a smaller tolerance or \
                 name a longer lever arm, so that its thresholds stay finite; a band built \
                 directly wants finite, positive ones"
            }
            Self::InvalidLeverArm { .. } => {
                "Recourse: name the lever arm the decision turns on (a radius of curvature \
                 or an extent), or classify a linear margin instead"
            }
            Self::Empty { .. } => {
                "Recourse: raise the escalate threshold above the zero threshold; a band \
                 derived from the tolerance does, at every multiplier a run admits"
            }
        }
    }
}

impl fmt::Display for BandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}. {}", self.payload(), self.recourse())
    }
}

impl std::error::Error for BandError {}

/// `v` as an offer at multiplier `k`: kept where it lies above
/// [`eps_min`] of `k`, the smallest ε a run at that K admits ([`EPS_MIN`](crate::tolerance::EPS_MIN)
/// at the default K), and withheld at or below it (D4 ¶4).
fn above_floor(v: f64, k: f64) -> Option<f64> {
    (v > eps_min(k)).then_some(v)
}

/// The two thresholds a margin is classified against: `zero` (the
/// coincidence threshold — ε for a linear margin, or the derived angle ε/r
/// for an angular margin at lever arm r) and `escalate` (= K·`zero`, the
/// least clearance a definite sign requires). See the [module docs](self)
/// for what the open interval between them — the ambiguity band — means.
///
/// Thresholds are `f64` regardless of the scalar type being classified —
/// like [`Tolerance`](crate::tolerance::Tolerance), they bound margins, which are plain numbers even
/// when the geometry is evaluated at intervals or dual numbers. Units
/// are the kernel's fixed internal units (D4 ¶4): the same meters or
/// radians the margin is measured in.
///
/// The fields are private so a `Band` is valid by construction:
/// `0 < zero < escalate`, both finite, enforced by [`Band::new`] with a
/// typed [`BandError`]. Most callers want [`Band::linear`] or
/// [`Band::angular_at`], which derive the thresholds from the run's global
/// [`Tolerance`](crate::tolerance::Tolerance), or [`Band::linear_at`] for a
/// caller-named ε with the run's K; derived scales (e.g. squared-distance comparisons) go
/// through `Band::new` at the geometry layer — no convenience constructor
/// exists for them before a consumer does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    /// Coincidence threshold: |m| ≤ `zero` classifies as [`Sign::Zero`].
    zero: f64,
    /// Escalation threshold: |m| ≥ `escalate` classifies as a definite
    /// sign.
    escalate: f64,
}

/// **A band crosses a record unchanged** ([`crate::scalar_map::HoldsNoScalar`]):
/// its two thresholds are the run's tolerance, stated in `f64` whatever
/// the record's scalar, and no proof: a reading taken at one scalar is
/// read at its projection against the same band.
impl crate::scalar_map::HoldsNoScalar for Band {}

/// **What a margin is classified against** ([`Decide::sign_within`]): a
/// band, and which question is asked of it ([`Asked`]).
///
/// A [`Band`] converts to one that asks for the sign, which is what every
/// decision hands the classifier. The others have a [`Sign::Zero`] that is
/// no *within `zero`*, and nothing outside this crate builds one: each
/// constructor is this crate's, and is called by the one body of the doors
/// that ask its question, whose answers are types of their own. So no such
/// reading reaches a door whose Zero means a coincidence. The refusal each
/// ends in carries the plain [`Band`].
#[derive(Debug, Clone, Copy)]
pub struct Against {
    band: Band,
    asked: Asked,
}

/// What is asked of a margin read against a band ([`Against`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    /// Its sign: the band stands on both sides of zero.
    Sign,
    /// Whether it is not negative (DESIGN `[verdicts.bound]`): it holds
    /// where no member is more than `zero` below zero and fails where every
    /// member is `escalate` or more below it, so the band stands on the
    /// failing side alone, and where it leaves the sign open on the allowed
    /// side the classifier answers [`Sign::Zero`]: *not past the bound*.
    Claim,
    /// Whether it lies past the band (DESIGN `[verdicts]`): where every
    /// member is short of `escalate` the classifier answers
    /// [`Sign::Zero`], *not past the band*, wherever in it they lie, so
    /// only an enclosure across the band's edge is open.
    Past,
    /// Whether a lower bound on a distance lies past the band (DESIGN
    /// `[verdicts.apart]`): where every member is short of `escalate`, by
    /// however much, the classifier answers [`Sign::Zero`], *not shown
    /// apart*. A lower bound may lie any way below zero, which says no more
    /// than a zero does.
    Apart,
    /// Which side of the band it lies on, if either, for a pick off the
    /// record ([`crate::k_stats::Pick`]): read as its sign is, and a zero
    /// needs no proof, since a pick takes a zero as it takes an undecided
    /// margin, a tie by the caller's rule. The two readings differ at
    /// [`crate::Sym`] alone, which asks a pick no identity test
    /// ([`crate::sym::Asks::Pick`]).
    Pick,
    /// Its sign, by a caller that keeps the proof of a zero
    /// ([`crate::k_stats::ProofSought`]): read as its sign is, and a zero
    /// that the number decides is put to every attempt that might prove it.
    /// It differs from [`Asked::Sign`] at [`crate::Sym`] alone.
    KeptProof,
}

impl From<Band> for Against {
    fn from(band: Band) -> Self {
        Self {
            band,
            asked: Asked::Sign,
        }
    }
}

impl Against {
    /// A claim that the margin is not negative, read against `band`
    /// ([`decide_bound`](crate::k_stats::decide_bound)'s).
    pub(crate) const fn a_claim(band: Band) -> Self {
        Self {
            band,
            asked: Asked::Claim,
        }
    }

    /// Whether the margin lies past `band`
    /// ([`decide_past`](crate::k_stats::decide_past)'s).
    pub(crate) const fn past(band: Band) -> Self {
        Self {
            band,
            asked: Asked::Past,
        }
    }

    /// Whether a lower bound on a distance lies past `band`
    /// ([`decide_apart`](crate::k_stats::decide_apart)'s).
    pub(crate) const fn apart(band: Band) -> Self {
        Self {
            band,
            asked: Asked::Apart,
        }
    }

    /// Which side of `band` the margin lies on, for a pick off the record
    /// ([`respell`](crate::k_stats::respell)'s and
    /// [`steer`](crate::k_stats::steer)'s).
    pub(crate) const fn a_pick(band: Band) -> Self {
        Self {
            band,
            asked: Asked::Pick,
        }
    }

    /// The margin's sign, by a caller that keeps the proof of a zero
    /// ([`decide_keeping_proof`](crate::k_stats::decide_keeping_proof)'s and
    /// [`decide_measured_keeping_proof`](crate::k_stats::decide_measured_keeping_proof)'s).
    pub(crate) const fn keeping_proof(band: Band) -> Self {
        Self {
            band,
            asked: Asked::KeptProof,
        }
    }

    /// Whether the caller keeps the proof of a zero.
    pub(crate) fn keeps_the_proof(self) -> bool {
        self.asked == Asked::KeptProof
    }

    /// Whether this asks for a pick's side.
    pub(crate) fn asks_a_pick(self) -> bool {
        self.asked == Asked::Pick
    }

    /// The band.
    pub(crate) const fn band(self) -> Band {
        self.band
    }

    /// Whether this asks if the margin lies past the band.
    #[cfg(feature = "probe")]
    pub(crate) fn asks_past(self) -> bool {
        self.asked == Asked::Past
    }

    /// Whether this asks if a lower bound lies past the band.
    #[cfg(feature = "probe")]
    pub(crate) fn asks_apart(self) -> bool {
        self.asked == Asked::Apart
    }

    /// **Whether a margin whose members run from `lo` to `hi`, its sign
    /// open, answers what this asks** with [`Sign::Zero`].
    pub(crate) fn answered_over(self, lo: f64, hi: f64) -> bool {
        match self.asked {
            Asked::Sign | Asked::Pick | Asked::KeptProof => false,
            Asked::Claim => lo >= -self.band.zero,
            Asked::Past => -self.band.escalate < lo && hi < self.band.escalate,
            Asked::Apart => hi < self.band.escalate,
        }
    }
}

/// **A width the run's tolerance fixes**: a band's zero or its
/// escalation ([`Band::zero_width`], [`Band::escalate_width`]), the box
/// it scales ([`Band::stored_extent_width`]), the
/// run's ε ([`BandWidth::of_eps`]), or a combination of those with
/// numbers the source wrote. The door a band enters a scalar by
/// (the crate README, DL5.2). By type it is made only of a [`Band`]
/// or a [`Tol`], and its one scale is a [`crate::Lit`]. That is all the
/// type holds: a `Band` built or padded from a computed `f64`
/// ([`Band::new`], [`Band::padded`]) has that number as its width, and
/// nothing checks where a band's thresholds came from.
///
/// Its arithmetic is `f64`'s, in the order written, so a combination
/// has the bits the same expression over `f64` thresholds has.
///
/// What [`BandWidth::at`] is at each scalar: the width at `f64`, its
/// point at an enclosure scalar, a literal at [`crate::Sym`] (the
/// tolerance is the run's, the same at every valuation of the
/// document's unknowns), and a zero tangent at a dual (no parameter of
/// the model moves the tolerance).
///
/// ```compile_fail,E0423
/// let _ = geom_core::BandWidth(1e-9);
/// ```
///
/// ```compile_fail,E0308
/// use geom_core::{Band, Tol};
/// let band = Band::linear(Tol::witness()).unwrap();
/// let computed: f64 = band.zero() * 3.0;
/// let _ = band.zero_width().times(computed);
/// ```
///
/// ```
/// use geom_core::{Band, Tol, lit};
/// let band = Band::linear(Tol::witness()).unwrap();
/// let pad = band.escalate_width() + band.zero_width().times(lit!(2.0));
/// assert_eq!(pad.get(), band.escalate() + 2.0 * band.zero());
/// assert_eq!(pad.at::<f64>(), pad.get());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct BandWidth(f64);

impl BandWidth {
    /// The run's ε as a width.
    #[must_use]
    pub fn of_eps(tol: Tol) -> Self {
        Self(tol.eps())
    }

    /// The width in metres, for what decides at `f64` (a box pad, a
    /// floor).
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }

    /// `k` widths.
    #[must_use]
    pub fn times(self, k: crate::Lit) -> Self {
        Self(k.get() * self.0)
    }

    /// The width at the scalar `T`.
    #[must_use]
    pub fn at<T: crate::Real>(self) -> T {
        // from_f64: door — the band door's one step: a BandWidth, built only from a Band or the
        //   run's Tol
        T::from_f64(self.0)
    }
}

impl core::ops::Add for BandWidth {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl core::ops::Sub for BandWidth {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Band {
    /// **The least band**: its zero and its escalation the two least
    /// positive `f64`s, so a margin reads its sign alone (any nonzero
    /// value past them), as an exact comparison would, while an enclosure
    /// that straddles zero still escalates. The one home of the band a
    /// heuristic's choice or an exact order is decided on.
    #[must_use]
    pub const fn least() -> Self {
        Self {
            zero: f64::from_bits(1),
            escalate: f64::from_bits(2),
        }
    }

    /// **The rounding band**: the band a dimensionless quantity computed in
    /// a few correctly rounded steps of unit inputs is decided in, its
    /// zero the rounding such a chain carries ([`crate::rounding_charge`]
    /// of one, sixteen half-ulps) and its escalation twice that. A value
    /// below it is rounding alone; the one home of that judgement for a
    /// sine or a cosine read off unit directions (a reference's tilt off
    /// an axis, a tangent's off a radius), which the metre band does not
    /// measure and the least band admits as noise.
    #[must_use]
    pub fn rounding() -> Self {
        let zero = crate::rounding_charge(1.0_f64);
        Self {
            zero,
            escalate: 2.0 * zero,
        }
    }

    /// Validates and constructs a band with the given thresholds.
    ///
    /// # Errors
    ///
    /// - [`BandError::InvalidValue`] if a threshold is not finite and
    ///   strictly positive (checked `zero` first, then `escalate`).
    /// - [`BandError::Empty`] if `zero` ≥ `escalate` — the ambiguity band
    ///   must be a nonempty open interval.
    pub fn new(zero: f64, escalate: f64) -> Result<Self, BandError> {
        if !(zero.is_finite() && zero > 0.0) {
            return Err(BandError::InvalidValue {
                field: BandField::Zero,
                value: zero,
            });
        }
        if !(escalate.is_finite() && escalate > 0.0) {
            return Err(BandError::InvalidValue {
                field: BandField::Escalate,
                value: escalate,
            });
        }
        if zero >= escalate {
            return Err(BandError::Empty { zero, escalate });
        }
        Ok(Self { zero, escalate })
    }

    /// **The band a certified enclosure's sign alone is read against**:
    /// zero at the smallest normal `f64` and escalation at twice it, so
    /// an [`Interval`](crate::interval::Interval) wholly on one side of
    /// zero decides that side, one holding zero is indeterminate, and
    /// nothing in between is held against a tolerance. For a sign the
    /// design certifies by its enclosure alone, never against the run's
    /// band (D10: a shell's role and a solid's orientation off the sign
    /// of its volume, where no ray reads). Not a tolerance: no recourse
    /// offers to tighten below a margin read against it.
    #[must_use]
    pub const fn enclosure_sign() -> Self {
        Self {
            zero: f64::MIN_POSITIVE,
            escalate: 2.0 * f64::MIN_POSITIVE,
        }
    }

    /// **The tolerance below which `margin` is decided**, `|m|/K`: below
    /// it the band's escalation edge falls under `|m|`. The one home of
    /// the value every sized recourse offers to tighten below
    /// ([`MarginDiag::sized_recourse`]) and of every reader that checks
    /// an offer against its margin.
    #[must_use]
    pub fn tolerance_deciding(self, margin: f64) -> f64 {
        margin.abs() / self.k()
    }

    /// **The tolerance a refusal of `margin` offers to tighten below**,
    /// or `None` where it offers none because that tolerance
    /// ([`Band::tolerance_deciding`]) is no larger than [`EPS_MIN`](crate::tolerance::EPS_MIN): "below
    /// it" would ask for an ε no run admits (D4 ¶4). The one home of the
    /// floor rule for a point margin a decision passes on; readers that
    /// predict an ending ask this rather than restating the comparison.
    ///
    /// The value is the one the sentence names: the deciding tolerance
    /// as an offered bound is told ([`Told::at_most`]), on the grid and
    /// not above it, so every tolerance below the spelling decides the
    /// margin, and above the least ε a run at this band's K admits, so
    /// one below the spelling exists.
    #[must_use]
    pub fn offer_deciding(self, margin: f64) -> Option<f64> {
        self.offer_told(margin)?.spelled()
    }

    /// [`Band::offer_deciding`]'s tolerance as the sentence tells it:
    /// an offered bound, which every ending that names it writes.
    fn offer_told(self, margin: f64) -> Option<Told> {
        let k = self.k();
        let bound = above_floor(self.tolerance_deciding(margin), k)?;
        Some(
            Told::at_most_reading(
                told::Reading::value(bound),
                Dimension::Length,
                Some(eps_min(k).next_up()),
            )
            .of_the_tolerance(),
        )
    }

    /// The band for **linear** margins (meters): (ε, K·ε) from the run's
    /// global [`Tolerance`](crate::tolerance::Tolerance) (its ε and its K).
    ///
    /// Call this once at operation entry, not inside a predicate: the
    /// operation's error enum absorbs the [`BandError`] via `?`, and the
    /// resulting `Band` is passed down to [`Decide::sign_within`] (see the
    /// calling-convention section of the [module docs](self)).
    ///
    /// # Errors
    ///
    /// [`BandError::InvalidValue`] on `escalate` when K·ε overflows to
    /// infinity: the run's ε is within a factor K of `f64::MAX`, the top
    /// of the range [`Tolerance`](crate::tolerance::Tolerance) admits,
    /// and unreachable for any physically meaningful tolerance (D4 ¶4's
    /// session box is 1 km, ε ≈ 1e-9). The repair is a smaller ε.
    ///
    /// [`BandError::Empty`] is not reached: K is above
    /// [`K_FLOOR`](crate::tolerance::K_FLOOR), and such a K takes no
    /// positive ε, subnormal or not, back onto itself.
    ///
    /// The residue is a typed error, not a panic and not a silently
    /// invalid band (D9).
    ///
    /// **This is the one home of that derivation.** The refusals that
    /// carry a [`BandError`] outward cite it rather than restating it;
    /// a second copy is a second thing to keep true, and the arithmetic
    /// here is pinned by `geom-core`'s `tests/band_tolerance.rs`.
    pub fn linear(tol: Tol) -> Result<Self, BandError> {
        Self::linear_at(tol, tol.eps())
    }

    /// The band for a **linear** margin at an ε the caller names: (ε,
    /// K·ε) for the given ε and the run's K.
    ///
    /// The difference from [`Band::linear`] is which half comes from the
    /// run. `linear` takes both halves from the committed
    /// [`Tolerance`](crate::tolerance::Tolerance); this takes only the
    /// **K**, and the coincidence threshold is the one handed in. That is
    /// what a suite pinning its own ε — a bisection variable, an ε
    /// ladder, a fixed scale a row is about — needs while still
    /// escalating the way the run does: K is the run's escalation policy,
    /// not a property of the scale being probed, and `CAD_AMBIGUITY_K`
    /// sets it to any K above [`K_FLOOR`](crate::tolerance::K_FLOOR), so
    /// a literal multiplier beside a chosen ε pins
    /// the row to one K rather than to the run's.
    ///
    /// It is exactly `Band::new(eps, tol.k() * eps)` — same product, same
    /// bits — with the K-coupling named once instead of at each site. A
    /// band at a scale that is **not** K·ε (a squared-distance
    /// comparison, a deliberately fixed ratio) still goes through
    /// [`Band::new`]; this door is only for the run's K.
    ///
    /// **`#[doc(hidden)]`: an INSTRUMENT, not a door**, on
    /// `geom-brep`'s `offset_fit` precedent for the same `_at` shape —
    /// *"the `_at` form takes a chosen target and is `#[doc(hidden)]`,
    /// because it is an INSTRUMENT rather than a door"*. The reason
    /// carries across exactly: naming your own ε beside the run's is
    /// what D4 ¶1's witness rule exists to stop in production code, and
    /// a documented door invites it. Every consumer is a test pinning a
    /// scale its row is about (`grep -rn linear_at crates` lists them).
    /// It stays `pub`
    /// because those suites are outside this crate; a production caller
    /// that wants a band wants [`Band::linear`].
    ///
    /// # Errors
    ///
    /// The arm [`Band::linear`] documents, read at the given ε rather
    /// than the run's — [`BandError::InvalidValue`] on `escalate` if
    /// K·`eps` overflows — plus one `Band::linear` cannot have:
    /// [`BandError::InvalidValue`] on `zero` if `eps` is not itself
    /// finite and strictly positive. The run's ε is validated at commit;
    /// this one is the caller's and is validated here.
    #[doc(hidden)]
    pub fn linear_at(tol: Tol, eps: f64) -> Result<Self, BandError> {
        Self::from_thresholds(eps, tol.k())
    }

    /// The band for an **angular** margin (radians) at a named lever arm
    /// `lever_arm` (meters). The coincidence threshold is the angle
    /// θ = ε/`lever_arm` — the angle whose induced displacement
    /// d = `lever_arm`·θ equals the run's linear tolerance ε — and
    /// `escalate` = K·θ as for every band.
    ///
    /// There is no global angular tolerance (D4 ¶1, as revised 2026-07-16):
    /// an angle only means something through the displacement it induces at
    /// a length scale, so the threshold is always derived per predicate from
    /// ε and the lever arm the decision actually turns on — name that arm at
    /// the call site. Canonical choices:
    ///
    /// - **Tangency classification** — the local radius of relative
    ///   curvature 1/κ_rel: the arm over which the surfaces' tangent
    ///   directions are being compared.
    /// - **Parallelism decisions** — the face extent: the largest in-plane
    ///   distance over which an angular error accumulates into a gap.
    /// - **Conservative universal arm** — the session-box extent (D4 ¶4,
    ///   [`SESSION_BOX_EXTENT`](crate::tolerance::SESSION_BOX_EXTENT)):
    ///   the largest lever arm anything in the model can have, giving the
    ///   tightest angular threshold that is always safe.
    ///
    /// Constructed once at operation entry, like [`Band::linear`] — see
    /// that method and the calling-convention section of the [module
    /// docs](self).
    ///
    /// # Errors
    ///
    /// - [`BandError::InvalidLeverArm`] if `lever_arm` is not finite and
    ///   strictly positive — validated **first**, before ε is even read, so
    ///   the error names the actual input rather than a derived threshold.
    /// - Otherwise the [`BandError`] from [`Band::new`] over the derived
    ///   threshold θ = ε/`lever_arm`, in two reachable forms. The arm
    ///   is a **caller argument** supplied per predicate, not a
    ///   once-per-run configuration, so both are reachable at an
    ///   ordinary run ε by naming an extreme arm:
    ///   - [`BandError::InvalidValue`] on `zero` if θ overflows to
    ///     infinity, at a `lever_arm` below ε/`f64::MAX`. The repair is
    ///     the arm, not ε. θ never rounds to 0 at a run's ε: that needs
    ///     `lever_arm` ≥ ε·2¹⁰⁷⁵, past `f64::MAX` for every ε a run
    ///     admits, each at least its K's
    ///     [`eps_min`], never below a
    ///     coordinate's spacing at the box edge.
    ///   - [`BandError::InvalidValue`] on `escalate` if θ is finite but
    ///     K·θ overflows — the same overflow residue [`Band::linear`]
    ///     documents, reached here through a tiny arm rather than a huge ε.
    ///
    /// Each is a typed error rather than a silently invalid band.
    pub fn angular_at(tol: Tol, lever_arm: f64) -> Result<Self, BandError> {
        if !(lever_arm.is_finite() && lever_arm > 0.0) {
            return Err(BandError::InvalidLeverArm { value: lever_arm });
        }
        Self::linear_at(tol, tol.eps() / lever_arm)
    }

    /// The pure scaling policy behind all three tolerance-coupled
    /// constructors: the band (t, k·t) for a coincidence threshold t and
    /// multiplier k. It takes k as a number rather than off a witness,
    /// which is what makes the scaling testable without the global
    /// `OnceLock` (the funnel-test discipline in `crate::tolerance`);
    /// [`Band::linear_at`] is this with k read off the run.
    fn from_thresholds(zero: f64, k: f64) -> Result<Self, BandError> {
        Self::new(zero, k * zero)
    }

    /// The coincidence threshold: margins with |m| ≤ `zero` classify as
    /// [`Sign::Zero`]. Finite and strictly positive by construction.
    pub fn zero(self) -> f64 {
        self.zero
    }

    /// The escalation threshold: margins with |m| ≥ `escalate` classify
    /// as a definite sign. Finite and strictly greater than
    /// [`Band::zero`] by construction.
    pub fn escalate(self) -> f64 {
        self.escalate
    }

    /// The band's `K`: its escalation threshold in zero thresholds,
    /// `escalate / zero`.
    #[must_use]
    pub fn k(self) -> f64 {
        self.escalate / self.zero
    }

    /// [`Band::zero`] as the width a scalar enters it by
    /// ([`BandWidth`]).
    #[must_use]
    pub fn zero_width(self) -> BandWidth {
        BandWidth(self.zero)
    }

    /// [`Band::escalate`] as the width a scalar enters it by
    /// ([`BandWidth`]).
    #[must_use]
    pub fn escalate_width(self) -> BandWidth {
        BandWidth(self.escalate)
    }

    /// **The half-extent of the box a carrier's stored extent is asked
    /// against** at this band's `(ε, K)`
    /// ([`crate::tolerance::stored_extent_bound`], the one formula), as a
    /// width: a length the band alone fixes, so a margin against it is a
    /// function of the extent alone at every scalar ([`BandWidth::at`]),
    /// as one against the session box is ([`Lever::session_box`]).
    #[must_use]
    pub fn stored_extent_width(self) -> BandWidth {
        BandWidth(crate::tolerance::stored_extent_bound(self.zero, self.k()))
    }

    /// **The band read about a point known only within `pad` metres** of
    /// the one the reading is about: both thresholds moved out by `pad`,
    /// so a length that moves by at most `pad` with the point decides
    /// nothing the true point's reading would not.
    ///
    /// # Errors
    ///
    /// [`Band::new`]'s, for a `pad` that is negative or not finite.
    pub fn padded(self, pad: f64) -> Result<Self, BandError> {
        if !(pad.is_finite() && pad >= 0.0) {
            return Err(BandError::InvalidValue {
                field: BandField::Zero,
                value: pad,
            });
        }
        Self::new(self.zero + pad, self.escalate + pad)
    }

    /// **The band one K-step finer**, `(ε/K, ε)` for this band's
    /// `(ε, K·ε)`: a length decided Zero in it lies within the `ε/K`
    /// share of this band's zero, and one decided past it reaches that
    /// zero itself. Where `ε/K` underflows to zero (a subnormal band or
    /// an unbounded `K`, which no run's is) it is [`Band::least`], the
    /// finest band there is: a length decided Zero there is zero to the
    /// last subnormal.
    #[must_use]
    pub fn a_step_finer(self) -> Self {
        Self::new(self.zero / self.k(), self.zero).unwrap_or(Self::least())
    }
}

/// **A verdict's lever arm**: the length at which a dimensionless
/// reading (a sine, a cosine, an angle between directions) displaces the
/// geometry it governs, the arm of [`Margin::levered`]
/// (`crates/geom-core/README.md`, "Levers and extents").
///
/// It is built from its sources, each named at construction:
///
/// - a read of the consumed extent (`geom_brep::Reach` and its ball
///   payload `ExtentBall`, its `lever_from` and the two-sided
///   `LeverBounds`), the one place a length taken from consumed geometry
///   becomes an arm;
/// - a curvature arm, read off the carrier it bends with
///   (`geom_brep::curvature_arm`'s readers, which take the surface, the
///   circle or the curve);
/// - the session box, [`Lever::session_box`], where no geometry is in
///   hand.
///
/// A rate is not a lever: a parameter span crosses to metres through
/// [`Margin::metered`] or [`Margin::metered_sup`], and a reciprocal arm
/// through [`Margin::levered_inv`].
///
/// **What holds this, and what does not.** The field is private to
/// this module, so a lever is built only through the doors here. Two
/// gates hold the doors that take a bare length, by name.
/// `scripts/gates/lever-sources.sh`: the extent's own door
/// ([`Lever::of_consumed_extent`]) is read only in the extent's home,
/// and the escape hatch for an arm that fits no source
/// ([`Lever::unsourced`]) and a test's fixture length
/// ([`fixture_lever`]) are counted with their reasons.
/// `scripts/gates/lever-doors.sh`: the bare curvature doors
/// ([`Lever::curvature_radius`], [`Lever::within_curvature`]) are read
/// only in the curvature home, and with the extent's named doors that
/// take a caller's point or number they stand elsewhere at pins, per
/// file and door, that only fall.
///
/// That is a ratchet on those doors' names, not the rule itself. A
/// function that wraps a pinned site, geometry a caller builds by hand
/// (a carrier, a span, a cover) and the point a lever is read from all
/// carry a caller's length to an arm with no gate seeing it; review
/// holds those.
///
/// Reading the arm back as a length ([`Lever::length`]) is the exit, not
/// an entrance. [`Lever::max`] folds two reads into a read of their
/// union; [`Lever::min`] keeps the shorter of two arms.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, crate::MapScalar)]
pub struct Lever<T>(T);

/// **A fixture's length as a lever arm**: a test's arm with no geometry
/// behind it (a hand-stated row, a probe at a stated scale). The one
/// door for it, read as `test_support::fixture_lever` and counted by
/// `scripts/gates/lever-sources.sh`; production code builds its levers
/// from their sources. It stands here because [`Lever`]'s field is
/// private to this module.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn fixture_lever<T: crate::real::Real>(length: T) -> Lever<T> {
    Lever(length)
}

impl Lever<f64> {
    /// **This arm without its sign**: the length it levers by. A lever
    /// arm's sign is no part of the displacement it scales.
    #[must_use]
    pub fn magnitude(self) -> Self {
        Self(self.0.abs())
    }

    /// This arm, a bound, among [`Held`] numbers at `T`.
    #[must_use]
    pub fn held_bound<T: crate::real::Real>(self) -> Lever<Held<T>> {
        Lever(Held::bound(self.0))
    }
}

impl From<Lever<f64>> for ArmEnds {
    /// One number for every member.
    fn from(arm: Lever<f64>) -> Self {
        Self::new(arm, arm)
    }
}

impl<T: crate::real::Real> Lever<T> {
    /// **A curvature arm read as its radius**: a principal radius of
    /// curvature `1/κ` the carrier states in closed form (a sphere's or a
    /// cylinder's radius, a torus tube's — its meridians' — radius, a
    /// cone's radial distance, `f64::MAX` for a plane). It is the arm of a
    /// turn along that principal section, not a bound on every curvature
    /// (a fat torus bends harder along its inner equator). The curvature
    /// home's door (`geom_brep::curvature_arm`), whose readers take the
    /// carrier: `scripts/gates/lever-doors.sh` holds every other
    /// reference. Public because that home is in another crate;
    /// `doc(hidden)` keeps it off the rendered page and is no privacy.
    #[doc(hidden)]
    #[must_use]
    pub fn curvature_radius(radius: T) -> Self {
        Self(radius)
    }

    /// **This arm, no longer than the curvature arm `1/κ`**: the lesser
    /// of the two, spelled `arm / max(1, κ·arm)` so a flat pair (`κ = 0`)
    /// reads the arm and poison stays poison. Held as
    /// [`Self::curvature_radius`] is: a caller reaches it through
    /// `geom_brep::within_carrier_bend`.
    #[doc(hidden)]
    #[must_use]
    pub fn within_curvature(self, kappa: T) -> Self {
        Self(self.0 / T::one().max(kappa * self.0))
    }

    /// **The session box's extent**, the conservative universal arm
    /// where no geometry is in hand (DESIGN `[tolerance.epsilon]`).
    #[must_use]
    pub fn session_box() -> Self {
        Self(T::from_f64(crate::tolerance::SESSION_BOX_EXTENT))
    }

    /// **The session box's far distance from `at`**: the box's corners
    /// stand `√3` of its half side from the world's origin, and `at` its own
    /// distance from there, so no point of the box is farther from it than
    /// the two together. The arm of a tilt whose datum is read at `at` and
    /// whose verdict is used over the whole box; [`Self::session_box`] is
    /// the half side, short of the corners.
    ///
    /// [`crate::tolerance::session_box_reach_from`] is the same length as a
    /// stated `f64` bound, rounded up, from a distance.
    #[must_use]
    pub fn session_box_from(at: crate::Point3<T>) -> Self {
        let corner = Self::session_box().0 * T::integer(3).sqrt();
        Self(corner + (at - crate::Point3::origin()).norm())
    }

    /// **The consumed extent's door**: a length the extent's home read
    /// off consumed geometry. Not a door for anything else, which
    /// `scripts/gates/lever-sources.sh` holds: its references stand in
    /// `geom_brep`'s extent home and at the one bounded carrier minted
    /// below it.
    #[doc(hidden)]
    #[must_use]
    pub fn of_consumed_extent(length: T) -> Self {
        Self(length)
    }

    /// **An arm that fits no source**: a length a call site levers at
    /// that is not a read of the consumed extent, a curvature arm or the
    /// session box. Each reference carries its reason and is counted per
    /// file by `scripts/gates/lever-sources.sh`.
    #[doc(hidden)]
    #[must_use]
    pub fn unsourced(length: T) -> Self {
        Self(length)
    }

    /// This arm among [`Held`] numbers, **where it is a reading**; an `f64`
    /// arm that is a bound goes in by [`Lever::held_bound`]. At `f64` the
    /// types do not tell the two apart, and a bound taken here has its
    /// refusal marked final.
    #[must_use]
    pub fn held_read(self) -> Lever<Held<T>> {
        Lever(Held::read(self.0))
    }

    /// **This arm on the `Interval` lane**, its length carried through
    /// the one certified crossing ([`crate::Interval::from_certified`]):
    /// the arm a verdict kept at the body's scalar, read by a question
    /// asked in enclosures. The source is the arm's own and the crossing
    /// is fixed here, so no caller can state a length of its own through
    /// it. The enclosure's lower end is then the arm from below, which
    /// is the end a definite reading levered at it is decided on.
    #[must_use]
    pub fn certified(self) -> Lever<crate::Interval>
    where
        T: crate::CertifiedBounds,
    {
        Lever(crate::Interval::from_certified(self.0))
    }
}

impl<T: Arithmetic> Lever<T> {
    /// The arm as a length.
    #[must_use]
    pub fn length(self) -> T {
        self.0
    }

    /// The larger of two arms: a read of the union of their extents
    /// where both are read from one pivot. Read each from its own point
    /// and the union's reach is across both, which this does not bound.
    /// Poison propagates ([`Real::max`](crate::real::Real::max)).
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self(Arithmetic::max(self.0, other.0))
    }

    /// The lesser of two arms: the shorter scale a reading is metered at
    /// (an extent capped by a curvature arm, the nearer of two faces'
    /// extents). It is a read of neither extent's union. Poison
    /// propagates.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(Arithmetic::min(self.0, other.0))
    }
}

/// A Margin is dimensionally a length, minted only through the blessed
/// doors.
///
/// The margin is a **length** in the kernel's internal metres — the
/// point deviation from specified geometry — *by signature* (D4's
/// margin dimensional convention, clause (i), RATIFIED 2026-08-05).
///
/// Erased at compile time: **no dimension algebra, no generic dimension
/// parameter**. Most kernel functions are single-kind per argument, so
/// the annotation is a signature fact, not a genericity layer; the
/// vector/linalg interior stays bare `T`. The typed surface is exactly
/// the classify seam ([`crate::k_stats::decide`] and each crate's thin
/// funnel wrappers): every margin the K-telemetry recorder sees is a
/// `Margin` by construction, read in `T` alone (`Margin<T>`) or carrying
/// an `f64` bound (`Margin<T, Allowance>`).
///
/// The only constructors are the blessed doors below. Each door's doc
/// states the dimensional argument it makes explicit at the call site;
/// choosing the door IS the site's dimension proof (the per-row
/// arguments live in `docs/predicate-dimension-audit.md`). A margin no
/// door honestly fits is a **finding** — a ledger row — never a cast:
/// there is deliberately no raw construction door.
///
/// The doors compute nothing beyond the single operation they name
/// (a product, a norm, a quotient), so wrapping an existing margin
/// expression through its door is bit-identical to the bare
/// expression — the K-telemetry margin stream is unchanged by
/// construction (the rollout's acceptance).
///
/// **A bound decided against is never a `T` a caller holds** (the crate
/// README, DL5.2). A margin built from an `f64` bound (a floor, a
/// supremum, a rounding pad, an arm read off a bracket) carries it as its
/// [`Allowance`], the second parameter; `()` there is a margin read in
/// `T` alone. Which of the two a margin is, is a fact of its type, never
/// of the bound's value: a margin with no bound to carry is not one with
/// a bound of zero, which nothing proves zero. The bound stays `f64` until
/// the decision, which forms the margin in the run's scalar, reading the
/// bound at its number over a box; the `T` it forms is the decision's and
/// reaches no caller. A margin carrying a bound has no [`Margin::value`] exit.
///
/// **A bound formed in `T`** (the hull of a form's coefficients over a
/// stretch) is a margin whose second parameter is [`HullBound`]
/// ([`Margin::hull_bound`]), decided by [`Decide::hull_bound_within`].
///
/// **A bound that meets several readings** before the decision does so in
/// [`Held`], whose margins ([`Margin::held`]) carry whether one went in.
#[derive(Debug, Clone, Copy)]
pub struct Margin<T, A = ()> {
    reading: T,
    terms: A,
}

/// **The `f64` term of a margin built from a bound.** Minted only by
/// [`Margin`]'s doors that take an `f64`, here; no accessor hands it out,
/// so nothing outside this module can apply one to a `T`.
///
/// **What a caller of any of those doors owes**: the bound holds at every
/// member of the box the reading speaks for, not at the nominal alone, and
/// an arm holds in the direction it decides (one no shorter than a member's
/// settles that member's zero, and only one no longer settles its sign).
///
/// **And which way the bound goes on a smaller box**, which says whether a
/// refusal under it can be final. One that may shrink there, down to zero,
/// and never grows (a pad, a supremum, a reach) goes in by [`Margin::less`]
/// or a reach's own doors, and [`Allowance::no_smaller_bound_decides`] reads
/// it. One that may move either way (an enclosure's lower end, a position, a number a
/// certificate drew) goes in by [`Margin::less_unsettled`], under which no
/// refusal is final.
#[derive(Debug, Clone, Copy)]
pub struct Allowance(Term);

/// What a bound does to the margin's reading.
#[derive(Debug, Clone, Copy)]
enum Term {
    /// `reading − bound`.
    Less(f64),
    /// `reading − bound`, the bound one a smaller box may move either way.
    LessUnsettled(f64),
    /// `reading − bound`, where only the part `reach` of the bound may
    /// shrink with the box, and the rest is a room that it leaves.
    LessInRoom {
        /// The whole bound.
        bound: f64,
        /// Its part that may shrink, on the bound's side.
        reach: f64,
    },
    /// `max(reading − bound, 0)`: a lower bound on a distance, which a
    /// bound that lowers it past zero leaves saying nothing.
    LessFloored(f64),
    /// `reading · scale`.
    Scale(f64),
    /// A floor by itself, with no `T` operand: the reading is unread. Read
    /// for whether it shows two things apart ([`BoundRead`]).
    Floor(f64),
}

/// **A margin's bound, on its way into the decision that reads it**
/// ([`crate::Real::from_bound`]). Minted only by [`Allowance::apply`],
/// [`TwoEnds`], [`Margin::between_with_identity`] and [`Held::bound`],
/// none of which hands out the scalar it forms, so a scalar's `from_bound`
/// has no other caller.
#[derive(Debug, Clone, Copy)]
pub struct HeldBound(f64);

impl HeldBound {
    /// The bound, for a scalar's `from_bound`.
    pub(crate) const fn get(self) -> f64 {
        self.0
    }
}

impl Allowance {
    /// **The margin, formed in `T`**: the reading with the bound entered
    /// through [`crate::Real::from_bound`] and combined as its term
    /// says. Its callers are this module's decision ([`MarginTerms`]) and
    /// [`Margin::at_f64`], which reads the concrete `f64`; the `T` is
    /// decided and dropped.
    ///
    /// **A bound is one number for the whole box.** At a dual it is a
    /// constant, at `Interval` the point, and at `Sym` a number the
    /// identity test takes as an unknown, so no margin is proved zero
    /// over a bound it subtracts, while a read over the box takes it at its
    /// point. So the read door reads the margin's expression where the
    /// reading moves (E12: an expression gives no enclosure only where it
    /// holds a value found by iteration, and a bound is none), on the
    /// number the interval already takes the bound at.
    fn apply<T: crate::real::Real>(self, reading: T) -> T {
        let lift = |b| T::from_bound(HeldBound(b));
        match self.0 {
            Term::Less(bound) | Term::LessUnsettled(bound) | Term::LessInRoom { bound, .. } => {
                reading - lift(bound)
            }
            Term::LessFloored(b) => (reading - lift(b)).max(T::zero()),
            Term::Scale(s) => reading * lift(s),
            Term::Floor(b) => lift(b),
        }
    }

    /// **Whether a margin in band at this bound is in band at every bound
    /// from zero to it**, on the same side: `at` its enclosure. A sliver is
    /// final only where no smaller box could decide it. A bound read off an
    /// enclosure shrinks with the box, so a margin in band at it can still
    /// decide on a smaller one; staying in band at every smaller bound is
    /// how the final ones are told today.
    ///
    /// For example, at ε = 1 nm and `K·ε` = 10 nm, 13.1 nm less
    /// `10·y·(1 − y)` nm. Over `y ∈ [0, 1]` the bound's interval ends at
    /// 10 nm and the margin reads 3.1 nm, in the band; over any sixteenth
    /// it ends under 2.9 nm, and the margin is decided positive.
    ///
    /// A refusal that is not final costs splits: a true near-coincidence
    /// under a scaled margin, a floor alone, or a bound larger than the
    /// band is split to the drive's budget and reported as a spent one.
    ///
    /// The margin runs one way in the bound, so its two ends hold what
    /// lies between. At a bound of zero a difference is its reading, which
    /// is the margin with the bound put back; a scaled margin and a floor
    /// alone are zero there, in no band. The sums round to nearest: the
    /// band's edges are `f64`s, so a sum that reaches one rounds to it or
    /// past it.
    fn no_smaller_bound_decides(self, at: MarginDiag, band: Band) -> bool {
        let Reading::Enclosure { lo, hi, .. } = at.0 else {
            return false;
        };
        // What may go to zero with the box, which a room does not.
        let b = match self.0 {
            Term::Less(b) | Term::LessFloored(b) | Term::LessInRoom { reach: b, .. } => b,
            Term::LessUnsettled(_) | Term::Scale(_) | Term::Floor(_) => return false,
        };
        let (lo0, hi0) = (lo + b, hi + b);
        if lo > 0.0 {
            band.zero() < lo0 && hi0 < band.escalate()
        } else {
            -band.escalate() < lo0 && hi0 < -band.zero()
        }
    }
}

/// **The mark of a margin decided as a bound, by no proof**
/// ([`Margin::hull_bound`]). Its reading is an end of a hull that no point of
/// the stretch passes, such as the hull of a form's coefficients, and not a
/// quantity a construction makes. An exact value may be marked too, where
/// the proof of its zero is not wanted: it bounds itself, on both sides.
#[derive(Debug, Clone, Copy)]
pub struct HullBound(());

/// **The mark of a margin whose zero is taken as its number reads it**
/// ([`Margin::zero_as_read`]): a proof that it is zero would change nothing.
#[derive(Debug, Clone, Copy)]
pub struct ZeroAsRead(());

mod arm_ends;
pub use arm_ends::{ArmEnds, SupSpeedEnds};
mod held;
pub use held::{Arithmetic, Held, HeldHullBound, HeldLowerBound, HeldTerms};

/// **The two ends of one quantity, of which a decision holds bounds**
/// ([`Margin::at_most`], [`Margin::at_least`], [`Margin::between`],
/// [`Margin::less_between`], [`Margin::levered_between`],
/// [`Margin::metered_sup_between`]). A bound answers
/// only on the side that it bounds, so the answer is the sign on which both
/// ends agree. Where they do not agree the decision is undecided over the
/// ends
/// ([`OpenSign::over_ends`]).
#[derive(Debug, Clone, Copy)]
pub struct TwoEnds(EndTerm);

/// Whose two ends they are.
#[derive(Debug, Clone, Copy)]
enum EndTerm {
    /// A quantity between two `f64` bounds, with no `T` operand: the
    /// reading is unread.
    Bare { lo: f64, hi: f64 },
    /// The reading less a quantity between two `f64` bounds.
    Less { lo: f64, hi: f64 },
    /// The reading at one candidate, for every candidate within `reach` of
    /// it ([`Reach`](crate::solved::Reach)); never negative where it is a
    /// `distance`.
    Reach { reach: f64, distance: bool },
    /// The reading levered at an arm between two `f64` bounds.
    Scale { lo: f64, hi: f64 },
    /// [`EndTerm::Bare`]'s quantity with an identity attached: the reading
    /// is the ends' hull, whose node is the identity.
    Identity { lo: f64, hi: f64 },
}

impl TwoEnds {
    /// [`EndTerm::Bare`]'s decision. Each end is read by the `f64`
    /// classifier, whose answer on a bound every scalar's is; the end that
    /// the answer rests on then takes the decision at the scalar.
    fn bare<T: Decide>((lo, hi): (f64, f64), against: Against) -> Result<SettledSign, OpenSign> {
        let lift = |b: f64| T::from_bound(HeldBound(b));
        let sign = |x: f64| x.sign_within(against).ok().map(|d| d.sign);
        if lo.is_nan() || hi.is_nan() {
            return lift(f64::NAN).sign_within(against);
        }
        match (sign(lo), sign(hi)) {
            (Some(a), Some(b)) if a == b => {
                // The end that the agreed sign rests on.
                let rests_on = match a {
                    Sign::Positive => lo,
                    Sign::Negative => hi,
                    Sign::Zero if hi.abs() >= lo.abs() => hi,
                    Sign::Zero => lo,
                };
                lift(rests_on).sign_within(against)
            }
            // Ends the wrong way round bound nothing.
            _ if lo > hi => lift(f64::NAN).sign_within(against),
            _ => Err(T::undecided_between((lo, hi), against)),
        }
    }

    /// [`EndTerm::Less`]'s decision: the reading less the upper bound is
    /// the margin's lower end, and the reading less the lower one its upper.
    fn less<T: Decide>(
        reading: T,
        (lo, hi): (f64, f64),
        against: Against,
    ) -> Result<SettledSign, OpenSign> {
        let end = |b: f64| (reading - T::from_bound(HeldBound(b))).sign_within(against);
        // Ends the wrong way round bound nothing, and neither does one alone.
        if lo.is_nan() || hi.is_nan() || lo > hi {
            return end(f64::NAN);
        }
        one_sample(|| {
            let lower = end(hi);
            if matches!(lower, Ok(d) if d.sign == Sign::Positive) {
                return (0, lower);
            }
            let upper = end(lo);
            match (&lower, &upper) {
                (_, Ok(u)) if u.sign == Sign::Negative => return (1, upper),
                // The end that the agreed sign rests on: a `Zero` on the
                // farther from zero.
                (Ok(l), Ok(u)) if l.sign == u.sign => {
                    return if u.margin.farthest() >= l.margin.farthest() {
                        (1, upper)
                    } else {
                        (0, lower)
                    };
                }
                _ => {}
            }
            let ends = seen(&lower).hull(seen(&upper));
            let ends = ends.unwrap_or(MarginDiag::INVALID);
            (0, Err(OpenSign::over_ends(ends, against, T::WITNESS)))
        })
    }

    /// [`EndTerm::Reach`]'s decision: [`Self::less`] of the reach each way.
    ///
    /// **Its refusal is final where the reading alone lies in one side of the
    /// band**, however far the reach carries its ends: no smaller reach then
    /// takes the nearer end past the band or the farther one into its zero.
    /// Anywhere else a reach of zero decides some member. The reading is the
    /// ends with the reach put back, and the sums round to nearest as
    /// [`Allowance::no_smaller_bound_decides`]'s do.
    fn reaching<T: Decide>(
        reading: T,
        reach: f64,
        distance: bool,
        against: Against,
    ) -> Result<SettledSign, OpenSign> {
        Self::less(reading, (-reach, reach), against).map_err(|e| {
            let alone = reading_alone(e.margin, reach);
            OpenSign {
                margin: if distance {
                    e.margin.floored()
                } else {
                    e.margin
                },
                terminal_sliver: alone.is_some_and(|alone| alone.in_one_sliver(against.band())),
                ..e
            }
        })
    }
}

/// The reading alone, of `ends` that a `reach` moved it out to each way.
fn reading_alone(ends: MarginDiag, reach: f64) -> Option<MarginDiag> {
    let (lo, hi) = ends.ends()?;
    Some(MarginDiag::enclosure(lo + reach, hi - reach))
}

/// **The one sign that a question asks for**, against the two others, which
/// it answers alike ([`Margin::of_one_sign`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OneSign {
    Negative,
    Positive,
}

impl OneSign {
    /// The sign.
    pub(crate) const fn sign(self) -> Sign {
        match self {
            Self::Negative => Sign::Negative,
            Self::Positive => Sign::Positive,
        }
    }

    /// Whether one reading answers, `true` for the sign asked for. One that is
    /// refused in the band on the other side of zero does: it is not of that
    /// sign, at any member.
    fn answered(self, read: &Result<SettledSign, OpenSign>, band: Band) -> Option<bool> {
        match read {
            Ok(decided) => Some(decided.sign == self.sign()),
            Err(open) => {
                let (lo, hi) = open.margin.ends()?;
                let rest = match self {
                    Self::Negative => lo >= -band.zero,
                    Self::Positive => hi <= band.zero,
                };
                rest.then_some(false)
            }
        }
    }
}

impl<T: Decide> Margin<T> {
    /// **Whether this length is of the sign `asked`, for every candidate
    /// within `reach` of it**: [`crate::k_stats::decide_whether_negative`]'s
    /// and [`crate::k_stats::decide_whether_positive`]'s reading. The sign is
    /// `asked` or, for the two others, `Zero`: the answer, and not the sign of
    /// the end that it was read at, so a box leaves what its members leave (but
    /// for a member within an ulp of an edge, which its own rounding can put
    /// past it).
    ///
    /// **A refusal is final exactly where the length alone lies in a side of
    /// the band whose two edges answer differently**, which is the side of
    /// the sign asked for. No smaller reach then puts both ends in one
    /// answer. A length anywhere else answers by itself, and so may a smaller
    /// reach.
    pub(crate) fn of_one_sign(
        self,
        asked: OneSign,
        reach: Option<crate::solved::Reach>,
        against: Against,
    ) -> Result<SettledSign, OpenSign> {
        let band = against.band();
        let said = |yes: bool, read: &Result<SettledSign, OpenSign>| SettledSign {
            sign: if yes { asked.sign() } else { Sign::Zero },
            margin: seen(read),
        };
        let Some(reach) = reach else {
            return one_sample(|| {
                let read = self.reading.sign_within(against);
                match asked.answered(&read, band) {
                    Some(yes) => (0, Ok(said(yes, &read))),
                    None => (0, read),
                }
            });
        };
        let reach = reach.get();
        // The end that is of the sign asked for wherever a candidate is, and
        // the one that is so only where each is.
        let (some, each) = match asked {
            OneSign::Negative => (-reach, reach),
            OneSign::Positive => (reach, -reach),
        };
        let end = |b: f64| (self.reading + T::from_bound(HeldBound(b))).sign_within(against);
        if reach.is_nan() {
            return end(f64::NAN);
        }
        one_sample(|| {
            let some = end(some);
            if asked.answered(&some, band) == Some(false) {
                return (0, Ok(said(false, &some)));
            }
            let each = end(each);
            if asked.answered(&each, band) == Some(true) {
                return (1, Ok(said(true, &each)));
            }
            let ends = seen(&some).hull(seen(&each)).unwrap_or(MarginDiag::INVALID);
            let alone = reading_alone(ends, reach).and_then(|alone| {
                let (lo, _) = alone.ends()?;
                let side = (lo > 0.0) == (asked == OneSign::Positive);
                Some(side && alone.in_one_sliver(band))
            });
            let refused = OpenSign {
                terminal_sliver: alone == Some(true),
                ..OpenSign::over_ends(ends, against, T::WITNESS)
            };
            (0, Err(refused))
        })
    }
}

impl TwoEnds {
    /// [`EndTerm::Scale`]'s decision: a definite sign rests on the end
    /// nearer zero, and a `Zero` on the farther. An arm that is one number
    /// at every member is no bound: its margin is the reading's own there,
    /// and so is what a refusal says of a smaller box.
    fn scaled<T: Decide>(
        reading: T,
        (lo, hi): (f64, f64),
        against: Against,
    ) -> Result<SettledSign, OpenSign> {
        let end = |b: f64| (reading * T::from_bound(HeldBound(b))).sign_within(against);
        // Ends the wrong way round bound nothing, and neither does one alone.
        if lo.is_nan() || hi.is_nan() || lo > hi {
            return end(f64::NAN);
        }
        if lo.to_bits() == hi.to_bits() {
            return end(lo);
        }
        one_sample(|| {
            let least = end(lo);
            // A longer arm carries a definite sign farther.
            if lo >= 0.0 && matches!(least, Ok(d) if d.sign != Sign::Zero) {
                return (0, least);
            }
            let longest = end(hi);
            match (&least, &longest) {
                (Ok(a), Ok(b)) if a.sign == b.sign => {
                    return if a.sign == Sign::Zero && lo.abs() > hi.abs() {
                        (0, least)
                    } else {
                        (1, longest)
                    };
                }
                _ => {}
            }
            let ends = seen(&least).hull(seen(&longest));
            let ends = ends.unwrap_or(MarginDiag::INVALID);
            (0, Err(OpenSign::over_ends(ends, against, T::WITNESS)))
        })
    }
}

/// The margin a decision was read on, however it came out.
fn seen(read: &Result<SettledSign, OpenSign>) -> MarginDiag {
    match read {
        Ok(d) => d.margin,
        Err(e) => e.margin,
    }
}

/// **The mark of a margin whose reading is an upper bound on a magnitude**
/// ([`Margin::upper_bound`]), computed as a [`Held`] number: its two ends
/// are zero and the reading.
#[derive(Debug, Clone, Copy)]
pub struct UpperBound(());

/// **A lower bound on a distance, less what its reading may be out by**: what
/// a test of whether two things are apart reads (DESIGN `[verdicts.apart]`,
/// [`crate::k_stats::decide_apart`]).
///
/// It is no [`Margin`], and hands none out. A lower bound that is not past the
/// band says nothing of the distance, so it has no sign to decide, and
/// [`crate::k_stats::decide_past`] does not take one either: *within the band*
/// is an answer of a length, or of an upper bound on it, and of no lower one.
#[derive(Debug, Clone, Copy)]
pub struct DistanceFloor<T, A = ()> {
    reading: T,
    terms: A,
}

/// **The mark of a [`DistanceFloor`] held as an `f64`**
/// ([`DistanceFloor::bound`]).
#[derive(Debug, Clone, Copy)]
pub struct BoundRead(f64);

/// What a [`DistanceFloor`] may carry: `()`, a bound read in `T`, or a
/// [`BoundRead`]. Sealed.
pub trait FloorTerms: floor_sealed::Sealed {}

impl FloorTerms for () {}

impl FloorTerms for BoundRead {}

mod floor_sealed {
    use super::{Allowance, BoundRead, MarginTerms, Term, ZeroAsRead};

    /// The terms the one classifier reads the floor under.
    pub trait Sealed: Copy {
        type Read: MarginTerms;
        /// Whether the floor is held in the scalar.
        const HELD: bool;
        fn read(self) -> Self::Read;
    }

    /// A proof that the floor is zero would change nothing: it shows nothing.
    impl Sealed for () {
        type Read = ZeroAsRead;
        const HELD: bool = true;
        fn read(self) -> ZeroAsRead {
            ZeroAsRead(())
        }
    }

    impl Sealed for BoundRead {
        type Read = Allowance;
        const HELD: bool = false;
        fn read(self) -> Allowance {
            Allowance(Term::Floor(self.0))
        }
    }
}

impl<T: crate::real::Real> DistanceFloor<T> {
    /// Door: `bound`, a lower bound on a distance read in `T`, with nothing
    /// taken off.
    pub fn of(bound: T) -> Self {
        Self {
            reading: bound,
            terms: (),
        }
    }

    /// **This floor less `error`**, by which what it was read from may differ
    /// from the true geometry. The caller names the error and derives it; the
    /// band is no part of it, since the door asks for the band.
    #[must_use]
    pub fn less(self, error: T) -> Self {
        Self::of(self.reading - error)
    }
}

impl<T: crate::real::Real> DistanceFloor<T, BoundRead> {
    /// Door: a lower bound on a distance held as an `f64`, with no `T`
    /// operand.
    pub fn bound(x: f64) -> Self {
        Self {
            reading: T::zero(),
            terms: BoundRead(x),
        }
    }
}

impl<T, A: FloorTerms> DistanceFloor<T, A> {
    /// The floor as the one classifier reads it, for
    /// [`crate::k_stats::decide_apart`] alone.
    pub(crate) fn for_apart(self) -> Margin<T, impl MarginTerms> {
        Margin {
            reading: self.reading,
            terms: self.terms.read(),
        }
    }
}

mod sealed {
    use super::{
        Against, Allowance, Decide, EndTerm, HullBound, MarginDiag, OpenSign, SettledSign, Sign,
        TwoEnds, UpperBound, ZeroAsRead, one_sample, seen,
    };

    /// The decision of a reading under its terms, private to this module.
    pub trait Sealed: Copy {
        fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign>;

        /// Whether a reading under these terms over a box holds what each of
        /// its members reads ([`super::Margin::holds_its_members`]).
        fn holds_members(self) -> bool {
            true
        }
    }

    impl Sealed for () {
        fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
            reading.sign_within(against)
        }
    }

    impl Sealed for Allowance {
        fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
            self.apply(reading).sign_within(against).map_err(|e| {
                if self.no_smaller_bound_decides(e.margin, against.band()) {
                    e
                } else {
                    e.a_split_may_decide()
                }
            })
        }

        fn holds_members(self) -> bool {
            false
        }
    }

    impl Sealed for HullBound {
        fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
            reading.hull_bound_within(against)
        }
    }

    impl Sealed for ZeroAsRead {
        fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
            reading.zero_as_read_within(against)
        }
    }

    impl Sealed for TwoEnds {
        fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
            match self.0 {
                EndTerm::Bare { lo, hi } => Self::bare::<T>((lo, hi), against),
                EndTerm::Less { lo, hi } => Self::less(reading, (lo, hi), against),
                EndTerm::Reach { reach, distance } => {
                    Self::reaching(reading, reach, distance, against)
                }
                EndTerm::Scale { lo, hi } => Self::scaled(reading, (lo, hi), against),
                // A point scalar holds no hull, and no identity with it.
                EndTerm::Identity { lo, hi } => match T::WITNESS {
                    crate::Witness::Exact => reading.sign_within(against),
                    crate::Witness::Inexact => Self::bare::<T>((lo, hi), against),
                },
            }
        }
    }

    impl Sealed for UpperBound {
        fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
            one_sample(|| {
                let read = reading.sign_within(against);
                let past = match &read {
                    Ok(d) if d.sign == Sign::Zero => return (0, read),
                    // No magnitude is negative: the reading bounds nothing.
                    Ok(d) if d.sign == Sign::Negative => MarginDiag::INVALID,
                    _ => seen(&read),
                };
                let ends = past
                    .hull(MarginDiag::value(0.0))
                    .unwrap_or(MarginDiag::INVALID);
                (0, Err(OpenSign::over_ends(ends, against, T::WITNESS)))
            })
        }
    }
}

impl<T: Decide> Margin<T, UpperBound> {
    /// This upper bound on a distance, and where it does not show the
    /// distance zero, the distance `measured` at one place
    /// ([`crate::k_stats::decide_measured`]).
    pub(crate) fn measured_within(
        self,
        measured: impl FnOnce() -> T,
        against: Against,
    ) -> Result<SettledSign, OpenSign> {
        one_sample(|| {
            let open = match self.sign_within(against) {
                Ok(zero) => return (0, Ok(zero)),
                Err(open) => open,
            };
            let point = measured().sign_within(against);
            if matches!(point, Ok(d) if d.sign == Sign::Positive) {
                return (1, point);
            }
            let ends = open.margin.held_below_by(seen(&point));
            (0, Err(OpenSign::over_ends(ends, against, T::WITNESS)))
        })
    }
}

/// What the second parameter of a [`Margin`] read for its sign may be:
/// `()`, a margin read in `T` alone, an [`Allowance`], a [`HullBound`], a
/// [`ZeroAsRead`], the
/// [`TwoEnds`] of a bounded quantity, or the terms of a margin made from
/// [`Held`] numbers ([`HeldTerms`], [`HeldHullBound`], [`UpperBound`],
/// [`HeldLowerBound`]).
/// Sealed.
pub trait MarginTerms: sealed::Sealed {}

impl MarginTerms for () {}

impl MarginTerms for Allowance {}

impl MarginTerms for HullBound {}

impl MarginTerms for ZeroAsRead {}

impl MarginTerms for TwoEnds {}

impl MarginTerms for UpperBound {}

impl<T: Decide, A: MarginTerms> Margin<T, A> {
    /// The classify seam's one read of a margin: its sign against
    /// the band, the bound (if any) applied.
    pub(crate) fn sign_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        self.terms.sign_of(self.reading, against.into())
    }

    /// **Whether this margin's reading over a box holds what each member
    /// reads.** It does not where an `f64` bound went in, which is less at a
    /// member: 13.1 ε less a bound of 4 ε reads 9.1 ε over the box, and 13.1 ε
    /// at a member whose own bound is zero.
    pub(crate) fn holds_its_members(&self) -> bool {
        self.terms.holds_members()
    }
}

impl Margin<f64, Allowance> {
    /// **The margin at `f64`, its bound applied**: the number the `f64`
    /// lane decides. A read of the concrete scalar, so nothing re-enters
    /// a `T`.
    #[must_use]
    pub fn at_f64(self) -> f64 {
        self.terms.apply(self.reading)
    }
}

impl<T> Margin<T> {
    const fn plain(reading: T) -> Self {
        Self { reading, terms: () }
    }

    const fn with(reading: T, term: Term) -> Margin<T, Allowance> {
        Margin {
            reading,
            terms: Allowance(term),
        }
    }
}

impl<T: crate::real::Real> Margin<T> {
    /// Door: a value that **is** a length already. The dimensional
    /// argument at the call site is one of: a coordinate or parameter
    /// difference on an arc-length-parameterized carrier (a line's `t`
    /// IS metres); a signed projection of a metre vector onto a **unit**
    /// direction (a plane residual `(p − o)·n̂` is the point's
    /// coordinate along the normal); a difference, sum, `min`/`max`, or negation of
    /// quantities that are individually lengths (a radius minus a gap,
    /// a signed-offset difference, folded curvature arms); a residual
    /// documented as normalized to metres (`implicit_residual`'s `/2r`
    /// form); or a distance computed by upstream geometry code whose
    /// contract states metres. What this door does NOT admit: anything
    /// whose metres-ness needs a lever, a root, or a quotient that
    /// changes dimension (a measure over a lever, a span over a rate) —
    /// those have their own doors, and the operation belongs inside the
    /// door.
    pub fn of(margin: T) -> Self {
        Self::plain(margin)
    }

    /// Door: a **dimensionless** quantity levered by an **arm** —
    /// computes `x · arm`. The dimensional argument: `x` is a pure
    /// number (a sine or cosine of unit vectors, an angle between two
    /// directions or frames, a curvature × length product such as
    /// `κ·L`), and `arm` is the [`Lever`] that converts it to the point
    /// deviation it implies (D4's θ·r form), built only from its
    /// sources. Multiplication is the door's one operation, so
    /// `levered(x, arm)` is bit-identical to the bare `x * arm`.
    ///
    /// A span or gap in a chart's or curve's PARAMETER is not such an
    /// `x`, radians included: it crosses through the rate pair
    /// ([`Margin::metered`], [`Margin::metered_sup`]; `[tolerance.margins]` clause (iii)).
    pub fn levered(x: T, arm: Lever<T>) -> Self {
        Self::plain(x * arm.0)
    }

    /// Levered door, second-order (sagitta) form: a **relative
    /// curvature** `κ_rel` (1/m) levered by the **square** of the arm —
    /// computes `curvature_rel * arm.powi(2) * 0.5`, the sagitta bound
    /// κ·L²/2. The dimensional argument: the dimensionless quantity is
    /// the accumulated angle κ·arm, its lever the arm again, and the
    /// half is exact (a power of two). The op order (`powi(2)`, then
    /// the half last) is the kernel's canonical osculation shape — the
    /// interval-square rule requires `powi(2)` — so wrapping the
    /// shipped sites is bit-identical.
    pub fn sagitta(curvature_rel: T, arm: Lever<T>) -> Self {
        Self::plain(curvature_rel * arm.0.powi(2) * T::from_f64(0.5))
    }

    /// Levered door, reciprocal form: a quantity levered by the
    /// **reciprocal** of the divisor — computes `x / per_length`. The
    /// dimensional argument is the levered door's with the arm named by
    /// its reciprocal: dividing a dimensionless `sin θ` by a relative
    /// curvature (1/m) IS multiplying by the curvature arm (D4 ¶1's
    /// tangency lever, "normal-parallel within θ ⟺ within ε of the
    /// locus"); dividing a jet-weighted residual (m²/param) by the
    /// jet's speed (m/param) IS projecting onto the unit parameter
    /// direction. Both leave metres. One operation, bit-identical to
    /// the bare `x / per_length`.
    pub fn levered_inv(x: T, per_length: T) -> Self {
        Self::plain(x / per_length)
    }

    /// Metric door (clause (iii) at the seam): a **parameter-space
    /// span** crossed to model space by its per-kind **metric rate** —
    /// computes `span * rate`. Every span or gap in a chart's or
    /// curve's parameter crosses here or at [`Margin::metered_sup`],
    /// an angular parameter's radians included; [`Margin::levered`] is
    /// for dimensionless quantities that are not parameters. The dimensional argument: `span` is in
    /// the carrier's parameter units and `rate` is the kind's metres
    /// per parameter unit, so the product is the model-space length
    /// the span subtends. This is the levered door's shape with a rate
    /// arm — a separate constructor because the argument is clause
    /// (iii)'s (parameter space crosses to model space only through a
    /// per-kind metric door), not a dimensionless-times-length one.
    ///
    /// The rate is an [`InfSpeed`] **by signature**: this is the
    /// "definitely apart" door (module docs, *The rate pair*) — a
    /// forward span, an interior split parameter, a root clear of its
    /// endpoints. An overshoot or an escape takes
    /// [`Margin::metered_sup`]. One operation, bit-identical to the
    /// bare `span * rate`.
    pub fn metered(span: T, rate: InfSpeed<T>) -> Self {
        Self::plain(rate.to_meters(span))
    }

    /// Metric door, sup side: a **parameter-space overshoot** crossed
    /// to model space by a certified UPPER bound on the rate —
    /// computes `span * rate`, the same single operation as
    /// [`Margin::metered`] over the other bound direction.
    ///
    /// The dimensional argument is [`Margin::metered`]'s and the
    /// direction argument is the module docs' (*The rate pair*): this
    /// is the overshoot-and-escape door — trim containment, an iso
    /// row's snap and drift slack, a loop-continuity gap. Reading the
    /// same product as a positive-extent claim would be unsound, which
    /// is why that direction has its own door and its own type.
    pub fn metered_sup(span: T, rate: SupSpeed<T>) -> Self {
        Self::plain(rate.to_meters(span))
    }

    /// Norm door (3-vector form): the Euclidean norm of a
    /// metre-component vector — computes `v.norm()`. The dimensional
    /// argument: each component of `v` is a length (a point difference,
    /// a metre-scaled residual vector), and the Euclidean norm of
    /// lengths is a length.
    pub fn norm3(v: crate::linalg::Vec3<T>) -> Self {
        Self::plain(v.norm())
    }

    /// Norm door (2-vector form): see [`Margin::norm3`]; the same
    /// argument for planar (sketch-plane) geometry.
    pub fn norm2(v: crate::linalg::Vec2<T>) -> Self {
        Self::plain(v.norm())
    }

    /// Door: an oriented/certified **measure over the lever that
    /// scales it down to a length** — computes `measure / lever`. The
    /// dimensional argument: an area (m²) over the boundary length or
    /// lever that scales it — a ring run's area in a curved face's chart
    /// over its perimeter (`2A/P`, the run's mean width), a chart-orientation
    /// area `a×b·n̂` over its radius, a crossing determinant over its
    /// straddle height — is the point
    /// displacement the measure subtends at that lever. Exactly zero
    /// when the measure is exactly zero, so non-strict pass directions
    /// are unmoved.
    pub fn over_lever(measure: T, lever: T) -> Self {
        Self::plain(measure / lever)
    }

    /// Door: a quantity **read for its sign alone**, against
    /// [`Band::enclosure_sign`] and no tolerance: a quantity whose side of
    /// zero is the whole answer and that no tolerance governs. A certified
    /// volume's enclosure, whose side of zero is a shell's role (D10:
    /// certified by its enclosure alone, never held against the band); an
    /// exact order between two values a heuristic picks by; a sign whose
    /// magnitude is fixed by construction (an orientation `±1`), or a
    /// stored coefficient's room from a cut its map is defined up to
    /// exactly. No length is claimed, because no band in metres is held
    /// against it, and none may be: a margin from this door is decided
    /// under [`Band::enclosure_sign`] only. One operation, the identity.
    pub fn sign_of(measure: T) -> Self {
        Self::plain(measure)
    }

    /// The wrapped margin, for the classify seam and for diagnostics
    /// (refusal payloads that echo the margin they classified). This is
    /// an exit, not an entrance: reading the value back does not
    /// construct a `Margin`, so it cannot launder a dimension.
    pub fn value(self) -> T {
        self.reading
    }

    /// **This margin, whose reading is a bound over a stretch** (the
    /// hull of a form's coefficients, over norms bounded the same way):
    /// decided by [`Decide::hull_bound_within`], on its number and its
    /// first-order enclosure and by no proof.
    ///
    /// **What the caller owes**: that the reading is a bound of its form
    /// over the whole stretch, on the side its verdict uses. An exact
    /// value is one on both sides. The mark
    /// gives up the proof of a `Zero` and the contradiction instrument's
    /// question, so its sites are a list
    /// (`scripts/gates/hull-bound-allowlist.sh`).
    pub fn hull_bound(self) -> Margin<T, HullBound> {
        Margin {
            reading: self.reading,
            terms: HullBound(()),
        }
    }

    /// **This margin, a zero of its number taken as it is read**, with no
    /// proof asked of it: for a floor, or a value, that the caller reads for
    /// one definite sign, a zero and the other sign being one answer to it.
    /// A zero that rounding leaves undecided is asked in full, so this saves
    /// nothing on a margin read exactly.
    /// Decided by [`Decide::zero_as_read_within`]. Everything but that zero is
    /// decided as an unmarked margin is, an undecided one in full, so the
    /// answer and what the record holds are the same as without the mark, but
    /// that the zero is told as asked for no proof.
    ///
    /// **What the caller owes**: that nothing it does tells a proven zero from
    /// one read. A [`Margin::hull_bound`] asks less, and may leave undecided
    /// what this decides over a box, so that a leaf's record parts from its
    /// witness's.
    pub fn zero_as_read(self) -> Margin<T, ZeroAsRead> {
        Margin {
            reading: self.reading,
            terms: ZeroAsRead(()),
        }
    }

    /// **This margin less an `f64` bound**: `self − less`, the bound
    /// carried as the margin's [`Allowance`] (a rounding pad, a
    /// supremum; negative where one is added). The bound may shrink with
    /// the box, down to zero, and does not grow; one that may do either is
    /// [`Margin::less_unsettled`]'s.
    pub fn less(self, less: f64) -> Margin<T, Allowance> {
        Self::with(self.reading, Term::Less(less))
    }

    /// **This margin less an `f64` bound that a smaller box may move
    /// either way**: `self − less`, decided as [`Margin::less`] decides it,
    /// and never final, since the bound over a piece of the box may be the
    /// one that decides.
    ///
    /// **Its caller owes it** wherever a smaller box may leave the bound
    /// larger: an enclosure's lower end or a position
    /// (both can grow), or a number whose way on a smaller box is not
    /// known.
    pub fn less_unsettled(self, less: f64) -> Margin<T, Allowance> {
        Self::with(self.reading, Term::LessUnsettled(less))
    }

    /// **This margin at the nearest candidate**: `self − reach`
    /// ([`Reach`](crate::solved::Reach)).
    pub fn less_reach(self, reach: crate::solved::Reach) -> Margin<T, Allowance> {
        self.less(reach.get())
    }

    /// **This margin at the farthest candidate**: `self + reach`.
    pub fn plus_reach(self, reach: crate::solved::Reach) -> Margin<T, Allowance> {
        self.less(-reach.get())
    }

    /// [`Margin::less_reach`] of a distance, floored at zero: a reach that
    /// takes it past zero leaves it saying nothing (zero), never a negative
    /// distance.
    pub fn less_reach_floored(self, reach: crate::solved::Reach) -> Margin<T, Allowance> {
        Self::with(self.reading, Term::LessFloored(reach.get()))
    }

    /// **The room a window leaves at the farthest candidate**:
    /// `self + room − reach`, `room` an `f64` length that the reach is spent
    /// out of and that a smaller box leaves as it is, so that whether a
    /// refusal is final is read as the reach alone goes to none. The two are
    /// summed as bounds, rounded against the room.
    pub fn less_reach_in(
        self,
        room: f64,
        reach: Option<crate::solved::Reach>,
    ) -> Margin<T, Allowance> {
        let reach = reach.map_or(0.0, crate::solved::Reach::get);
        let bound = crate::interval::add_up(reach, -room);
        Self::with(self.reading, Term::LessInRoom { bound, reach })
    }

    /// **This margin at the farthest candidate, past a room besides**:
    /// `self + room + reach`, as [`Margin::less_reach_in`] takes the two.
    pub fn plus_reach_in(
        self,
        room: f64,
        reach: Option<crate::solved::Reach>,
    ) -> Margin<T, Allowance> {
        let reach = reach.map_or(0.0, crate::solved::Reach::get);
        let bound = -crate::interval::add_up(room, reach);
        Self::with(
            self.reading,
            Term::LessInRoom {
                bound,
                reach: -reach,
            },
        )
    }

    /// Door: **a magnitude at most `x`**, an `f64` length: a supremum with
    /// no `T` operand. It lies in `[0, x]`, so the decision answers `Zero`
    /// or is undecided, and never says that the magnitude is past the band.
    /// The dimensional argument is [`Margin::of`]'s, here and at
    /// [`Margin::at_least`], [`Margin::between`] and [`DistanceFloor::bound`]. A
    /// bound still held in `T` takes [`Margin::upper_bound`].
    pub fn at_most(x: f64) -> Margin<T, TwoEnds> {
        Self::between(0.0, x)
    }

    /// Door: **a quantity at least `x`**, an `f64` length with no `T`
    /// operand and no bound above. The decision answers `Positive` or is
    /// undecided: a lower bound that is not past the band shows nothing. It
    /// is for a caller that needs the quantity positive; one that asks
    /// whether a distance shows a miss, and goes on where it does not,
    /// takes [`DistanceFloor::bound`].
    pub fn at_least(x: f64) -> Margin<T, TwoEnds> {
        Self::between(x, f64::INFINITY)
    }

    /// Door: **a quantity between two `f64` lengths** with no `T` operand,
    /// decided where both ends give one sign.
    pub fn between(lo: f64, hi: f64) -> Margin<T, TwoEnds> {
        Margin {
            reading: T::zero(),
            terms: TwoEnds(EndTerm::Bare { lo, hi }),
        }
    }

    /// Door: [`Margin::between`] **carrying a free identity**
    /// ([`Decide::free_identity`], whose claim is the caller's to make).
    /// At an enclosure scalar the two ends' hull is decided as one number,
    /// and where that number does not decide, a zero that the identity
    /// proves does.
    pub fn between_with_identity(
        lo: f64,
        hi: f64,
        identity: impl FnOnce(&dyn Fn(T) -> T) -> T,
    ) -> Margin<T, TwoEnds>
    where
        T: Decide,
    {
        let end = |b: f64| T::from_bound(HeldBound(b));
        Margin {
            reading: end(lo).enclosure_hull(end(hi)).free_identity(identity),
            terms: TwoEnds(EndTerm::Identity { lo, hi }),
        }
    }

    /// **This margin less a quantity between two `f64` bounds**: decided
    /// where the reading less either bound gives one sign.
    pub fn less_between(self, lo: f64, hi: f64) -> Margin<T, TwoEnds> {
        Margin {
            reading: self.reading,
            terms: TwoEnds(EndTerm::Less { lo, hi }),
        }
    }

    /// **This signed length, read at one candidate, for every candidate
    /// within `reach` of it**: decided where `self − reach` and
    /// `self + reach` give one sign. Its refusal is final only where this
    /// length alone lies in one side of the band, since the reach may
    /// shrink with the box, down to none.
    pub fn either_way(self, reach: crate::solved::Reach) -> Margin<T, TwoEnds> {
        self.at_every_candidate(reach, false)
    }

    /// **This distance, read at one candidate, for every candidate within
    /// `reach` of it**: [`Margin::either_way`], its refusal said from zero
    /// up, since no distance is negative.
    pub fn within(self, reach: crate::solved::Reach) -> Margin<T, TwoEnds> {
        self.at_every_candidate(reach, true)
    }

    fn at_every_candidate(self, reach: crate::solved::Reach, distance: bool) -> Margin<T, TwoEnds> {
        Margin {
            reading: self.reading,
            terms: TwoEnds(EndTerm::Reach {
                reach: reach.get(),
                distance,
            }),
        }
    }

    /// Door: [`Margin::levered`] at an **arm read as an `f64` bound**
    /// (an arm summed from distances, an arm read off a bracket):
    /// `x · arm`.
    pub fn levered_at(x: T, arm: Lever<f64>) -> Margin<T, Allowance> {
        Self::with(x, Term::Scale(arm.0))
    }

    /// Door: [`Margin::levered`] of a **dimensionless `f64` bound** (an
    /// enclosure's zero-free lower bound) at the arm `arm`: `arm · x`.
    pub fn bound_levered(x: f64, arm: Lever<T>) -> Margin<T, Allowance> {
        Self::with(arm.0, Term::Scale(x))
    }

    /// Door: [`Margin::metered`] of a **parameter span read as an `f64`
    /// bound** (a window's room, a box's gap): `rate · span`.
    pub fn metered_bound(span: f64, rate: InfSpeed<T>) -> Margin<T, Allowance> {
        Self::with(rate.get(), Term::Scale(span))
    }
}

impl Margin<f64> {
    /// Door: [`Margin::over_lever`]'s dimensional argument, for a
    /// certified LOWER-bound measure over an UPPER-bound lever, whose
    /// quotient is itself claimed from below. The quotient rounds down
    /// ([`div_down`](crate::interval::div_down)); a quotient rounded to
    /// nearest can land above the real one, the side that certifies a
    /// margin the geometry does not have.
    pub fn over_lever_down(measure: f64, lever: f64) -> Self {
        Self::plain(crate::interval::div_down(measure, lever))
    }
}

/// A certified **upper** bound on a speed — metres per parameter unit.
///
/// The sup half of the rate pair ([`InfSpeed`] is the other). Both are
/// `#[repr(transparent)]` newtypes over the run scalar and both are a
/// **dimension-and-direction tag, not a positivity witness**: `new`
/// takes any value, poison and zero included, because the sites
/// disagree about what a zero or infinite rate means and each keeps
/// its own guard (`plane_nurbs_ssi`'s finite-and-positive refusal,
/// `param_rate_gate`'s subtended-length gate,
/// `PatchRegularity::thinness`'s deliberate absence of one).
///
/// # Which bound a site needs
///
/// Which direction a site needs is the module docs' rule (*The rate
/// pair*), stated there and not again here. What this type adds is
/// that the answer is a TYPE fact: [`Margin::metered`] takes the inf
/// and [`Margin::metered_sup`] the sup, so a site that reaches for the
/// wrong one does not compile, and these two rows are what say so.
///
/// A sup handed to the inf door — an over-stated rate read as a
/// "definitely apart" claim, the unsound direction:
///
/// ```compile_fail,E0308
/// use geom_core::{Margin, SupSpeed};
/// let _ = Margin::metered(1.0_f64, SupSpeed::new(2.0_f64));
/// ```
///
/// Its twin differs in one respect — the door matches the tag — and
/// compiles:
///
/// ```
/// use geom_core::{Margin, SupSpeed};
/// let _ = Margin::metered_sup(1.0_f64, SupSpeed::new(2.0_f64));
/// ```
///
/// And the mirror, an inf handed to the sup door — an under-stated
/// escape, the other unsound direction:
///
/// ```compile_fail,E0308
/// use geom_core::{InfSpeed, Margin};
/// let _ = Margin::metered_sup(1.0_f64, InfSpeed::new(2.0_f64));
/// ```
///
/// with the twin that compiles:
///
/// ```
/// use geom_core::{InfSpeed, Margin};
/// let _ = Margin::metered(1.0_f64, InfSpeed::new(2.0_f64));
/// ```
///
/// Stable rustdoc checks only that a `compile_fail` block fails to
/// build; the `,E0308` beside it is not verified there, which is what
/// each twin is for — a typo shared by both would redden the twin.
/// The code was read off `rustc` 1.97.0 on these snippets.
///
/// Neither type carries `PartialEq` or `PartialOrd`, so a rate cannot
/// be compared without saying `get()` — the [`Real`](crate::real::Real)
/// surface's rule. The rule it enforces is that **a tagged rate is
/// never `==`'d or `<`'d**, not that no ordering happens: a fold that
/// picks the larger of two sups folds on the type, through
/// [`SupSpeed::max`] (and the inf half's [`InfSpeed::min`]), which
/// propagates poison where the inherent `f64::max` would drop it.
///
/// ```compile_fail,E0369
/// use geom_core::SupSpeed;
/// let _ = SupSpeed::new(1.0_f64) == SupSpeed::new(1.0_f64);
/// ```
///
/// ```
/// use geom_core::SupSpeed;
/// let _ = SupSpeed::new(1.0_f64).get() == SupSpeed::new(1.0_f64).get();
/// ```
///
/// # The two conversions
///
/// [`SupSpeed::to_meters`] and [`SupSpeed::to_param`] are **one
/// operation each** — `span * s` and `m / s` — and therefore
/// bit-identical to the bare arithmetic they replace (D9: the rate
/// pair moves no margin's bits). A surface's pair of rates is two
/// values, not a type: nothing here folds `u` and `v` together.
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct SupSpeed<T>(T);

/// A certified **lower** bound on a speed — metres per parameter unit.
///
/// The inf half of the rate pair; see [`SupSpeed`] for the direction
/// rule, the tag-not-a-witness contract and the one-operation
/// conversion. This half has ONE conversion and not two: `m / inf`
/// over-states a parameter reach, so the parameter side of the pair is
/// [`SupSpeed::to_param`]'s alone. An **exact** closed-form rate (a line's `1`, a circle's
/// radius, an ellipse's minor semi-axis) is an inf bound by being
/// exact, and is minted through this door.
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct InfSpeed<T>(T);

impl<T: crate::real::Real> SupSpeed<T> {
    /// Tags a rate as a certified upper bound. The tag is the caller's
    /// claim; nothing here checks it, exactly as choosing a
    /// [`Margin`] door is the call site's dimension proof.
    pub fn new(rate: T) -> Self {
        Self(rate)
    }

    /// The rate itself, for arithmetic no conversion door names — the
    /// exit, not an entrance.
    pub fn get(self) -> T {
        self.0
    }

    /// A parameter-space span crossed to metres: `span * s`, one
    /// operation, bit-identical to the bare product.
    pub fn to_meters(self, span: T) -> T {
        span * self.0
    }

    /// A model-space length crossed to parameter units: `m / s`, one
    /// operation, bit-identical to the bare quotient. Dividing by the
    /// SUP under-states the parameter reach, which is the safe side of
    /// a floor or a tube pad: a smaller chart-space region is claimed
    /// than the metre statement licenses.
    ///
    /// This is the pair's ONLY parameter-side conversion, and
    /// deliberately: `m / inf` over-states the reach, which is the
    /// unsafe side of every claim the pair serves, so [`InfSpeed`] has
    /// no `to_param` for a site to reach for.
    pub fn to_param(self, meters: T) -> T {
        meters / self.0
    }

    /// The fold of two sups over two regions: the larger is a sup over
    /// their union. **Poison propagates** — either rate NaN gives NaN —
    /// because this is [`Real::max`](crate::real::Real::max) and not
    /// the inherent `f64::max`, which returns the other operand and so
    /// turns a refused region into a bound over the rest.
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self(crate::real::Real::max(self.0, other.0))
    }
}

impl<T: crate::real::Real> InfSpeed<T> {
    /// Tags a rate as a certified lower bound; see
    /// [`SupSpeed::new`] for what the tag is and is not.
    pub fn new(rate: T) -> Self {
        Self(rate)
    }

    /// The rate itself; see [`SupSpeed::get`].
    pub fn get(self) -> T {
        self.0
    }

    /// A parameter-space span crossed to metres: `span * s`, one
    /// operation, bit-identical to the bare product. Multiplying by
    /// the INF under-states the length, which is what a
    /// definitely-apart claim needs.
    ///
    /// The inf half has no parameter-side conversion: see
    /// [`SupSpeed::to_param`], which is the whole pair's.
    pub fn to_meters(self, span: T) -> T {
        span * self.0
    }

    /// The fold of two infs over two regions: the smaller is an inf
    /// over their union. Poison propagates, as in [`SupSpeed::max`].
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(crate::real::Real::min(self.0, other.0))
    }
}

/// **The reporting margin**: what the classifier saw when it decided,
/// for error reporting only — on every outcome of
/// [`Decide::sign_within`], definite ([`SettledSign::margin`]) and
/// indeterminate ([`Indeterminate::margin`]) alike.
///
/// **Nothing decides on it, and the type is what says so.** The
/// decision is the [`Sign`] beside it, taken by the classifier against
/// the band; recovering the number to take a decision the classifier
/// did not take defeats the escalation contract (`crate::real`'s
/// `Bounds` scope rule, clause 2). So the type offers no value a
/// comparison could read in passing:
///
/// - its reading is private — no variant to match, no field, no
///   `PartialOrd`, no conversion to a number;
/// - what a refusal says with it is computed here and rendered: the
///   number itself through `Display`/`LowerExp`, and the conditional
///   tolerance offer of a sized decision through
///   [`MarginDiag::sized_recourse`];
/// - what it does expose carries no number: its [`MarginKind`], which
///   scalar lane classified it or that it was poisoned. Poison is the
///   one fact read off the margin that routes anything, because a
///   poisoned question has no number to decide on; whether an
///   escalation is a terminal sliver is the classifier's own verdict,
///   recorded when it is minted ([`Indeterminate::terminal_sliver`]).
///
/// The one way to the `f64`s is [`MarginDiag::diagnostic_f64_for_error_text`],
/// for a payload that must hand the numbers to another renderer (a
/// Python exception's fields). Its call sites in
/// production code are an allowlist a gate counts
/// (`scripts/gates/reporting-margin-door.sh`), so a decision taken on
/// the number is a visibly named call on that list, and a review that
/// sees the door anywhere but a message or a payload conversion has
/// found the misuse.
///
/// Equality is identity of the reading, for pinning payloads in tests.
/// A comparand has to be minted ([`MarginDiag::value`],
/// [`MarginDiag::enclosure`]), and the same gate counts the production
/// mint sites, so a decision by equality is a listed mint too.
///
/// ```compile_fail,E0599
/// use geom_core::{Band, Decide, MarginDiag, Sign};
/// let band = Band::new(1e-9, 1e-8).unwrap();
/// let e = 5e-9_f64.sign_within(band).unwrap_err();
/// // Deciding on the reporting margin in passing: it must not compile.
/// let _sign = match e.margin {
///     MarginDiag::Value(m) if m > 0.0 => Sign::Positive,
///     _ => Sign::Zero,
/// };
/// ```
///
/// ```compile_fail,E0369
/// use geom_core::{Band, Decide, MarginDiag};
/// let band = Band::new(1e-9, 1e-8).unwrap();
/// let d = 5e-10_f64.sign_within(band).unwrap();
/// // No ordering, and no number to order.
/// let _small = d.margin < MarginDiag::value(1e-9);
/// ```
///
/// ```compile_fail,E0277
/// use geom_core::{Band, Decide};
/// let band = Band::new(1e-9, 1e-8).unwrap();
/// let d = 5e-10_f64.sign_within(band).unwrap();
/// let _m: f64 = d.margin.into();
/// ```
///
/// The door is the one spelling that reaches the number, and it names
/// its only use:
///
/// ```
/// use geom_core::{Band, Decide, ErrorTextReading};
/// let band = Band::new(1e-9, 1e-8).unwrap();
/// let d = 5e-10_f64.sign_within(band).unwrap();
/// assert_eq!(d.margin.diagnostic_f64_for_error_text(), ErrorTextReading::Value(5e-10));
/// assert_eq!(format!("{:e}", d.margin), "5e-10");
/// ```
///
/// **Beside the reading, the symbolic tier's verdict on a Zero**
/// ([`MarginDiag::marked_proven`]): whether `Sym` decided the margin
/// identically zero (ERROR-DESIGN E12). One bit and not a kind: a
/// symbolic discharge answers that the margin is zero, and no type a
/// decision travels in says how. Every other lane leaves it unset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarginDiag(Reading);

/// The symbolic tier's word on a Zero reading: proved, not asked for a
/// proof ([`Decide::hull_bound_within`]), or left on a deferring
/// session's list ([`crate::sym::deferred`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Zero {
    Proven,
    Unasked,
    Deferred(u32),
}

/// [`Zero`] in one word, so it rides in the reading's padding and the
/// reading stays the size of its numbers: `0` none, `1` proven, `2`
/// unasked, `3 + i` the deferred entry `i`.
#[derive(Clone, Copy, PartialEq, Eq)]
struct ZeroWord(u32);

/// **Its text names no deferred entry's number**: no two entries of a
/// process share one, so one reading taken twice has two, and the number
/// says nothing of the margin. A held reading is compared with one derived
/// again by their text (`topo::kept_reading`), and there the text says what the
/// entry defers ([`crate::sym::deferred::spelling_entries`]).
impl core::fmt::Debug for ZeroWord {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self(word) = *self;
        match self.zero() {
            #[cfg(any(test, feature = "read-pins-testing"))]
            Some(Zero::Deferred(index)) if crate::sym::deferred::spelling() => {
                write!(f, "ZeroWord({})", crate::sym::deferred::spelled(index))
            }
            Some(Zero::Deferred(_)) => f.write_str("ZeroWord(deferred)"),
            None | Some(Zero::Proven | Zero::Unasked) => write!(f, "ZeroWord({word})"),
        }
    }
}

impl ZeroWord {
    const NONE: Self = Self(0);

    const fn of(zero: Option<Zero>) -> Self {
        Self(match zero {
            None => 0,
            Some(Zero::Proven) => 1,
            Some(Zero::Unasked) => 2,
            Some(Zero::Deferred(i)) => 3 + i,
        })
    }

    const fn zero(self) -> Option<Zero> {
        match self.0 {
            0 => None,
            1 => Some(Zero::Proven),
            2 => Some(Zero::Unasked),
            i => Some(Zero::Deferred(i - 3)),
        }
    }
}

/// The private reading of a [`MarginDiag`].
#[derive(Debug, Clone, Copy, PartialEq)]
enum Reading {
    /// The classified `f64` margin, signed, exactly as submitted, and
    /// the gate's tag where a gate rejected it. The tag rides inside
    /// the variant so the reading stays the size of its numbers, and
    /// so does the symbolic tier's word.
    Value(f64, Option<Rejection>, ZeroWord),
    /// The classified enclosure's bounds, exactly as the interval
    /// scalar held them, and the gate's tag where a gate rejected it.
    Enclosure {
        lo: f64,
        hi: f64,
        tag: Option<Rejection>,
        zero: ZeroWord,
        /// Wholly in the band where a smaller box may still leave it
        /// ([`Indeterminate::a_split_may_decide`]).
        open: bool,
        /// The two ends of a bounded quantity, held at a point scalar:
        /// there is no box to split ([`MarginDiag::over_a_box`]).
        at_a_point: bool,
    },
    /// The margin was poisoned.
    Invalid,
}

/// What a gate door adds to the reading it refuses: the sign the
/// classifier decided, where it decided one, and the signs the gate
/// passes. Minted only by [`MarginDiag::rejected_by`] and
/// [`MarginDiag::undecided_passing`], which only `k_stats`' doors call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rejection {
    sign: Option<Sign>,
    passes: SizedPass,
}

/// Where a [`MarginDiag`] stands against a band, as classification
/// places it: what the error text of an escalation may claim about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Placement {
    /// Decided zero: a gate that does not pass at zero rejected it.
    ZeroBand,
    /// Decided nonzero: a gate rejected the side it lies on.
    Past,
    /// Inside the ambiguity band, or an enclosure straddling a threshold.
    Undecided,
    /// Poisoned.
    Invalid,
}

/// Which shape a [`MarginDiag`] has — and no number.
///
/// Closed by design (the set of scalar instantiations is closed, per
/// D3's closed-enum philosophy).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// The roster `topo`'s sample-coverage row reads (this crate's
// `test-support` feature, test builds only).
#[cfg_attr(feature = "test-support", derive(strum::EnumIter))]
pub enum MarginKind {
    /// What `f64` classification saw: a point margin.
    Value,
    /// An enclosure: what interval classification saw, or the hull of two
    /// sound bounds on one quantity ([`crate::k_stats::straddle`]). When
    /// it rides an [`Indeterminate`], the enclosure straddles a decision
    /// boundary or lies inside the ambiguity band. Q1's subdivision driver
    /// responds by splitting the parameter box and re-evaluating at a
    /// tighter enclosure, except where no smaller box could decide it.
    /// That is the **terminal** case, which the driver escalates as a
    /// genuine D4 ¶3 sliver and not a resolution failure. A plain
    /// reading's enclosure wholly inside one open sliver band
    /// (`zero`, `escalate`), or its mirror on the negative side, is
    /// terminal: a smaller box's lies inside it, and the band is
    /// indeterminate at any width, even for a point (module docs). A
    /// margin less a bound can still leave the band as the bound shrinks
    /// ([`Indeterminate::terminal_sliver`],
    /// [`Allowance::no_smaller_bound_decides`]).
    Enclosure,
    /// The margin was poisoned: NaN at `f64`, or — at the interval
    /// scalar — an empty/ill-formed enclosure or a decoration recording
    /// a domain violation somewhere in the computation (see the
    /// totality/NaN policy in [`crate::real`]). A poisoned value carries
    /// no sign information at all — this is not "too close to call", it
    /// is "nothing was measured". It means poison and nothing else: a
    /// definite sign a gate rejects carries the margin it was decided
    /// on ([`crate::k_stats::decide_positive`]). For the subdivision
    /// driver the causes differ in curability: a domain-clamp `Invalid`
    /// (a `Trv` decoration from a partially out-of-domain enclosure) may
    /// cure under subdivision as the violating sub-box shrinks away,
    /// whereas a NaI `Invalid` (ill-formed from construction) never
    /// cures.
    Invalid,
}

impl From<&MarginDiag> for MarginKind {
    fn from(margin: &MarginDiag) -> Self {
        margin.kind()
    }
}

/// The numbers of a [`MarginDiag`], out of
/// [`MarginDiag::diagnostic_f64_for_error_text`] — for error text and
/// payload conversion only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ErrorTextReading {
    /// The classified `f64` margin.
    Value(f64),
    /// The classified enclosure's bounds (±∞ for a half-unbounded one).
    Enclosure {
        /// The enclosure's lower bound.
        lo: f64,
        /// The enclosure's upper bound.
        hi: f64,
    },
    /// The margin was poisoned.
    Invalid,
}

impl ErrorTextReading {
    /// The point margin, where the classifier saw one.
    #[must_use]
    pub fn value(self) -> Option<f64> {
        match self {
            Self::Value(m) => Some(m),
            Self::Enclosure { .. } | Self::Invalid => None,
        }
    }
}

/// The pass set of a decision on a size the user may intend: one that
/// passes on a nonzero sign, the only kind a smaller tolerance can
/// decide passing (D4 ¶1 (i)). **Also the signs that show a one-sided test**
/// ([`crate::k_stats::OneSided`]), whose margin need be no size: the name is
/// the first use's, and what a set admits is the same in both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizedPass {
    /// A definitely positive margin.
    Positive,
    /// A positive or zero margin.
    NonNegative,
    /// A negative or zero margin.
    NonPositive,
    /// A definitely positive or definitely negative margin: the decision
    /// passes on either side and refuses only at zero.
    NonZero,
    /// A definitely negative margin.
    Negative,
    /// Any definite margin, zero included: the decision refuses only a
    /// margin it cannot call, and a smaller tolerance calls any nonzero
    /// one.
    AnySign,
    /// A zero margin only: an incidence the geometry must meet, which no
    /// tolerance a run admits decides passing at a nonzero size, so no
    /// refusal of it offers one.
    Zero,
}

impl SizedPass {
    /// Whether a verdict of `sign` passes this decision.
    #[must_use]
    pub fn admits(self, sign: Sign) -> bool {
        match sign {
            Sign::Zero => self.passes_zero(),
            Sign::Positive => !matches!(self, Self::Negative | Self::NonPositive | Self::Zero),
            Sign::Negative => !matches!(self, Self::Positive | Self::NonNegative | Self::Zero),
        }
    }

    /// Whether a zero verdict passes this decision.
    #[must_use]
    pub fn passes_zero(self) -> bool {
        match self {
            Self::Positive | Self::NonZero | Self::Negative => false,
            Self::NonNegative | Self::NonPositive | Self::AnySign | Self::Zero => true,
        }
    }

    /// Which of the signs present in `[lo, hi]` this decision admits:
    /// `(some admitted, some refused)`, read off [`SizedPass::admits`],
    /// the one table of what passes. A negative part carries
    /// [`Sign::Negative`], a part at zero [`Sign::Zero`] and a positive
    /// part [`Sign::Positive`]; a reading with no number in it (NaN)
    /// carries none.
    fn reaches(self, lo: f64, hi: f64) -> (bool, bool) {
        [
            (lo < 0.0, Sign::Negative),
            (lo <= 0.0 && hi >= 0.0, Sign::Zero),
            (hi > 0.0, Sign::Positive),
        ]
        .into_iter()
        .filter(|&(present, _)| present)
        .fold((false, false), |(passing, refused), (_, sign)| {
            let admitted = self.admits(sign);
            (passing || admitted, refused || !admitted)
        })
    }
}

/// **What a reading shows a sized decision** (D4 ¶1 (i), ¶4): the one
/// classification of a reporting margin against its band and the signs
/// the refused decision passes. A refusal's payload word
/// ([`Indeterminate::reading`]) and its ending
/// ([`MarginDiag::sized_recourse`], [`MarginDiag::sized_recourse_in_file`])
/// both read it, so the two cannot disagree.
#[derive(Clone, Debug, PartialEq)]
enum Shows {
    /// A size on a side the decision passes, decided passing by every
    /// tolerance a run admits below this one: the tolerance to tighten
    /// below, as the offer rule tells it ([`Band::offer_deciding`]).
    Offer(Told),
    /// No size: an exact zero, a reading in band reaching no side the
    /// decision passes, or a zero the symbolic tier proved. What a
    /// decision's note on a zero verdict asserts is established here and
    /// in [`Shows::Refused`], and nowhere else; the two classes read
    /// [`SizedWords::refused`], and no other does.
    NoSize,
    /// A nonzero size wholly on a side the decision passes, its nearer
    /// end away from zero, that only a tolerance at or below [`EPS_MIN`](crate::tolerance::EPS_MIN)
    /// decides.
    Floor,
    /// An enclosure touching or straddling zero that does not show no
    /// size: its sign is not resolved.
    Unresolved,
    /// Past the band on a side the decision passes: decided at this
    /// tolerance already.
    Past,
    /// Past the band wholly on sides the decision refuses: a decided sign
    /// it cannot use, which shows no size as [`Shows::NoSize`] does and
    /// ends as it does, by [`SizedWords::refused`].
    Refused,
    /// Poisoned.
    Unreadable,
}

/// The sentence a refusal's ending adds where only a tolerance at or
/// below [`EPS_MIN`](crate::tolerance::EPS_MIN) decides its `size` ([`MarginDiag::sized_recourse`]):
/// the one spelling of it.
#[must_use]
pub fn floor_note(size: &str) -> String {
    format!("no tolerance a run admits decides this {size}")
}

/// What an unreadable margin may mean at a build, where the kernel made
/// the geometry: appended to an ending by [`noted`] on a poisoned margin
/// ([`MarginDiag::unreadable_note`]).
pub const UNREADABLE_MARGIN_NOTE: &str =
    "an unreadable margin may indicate a kernel bug worth reporting";

/// What an unreadable margin may mean over stored geometry, which a
/// damaged file reaches as surely as a defective operation does:
/// [`UNREADABLE_MARGIN_NOTE`]'s twin there. Which of the two a door
/// gives is its reader's choice (`geom_brep::recourse`).
pub const UNREADABLE_STORED_MARGIN_NOTE: &str =
    "an unreadable margin may indicate a kernel or file defect worth reporting";

/// What an unreadable margin may mean at the STEP import door, which a
/// damaged file reaches (coordinates whose differences overflow among
/// them): [`UNREADABLE_MARGIN_NOTE`]'s twin there.
pub const UNREADABLE_FILE_MARGIN_NOTE: &str = concat!(
    "an unreadable margin may indicate a damaged file worth reporting ",
    crate::to_the_files_writer!()
);

/// **A decision's story** (DESIGN `[tolerance.recourse]` (i)), written
/// once per decision in the kernel that decides it: the *headline*, one
/// line in the decision's lever comparing things the person made; the
/// *account*, the mechanism, beside it; and the *levers*, the closed
/// set of things the person can change, first the one the headline is
/// in, as data each door spells for itself. Its numbers are told
/// quantities, said in whatever notation the reader's door chooses.
#[derive(Clone, Debug)]
pub struct Story<L> {
    /// The one line.
    pub headline: crate::told::Sentence,
    /// The mechanism.
    pub account: crate::told::Sentence,
    /// What can be changed, the headline's lever first.
    pub levers: Vec<L>,
}

/// **The recourse, labelled**: `Recourse: {action}`, the one spelling
/// of the label a refusal's way through opens with.
#[derive(Clone, Copy, Debug)]
pub struct Recourse<A>(pub A);

impl<A: fmt::Display> fmt::Display for Recourse<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Recourse: {}", self.0)
    }
}

/// **An ending, then what it may mean beyond itself**: `{ending}`, then
/// `; {note}` where one is given — the one joint between an ending and
/// its note, for [`lever_recourse`] and `geom_brep::recourse::not_yet`.
#[must_use]
pub fn noted(ending: impl fmt::Display, note: Option<&str>) -> String {
    match note {
        Some(note) => format!("{ending}; {note}"),
        None => ending.to_string(),
    }
}

/// **A refusal ending in its geometry lever alone** (D4 ¶1 (i)):
/// [`Recourse`]`(lever)`, [`noted`] where a note is given — a poisoned
/// margin's ([`MarginDiag::unreadable_note`]), or a sized
/// decision's [`SizedWords::no_size`]. The one spelling of that
/// ending, for [`MarginDiag::sized_recourse`]'s lever-alone arms and
/// `geom_brep::recourse`'s table.
#[must_use]
pub fn lever_recourse(lever: &str, note: Option<&str>) -> String {
    noted(Recourse(lever), note)
}

/// The words a sized decision's recourse table hands
/// [`MarginDiag::sized_recourse`]: everything but the number.
#[derive(Clone, Copy, Debug)]
pub struct SizedWords<'a> {
    /// The lever, after "Recourse: ".
    pub lever: &'a str,
    /// The noun the conditional names ("if this {size} is intended").
    pub size: &'a str,
    /// What the decision passes on.
    pub passes: SizedPass,
    /// Appended to the lever as "; {note}" where the margin shows no
    /// size — an exact zero, a reading wholly on zero or the refused side,
    /// or a proved zero ([`MarginDiag::sized_recourse`]) — and
    /// [`SizedWords::refused`] is [`RefusedReading::AsShown`].
    pub no_size: Option<&'a str>,
    /// Appended to the lever as "; {note}" instead where the margin is
    /// poisoned: the unreadable-margin note of the door reading it
    /// ([`UNREADABLE_MARGIN_NOTE`] at a build,
    /// [`UNREADABLE_STORED_MARGIN_NOTE`] over stored geometry).
    pub unreadable: &'a str,
    /// What a reading certainly on the refused side means to the caller
    /// ([`RefusedReading`]): read only where the reading shows no size,
    /// in band or past it ([`MarginDiag::sized_recourse`], and
    /// [`SizedWords::sign_certain_recourse`]).
    pub refused: RefusedReading,
}

/// **What a reading certainly on its decision's refused side means to
/// the caller** ([`SizedWords::refused`]), whether the band, a number or
/// a proof decided it: the one choice a caller makes about such a
/// reading's ending (D4 ¶1 (iv)). The ending's words are geom-core's
/// whichever it makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusedReading {
    /// Nothing more than its class shows: no size, so it ends in the
    /// lever and [`SizedWords::no_size`].
    AsShown,
    /// The decision's inputs are stored data, which no reading on the
    /// refused side agrees with: the reading contradicts that data, and
    /// it ends in the defect ending naming its culprit
    /// ([`StoredCulprit::ending`]). Stored data reached the run from
    /// outside it, so the culprit is never the kernel alone.
    Defect(StoredCulprit),
}

/// **Who a defect ending names**: the one spelling of each culprit's
/// ending. The caller that reads the door chooses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Culprit {
    /// The kernel alone, which built what it reads
    /// ([`KERNEL_DEFECT_ENDING`]).
    Kernel,
    /// Stored data's culprit, read at rest or at the import door.
    Stored(StoredCulprit),
}

/// **Who a contradiction of stored data names**: the kernel or the file,
/// or the file alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredCulprit {
    /// The kernel or the file ([`KERNEL_OR_FILE_DEFECT_ENDING`]).
    KernelOrFile,
    /// The file ([`DAMAGED_FILE_ENDING`]).
    File,
}

impl Culprit {
    /// The defect ending naming this culprit.
    #[must_use]
    pub const fn ending(self) -> &'static str {
        match self {
            Self::Kernel => KERNEL_DEFECT_ENDING,
            Self::Stored(stored) => stored.ending(),
        }
    }
}

impl StoredCulprit {
    /// The defect ending naming this culprit.
    #[must_use]
    pub const fn ending(self) -> &'static str {
        match self {
            Self::KernelOrFile => KERNEL_OR_FILE_DEFECT_ENDING,
            Self::File => DAMAGED_FILE_ENDING,
        }
    }
}

impl SizedWords<'_> {
    /// **The standing of a sign-certain refusal that keeps no reading**,
    /// the class of [`Self::sign_certain_recourse`]'s ending.
    ///
    /// # Errors
    ///
    /// [`crate::ladder::Aborts`] where it ends in a defect.
    pub fn sign_certain_standing(self) -> Result<crate::ladder::Refusal, crate::ladder::Aborts> {
        Shows::Refused.standing(self.refused, None)
    }

    /// **The ending of a sign-certain refusal that keeps no reading**
    /// (D4 ¶1 (iv)): a verdict decided on a sign the decision refuses is
    /// [`Shows::Refused`] by that class's definition, so it ends as a
    /// reading of that class does ([`MarginDiag::sized_recourse`]).
    #[must_use]
    pub fn sign_certain_recourse(self) -> String {
        Shows::Refused.ending(self)
    }
}

impl Shows {
    /// **The standing of a reading of this class**, the class of the
    /// ending [`Self::ending`] gives it, as [`crate::ladder::Refusal::recourse`]
    /// renders each standing: an offer is ranked by its margin (`read`, the
    /// reading it offers on); a lever alone, or with the note a margin
    /// that could not be read carries, is in band; a size only a
    /// tolerance below the floor decides is a limit no tolerance moves; a
    /// reading on the refused side
    /// of stored data is a defect.
    fn standing(
        &self,
        refused: RefusedReading,
        read: Option<Indeterminate>,
    ) -> Result<crate::ladder::Refusal, crate::ladder::Aborts> {
        use crate::ladder::{Aborts, Refusal};
        match self {
            Self::Offer(_) => Ok(read.map_or(Refusal::InBand, Refusal::Margin)),
            Self::NoSize | Self::Refused => match refused {
                RefusedReading::AsShown => Ok(Refusal::InBand),
                RefusedReading::Defect(_) => Err(Aborts),
            },
            // An unreadable margin ends in the lever and a note that it
            // may be a defect: the move it offers, in band. A ladder keeps
            // it as a limit (`crate::ladder::Kept::of`), which is that
            // climb's control, not the reading's ending.
            Self::Unresolved | Self::Past | Self::Unreadable => Ok(Refusal::InBand),
            Self::Floor => Ok(Refusal::Limit),
        }
    }

    /// The ending a reading of this class gives a sized decision
    /// ([`MarginDiag::sized_recourse`]).
    fn ending(self, words: SizedWords<'_>) -> String {
        let SizedWords {
            lever,
            size,
            no_size,
            unreadable,
            refused,
            ..
        } = words;
        match self {
            Self::Offer(v) => format!(
                "Recourse: {lever}, or, if this {size} is intended, tighten the tolerance below \
                 {}",
                v.told_in(Notation::CANONICAL)
            ),
            Self::NoSize | Self::Refused => match refused {
                RefusedReading::AsShown => lever_recourse(lever, no_size),
                RefusedReading::Defect(culprit) => culprit.ending().to_owned(),
            },
            Self::Floor => lever_recourse(lever, Some(&floor_note(size))),
            Self::Unresolved | Self::Past => lever_recourse(lever, None),
            Self::Unreadable => lever_recourse(lever, Some(unreadable)),
        }
    }
}

/// **The file's declared coincidence distance ε_in** (D4 ¶1, D7), as the
/// import door reads a certification refusal at it. The door holds ε_in,
/// its own number; a comparison against a reporting margin is the
/// margin's own ([`MarginDiag::sized_recourse_in_file`],
/// [`FileCoincidence::miss_recourse_in_file`]), and only a sentence
/// leaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileCoincidence {
    eps_in: f64,
}

impl FileCoincidence {
    /// ε_in as the import door resolved it.
    #[must_use]
    pub const fn new(eps_in: f64) -> Self {
        Self { eps_in }
    }

    /// The file's declared coincidence distance, in metres.
    #[must_use]
    pub const fn eps_in(self) -> f64 {
        self.eps_in
    }

    /// **A residual's miss read at the import door** (D4 ¶1, D7): a
    /// certification refusal whose miss lies beyond ε and within ε_in
    /// names re-exporting the file more precisely. It offers no tolerance:
    /// every cache an import adopts is built at ε from what the file is
    /// read to describe at ε_in (D7 `[import]`), so ε_in is never a
    /// setting that certification could be run at instead. Beyond ε is the classifier's placement: a definite
    /// miss lies past the band, and a banded one wholly past its zero
    /// threshold. Within ε_in is the reading's farther end; where only its
    /// nearer end lies within ε_in, the miss "may lie" within it.
    /// Otherwise `otherwise`, the ending the refusal carries at rest.
    ///
    /// Where the miss is the file's data alone ([`MissSource::File`]), the
    /// sentence says the file's data claims agreement only to its own
    /// coincidence distance, and where the miss may only lie within ε_in,
    /// that a miss persisting at ε_in is the file's or the kernel's
    /// defect. Where the kernel approximated a side ([`MissSource::Fit`]),
    /// the miss may be the kernel's own: no re-export moves what the
    /// kernel fits, so the sentence names the kernel approximation
    /// limit's recourse, loosening the tolerance
    /// ([`KERNEL_LIMIT_RECOURSE`]).
    ///
    /// A certified bound on the miss ([`MissReading::Bound`]) places the
    /// miss nowhere but below it, so only a bound wholly within ε_in has
    /// words here, naming the bound, whatever made the sides; any other
    /// bound ends in `otherwise`.
    ///
    /// The comparison picks the words and nothing else; only a sentence
    /// leaves, and its production callers are counted with
    /// `sized_recourse`'s by `scripts/gates/reporting-margin-door.sh`.
    #[must_use]
    pub fn miss_recourse_in_file(
        self,
        miss: MissReading,
        source: MissSource,
        otherwise: &str,
    ) -> String {
        let eps_in = self.eps_in;
        let eps_told =
            Told::given_reading(told::Reading::value(eps_in), Dimension::Length).of_the_tolerance();
        let eps_shown = eps_told.told_in(Notation::CANONICAL);
        let recourse = "Recourse: re-export the file more precisely";
        let within = match miss {
            MissReading::Banded(margin, band) => match margin.magnitudes() {
                Some((near, _)) if near > band.zero => margin.within(eps_in),
                _ => None,
            },
            MissReading::Definite(margin) => margin.within(eps_in),
            MissReading::Bound(bound) => {
                return match bound.within(eps_in) {
                    Some(Within::Wholly) => format!(
                        "The certificate's bound on this miss lies within the file's declared \
                         coincidence distance ε_in = {eps_shown}. {recourse}; this refusal may \
                         indicate a kernel bug worth reporting"
                    ),
                    Some(Within::Partly) | None => otherwise.to_owned(),
                };
            }
        };
        let Some(within) = within else {
            return otherwise.to_owned();
        };
        let lies = match within {
            Within::Wholly => "within",
            Within::Partly => "may lie within",
        };
        let head = format!(
            "This miss lies beyond the tolerance and {lies} the file's declared coincidence \
             distance ε_in = {eps_shown}"
        );
        match (source, within) {
            (MissSource::File, Within::Wholly) => {
                format!("{head}, to which alone the file's data claims to agree. {recourse}")
            }
            (MissSource::File, Within::Partly) => format!(
                concat!(
                    "{}, to which alone the file's data claims to agree. {}; a miss that persists \
                     there means the file is damaged, worth reporting ",
                    crate::to_the_files_writer!()
                ),
                head, recourse
            ),
            // The kernel approximated a side, so the miss may be its own:
            // a re-export moves nothing the kernel fits, and the recourse
            // is the kernel approximation limit's (D4 ¶1 (i)).
            (MissSource::Fit, _) => format!(
                "{head}, and may be the kernel's own approximation. {}",
                crate::KERNEL_LIMIT_RECOURSE
            ),
        }
    }
}

/// How much of a reading lies at or below ε_in ([`MarginDiag::within`]):
/// the import door says "is" for the one and "may" for the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Within {
    /// The farther end lies at or below ε_in.
    Wholly,
    /// Only the nearer end does.
    Partly,
}

/// How the classifier read a residual's refused miss, for the import
/// door's words on it ([`FileCoincidence::miss_recourse_in_file`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MissReading {
    /// Read against `band`: in it, or at its zero threshold.
    Banded(MarginDiag, Band),
    /// Decided past the band, so beyond ε by the verdict.
    Definite(MarginDiag),
    /// A certified upper bound on the miss, on any arm: the miss lies
    /// at or below its farther end, and nowhere the bound says more
    /// precisely.
    Bound(MarginDiag),
}

/// What made the two sides a residual compares: whether its miss is the
/// file's data alone, or may be the kernel's own approximation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissSource {
    /// The kernel built both sides exactly from the file.
    File,
    /// The kernel approximated a side.
    Fit,
}

impl MarginDiag {
    /// A poisoned margin.
    pub const INVALID: Self = Self(Reading::Invalid);

    /// The reading's bounds, `(x, x)` for a value and `(lo, hi)` for an
    /// enclosure, exactly as classified; `None` where it was poisoned.
    /// Read only by the margin watch ([`crate::k_stats::margin_watch`]).
    #[cfg(feature = "test-support")]
    pub(crate) fn bounds(self) -> Option<(f64, f64)> {
        match self.0 {
            Reading::Value(x, ..) => Some((x, x)),
            Reading::Enclosure { lo, hi, .. } => Some((lo, hi)),
            Reading::Invalid => None,
        }
    }

    /// The reading of a point margin, as `f64` classification mints it.
    #[must_use]
    pub const fn value(m: f64) -> Self {
        Self(Reading::Value(m, None, ZeroWord::NONE))
    }

    /// The reading of an enclosure, as interval classification mints it.
    #[must_use]
    pub const fn enclosure(lo: f64, hi: f64) -> Self {
        Self(Reading::Enclosure {
            lo,
            hi,
            tag: None,
            zero: ZeroWord::NONE,
            open: false,
            at_a_point: false,
        })
    }

    /// Which shape this reading has.
    #[must_use]
    pub fn kind(self) -> MarginKind {
        match self.0 {
            Reading::Value(..) => MarginKind::Value,
            Reading::Enclosure { .. } => MarginKind::Enclosure,
            Reading::Invalid => MarginKind::Invalid,
        }
    }

    /// Whether the margin was poisoned ([`MarginKind::Invalid`]).
    #[must_use]
    pub fn is_invalid(self) -> bool {
        self.kind() == MarginKind::Invalid
    }

    /// **What a refusal's ending adds on this margin** (D4 ¶1 (i)):
    /// `note`, the unreadable-margin note the door reading it gives, on a
    /// poisoned margin; nothing on a margin that was read. The ending it
    /// notes keeps the decision's own lever: a poisoned margin drops only
    /// the tolerance arm, which no tolerance answers. The one home of that
    /// rule, for every table that notes a poisoned margin
    /// ([`MarginDiag::sized_recourse`], `geom_brep::recourse`'s lever-only
    /// and not-yet endings).
    #[must_use]
    pub fn unreadable_note(self, note: &str) -> Option<&str> {
        self.is_invalid().then_some(note)
    }

    /// This decided reading, as a gate that passes only `passes`
    /// rejected its decided `sign` — the one mint of the tag
    /// [`MarginDiag::rejected_sign`] reads.
    pub(crate) const fn rejected_by(self, sign: Sign, passes: SizedPass) -> Self {
        self.tagged(Rejection {
            sign: Some(sign),
            passes,
        })
    }

    /// This undecided reading, as a decision passing only `passes` left
    /// it undecided: the pass set its ending reads, with no decided sign
    /// ([`k_stats::decide_passing`](crate::k_stats::decide_passing)).
    pub(crate) const fn undecided_passing(self, passes: SizedPass) -> Self {
        self.tagged(Rejection { sign: None, passes })
    }

    const fn tagged(self, rejection: Rejection) -> Self {
        let tag = Some(rejection);
        Self(match self.0 {
            Reading::Value(m, _, zero) => Reading::Value(m, tag, zero),
            Reading::Enclosure {
                lo,
                hi,
                zero,
                open,
                at_a_point,
                ..
            } => Reading::Enclosure {
                lo,
                hi,
                tag,
                zero,
                open,
                at_a_point,
            },
            Reading::Invalid => Reading::Invalid,
        })
    }

    /// Whether this enclosure lies in the band where a smaller box may
    /// still leave it.
    const fn open(self) -> bool {
        matches!(self.0, Reading::Enclosure { open: true, .. })
    }

    /// This enclosure as one that lies in the band where a smaller box
    /// may still leave it, or as none.
    const fn with_open(self, open: bool) -> Self {
        Self(match self.0 {
            Reading::Enclosure {
                lo,
                hi,
                tag,
                zero,
                at_a_point,
                ..
            } => Reading::Enclosure {
                lo,
                hi,
                tag,
                zero,
                open,
                at_a_point,
            },
            other => other,
        })
    }

    /// **Whether this is a reading over a box**, which a narrower box may
    /// tighten: an enclosure, and not the two ends of a bounded quantity
    /// held at a point scalar.
    #[must_use]
    pub fn over_a_box(self) -> bool {
        matches!(
            self.0,
            Reading::Enclosure {
                at_a_point: false,
                ..
            }
        )
    }

    /// These ends as `witness` holds them ([`Self::over_a_box`]).
    fn ends_held_at(self, witness: Witness) -> Self {
        match self.0 {
            Reading::Enclosure {
                lo,
                hi,
                tag,
                zero,
                open,
                ..
            } => Self(Reading::Enclosure {
                lo,
                hi,
                tag,
                zero,
                open,
                at_a_point: witness == Witness::Inexact,
            }),
            Reading::Value(..) | Reading::Invalid => self,
        }
    }

    /// Whether every value of the reading lies in one open sliver of the
    /// band, `(zero, escalate)` or its mirror.
    pub(crate) fn in_one_sliver(self, band: Band) -> bool {
        let (zero, escalate) = (band.zero, band.escalate);
        self.ends()
            .is_some_and(|(lo, hi)| (zero < lo && hi < escalate) || (-escalate < lo && hi < -zero))
    }

    /// How far from zero the reading goes; NaN where it is poisoned.
    fn farthest(self) -> f64 {
        self.ends()
            .map_or(f64::NAN, |(lo, hi)| lo.abs().max(hi.abs()))
    }

    /// The least and the greatest value of the reading.
    fn ends(self) -> Option<(f64, f64)> {
        match self.0 {
            Reading::Value(v, ..) => Some((v, v)),
            Reading::Enclosure { lo, hi, .. } => Some((lo, hi)),
            Reading::Invalid => None,
        }
    }

    /// **The ends of a distance that `self` holds from above and `point`
    /// from below**: `point` is the distance measured at one place, or it
    /// was poisoned and holds nothing.
    fn held_below_by(self, point: Self) -> Self {
        match (self.ends(), point.ends()) {
            (Some((lo, hi)), Some((least, _))) => Self::enclosure(least.max(lo).min(hi), hi),
            _ => self,
        }
    }

    /// The symbolic tier's word on this reading.
    const fn zero(self) -> Option<Zero> {
        match self.0 {
            Reading::Value(_, _, zero) | Reading::Enclosure { zero, .. } => zero.zero(),
            Reading::Invalid => None,
        }
    }

    /// This reading with `zero` as the symbolic tier's word; a poisoned
    /// reading takes none.
    const fn with_zero(self, zero: Option<Zero>) -> Self {
        let zero = ZeroWord::of(zero);
        Self(match self.0 {
            Reading::Value(m, tag, _) => Reading::Value(m, tag, zero),
            Reading::Enclosure {
                lo,
                hi,
                tag,
                open,
                at_a_point,
                ..
            } => Reading::Enclosure {
                lo,
                hi,
                tag,
                zero,
                open,
                at_a_point,
            },
            Reading::Invalid => Reading::Invalid,
        })
    }

    /// This reading, decided Zero by the symbolic tier.
    pub(crate) const fn as_proven(self) -> Self {
        self.with_zero(Some(Zero::Proven))
    }

    /// This reading, a Zero the symbolic tier was not asked to prove.
    pub(crate) const fn as_unasked(self) -> Self {
        self.with_zero(Some(Zero::Unasked))
    }

    /// **Whether this is a Zero that may be exact**: no proof of it was
    /// asked for, and the reading does not rule one out, as an enclosure
    /// that leaves out 0 does.
    fn may_be_exact(self) -> bool {
        let ruled_out = matches!(self.0, Reading::Enclosure { lo, hi, .. } if lo > 0.0 || hi < 0.0);
        matches!(self.zero(), Some(Zero::Unasked)) && !ruled_out
    }

    /// This reading, a Zero left at `index` on a deferring session's
    /// list.
    pub(crate) const fn deferred_at(self, index: u32) -> Self {
        self.with_zero(Some(Zero::Deferred(index)))
    }

    /// **Whether the symbolic tier proved this margin Zero** as the
    /// decision was taken; `false` where it was decided numerically, was
    /// not decided Zero, or was left for a reader to discharge
    /// ([`crate::sym::deferred::discharge`]).
    ///
    /// **`false` may mean that no more was asked**: where the number is
    /// already a zero, the ring's attempt is made only for a caller that
    /// keeps the proof. So this is to be told and recorded. What is kept or
    /// answered otherwise for a proof takes a
    /// [`ProofSought`](crate::k_stats::ProofSought), or a narrow box, whose
    /// number is a zero, would hold less than the wide one it was split from.
    #[must_use]
    pub const fn marked_proven(self) -> bool {
        matches!(self.zero(), Some(Zero::Proven))
    }

    /// The deferring session's entry this reading stands for.
    pub(crate) fn pending(self) -> Option<crate::sym::deferred::Pending> {
        use crate::sym::deferred::{Pending, entry};
        match self.zero()? {
            Zero::Proven => Some(Pending::Proven),
            Zero::Unasked => None,
            Zero::Deferred(index) => entry(index),
        }
    }

    /// **This reading, standing for a decision `other` was a Zero of
    /// too**: the reading is this one's, and it is proven only where
    /// both are. A decision several Zeros back (two carriers one when
    /// each of their data is) is proved only when every one of them is.
    #[must_use]
    pub fn jointly(self, other: Self) -> Self {
        let zero = match (self.zero(), other.zero()) {
            (Some(Zero::Proven), Some(Zero::Proven)) => Some(Zero::Proven),
            (Some(_), Some(_)) => self
                .pending()
                .zip(other.pending())
                .and_then(|(a, b)| crate::sym::deferred::join(a, b))
                .map(Zero::Deferred),
            _ => None,
        };
        self.with_zero(zero)
    }

    /// **The larger of two Zeros' readings, standing for a decision
    /// both were Zeros of**: the reading farther from zero (an
    /// enclosure's farther bound), a poisoned one poisoning it, proven
    /// only where both are, as [`Self::jointly`] tags it. A decision that
    /// rests on several Zeros (two edges one carrier because each lies
    /// on it) records its worst miss, not its first reading.
    #[must_use]
    pub fn worst(self, other: Self) -> Self {
        let reach = |m: Self| match m.0 {
            Reading::Value(v, ..) => Some(v.abs()),
            Reading::Enclosure { lo, hi, .. } => Some(lo.abs().max(hi.abs())),
            Reading::Invalid => None,
        };
        match (reach(self), reach(other)) {
            (Some(a), Some(b)) if b > a => other.jointly(self),
            (Some(_), Some(_)) => self.jointly(other),
            _ => Self::INVALID,
        }
    }

    /// **[`Self::worst`] over readings either of which may be absent**:
    /// the one present, or the worst of both; `None` where neither is.
    /// The fold a decision that notes its Zeros one by one keeps.
    #[must_use]
    pub fn worst_of(held: Option<Self>, other: Option<Self>) -> Option<Self> {
        match (held, other) {
            (Some(held), Some(other)) => Some(held.worst(other)),
            (held, other) => held.or(other),
        }
    }

    /// **The reading as a distance**: how far from zero the quantity it
    /// reads lies, whichever side. A decision made on a signed offset
    /// reports a miss by this, for [`Self::larger`] and for a reader who is
    /// told how far off a point is: `[-3, -2]` reads `[2, 3]`, and
    /// `[-3, 2]` reads `[0, 3]`. Untagged, as [`Self::larger`] is.
    #[must_use]
    pub fn distance(self) -> Self {
        match self.0 {
            Reading::Value(v, ..) => Self::value(v.abs()),
            Reading::Enclosure { lo, hi, .. } => Self::enclosure(lo.max(-hi).max(0.0), hi.max(-lo)),
            Reading::Invalid => Self::INVALID,
        }
    }

    /// **The larger of two misses**, each a reading of a distance (a
    /// quantity never below zero), as one reading of the larger quantity:
    /// the larger of two values, each within its reading, lies at or above
    /// the larger of their lower ends and at or below the larger of their
    /// upper ends. A decision that refuses on either of two misses reports
    /// this, not either reading alone: `[2, 10]` and `[5, 6]` read
    /// `[5, 10]`, wholly past `4` as the `[5, 6]` miss is. A poisoned
    /// reading poisons it. It is untagged: a miss is not a Zero, so no
    /// proof is carried.
    #[must_use]
    pub fn larger(self, other: Self) -> Self {
        let ends = |m: Self| match m.0 {
            Reading::Value(v, ..) => Some((v, v)),
            Reading::Enclosure { lo, hi, .. } => Some((lo, hi)),
            Reading::Invalid => None,
        };
        match (ends(self), ends(other)) {
            (Some((a_lo, a_hi)), Some((b_lo, b_hi))) => {
                let (lo, hi) = (a_lo.max(b_lo), a_hi.max(b_hi));
                if lo == hi {
                    Self::value(lo)
                } else {
                    Self::enclosure(lo, hi)
                }
            }
            _ => Self::INVALID,
        }
    }

    /// **Whether the reading reaches zero**: a value at it, or an
    /// enclosure from at or below it to at or above it. A question of the
    /// reading's sign, never its number; `false` where it was poisoned.
    #[must_use]
    pub fn holds_zero(self) -> bool {
        match self.0 {
            Reading::Value(m, ..) => m == 0.0,
            Reading::Enclosure { lo, hi, .. } => lo <= 0.0 && 0.0 <= hi,
            Reading::Invalid => false,
        }
    }

    /// **The enclosure of two readings of one quantity**: from the lower
    /// of their lower ends to the higher of their upper ends, untagged.
    /// `None` where either was poisoned, which bounds nothing.
    pub(crate) fn hull(self, other: Self) -> Option<Self> {
        let ((lo0, hi0), (lo1, hi1)) = (self.ends()?, other.ends()?);
        Some(Self::enclosure(lo0.min(lo1), hi0.max(hi1)))
    }

    /// **The ends of a number that this reading is a lower bound on**: from
    /// the reading's lower end up without end, poisoned where it was.
    pub(crate) fn open_above(self) -> Self {
        self.hull(Self::value(f64::INFINITY))
            .unwrap_or(Self::INVALID)
    }

    /// **The ends of a distance that this reading is of**: none of it is
    /// below zero. A reading wholly below is no distance's, and stays.
    pub(crate) fn floored(mut self) -> Self {
        if let Reading::Enclosure { lo, hi, .. } = &mut self.0
            && *lo < 0.0
            && *hi >= 0.0
        {
            *lo = 0.0;
        }
        self
    }

    /// Whether `sign` is a verdict classification can have reached on this
    /// reading against `band`: a definite sign on a reading past the band
    /// on that side, and `Zero` on one not past it — within the zero band;
    /// in band, where the symbolic tier proved the margin zero
    /// ([`MarginDiag::marked_proven`]); or, under the test-only staged-ceiling
    /// dial, the in-band reading it passes as `Zero` (`k_stats`'
    /// `IDENTITY_PASS`). Never a poisoned reading.
    pub(crate) fn admits_verdict(self, sign: Sign, band: Band) -> bool {
        let past = self.placement(band) == Placement::Past;
        let positive = match self.0 {
            Reading::Value(m, ..) => m > 0.0,
            Reading::Enclosure { lo, .. } => lo > 0.0,
            Reading::Invalid => return false,
        };
        match sign {
            Sign::Zero => !past,
            Sign::Positive => past && positive,
            Sign::Negative => past && !positive,
        }
    }

    /// The sign the classifier decided, where this reading is a gate's
    /// rejection of it; `None` for every other reading (in band,
    /// straddling, poisoned). A verdict, read as a sign — never the
    /// number.
    #[must_use]
    pub fn rejected_sign(self) -> Option<Sign> {
        match self.tag() {
            Some(r) => r.sign,
            None => None,
        }
    }

    /// The signs the gate that rejected this reading passes, where a gate
    /// rejected it; `None` for every other reading. With
    /// [`MarginDiag::rejected_sign`], the whole of the gate's tag.
    #[must_use]
    pub fn rejected_passing(self) -> Option<SizedPass> {
        self.tag().map(|r| r.passes)
    }

    /// The gate's tag, where a gate rejected this reading.
    const fn tag(self) -> Option<Rejection> {
        match self.0 {
            Reading::Value(_, tag, _) | Reading::Enclosure { tag, .. } => tag,
            Reading::Invalid => None,
        }
    }

    /// **What this reading shows a decision passing `passes`** ([`Shows`]).
    /// A proved zero is no size the user may intend: its numeric reading
    /// is the rounding of an exact identity, and a tolerance that decided
    /// that reading would pass the decision on the rounding.
    fn shows(self, band: Band, passes: SizedPass) -> Shows {
        let (lo, hi) = match self.0 {
            Reading::Value(m, ..) => (m, m),
            Reading::Enclosure { lo, hi, .. } => (lo, hi),
            Reading::Invalid => return Shows::Unreadable,
        };
        let reaches = passes.reaches(lo, hi);
        if self.placement(band) == Placement::Past {
            return if reaches.0 {
                Shows::Past
            } else {
                Shows::Refused
            };
        }
        match reaches {
            _ if self.marked_proven() => Shows::NoSize,
            (false, _) => Shows::NoSize,
            // Touching or straddling zero, its sign is not resolved, even
            // where zero passes: a finer reading, not a tolerance, decides.
            (true, _) if lo <= 0.0 && hi >= 0.0 => Shows::Unresolved,
            (true, true) => Shows::Unresolved,
            (true, false) => band
                .offer_told(lo.abs().min(hi.abs()))
                .map_or(Shows::Floor, Shows::Offer),
        }
    }

    /// **Whether this reading binds a shared offer before `other`**: a
    /// tolerance that decides it lies no higher than one deciding
    /// `other`, its end nearer zero being no farther out. An unreadable
    /// reading binds first, offering none. A refusal standing for
    /// several in-band readings quotes the one that binds, so the
    /// tolerance it offers decides every one; the choice is the
    /// refusal's words, taken here beside the offer it shapes.
    #[must_use]
    pub fn binds_before(self, other: Self) -> bool {
        let near = |m: Self| m.magnitudes().map_or(f64::NEG_INFINITY, |(near, _)| near);
        near(self) <= near(other)
    }

    /// Where this reading stands against `band`, as the classifier
    /// would place it — for composing error text only.
    fn placement(self, band: Band) -> Placement {
        let (zero, escalate) = (band.zero, band.escalate);
        match self.0 {
            Reading::Value(m, ..) if m.abs() <= zero => Placement::ZeroBand,
            Reading::Enclosure { lo, hi, .. } if -zero <= lo && hi <= zero => Placement::ZeroBand,
            Reading::Value(m, ..) if m.abs() >= escalate => Placement::Past,
            Reading::Enclosure { lo, hi, .. } if lo >= escalate || hi <= -escalate => {
                Placement::Past
            }
            Reading::Value(..) | Reading::Enclosure { .. } => Placement::Undecided,
            Reading::Invalid => Placement::Invalid,
        }
    }

    /// **The one door to the numbers, for error text only.** A call
    /// outside a message or a payload conversion is a decision on a
    /// reporting margin, which the type exists to prevent; production
    /// call sites are counted by `scripts/gates/reporting-margin-door.sh`.
    #[must_use]
    pub fn diagnostic_f64_for_error_text(self) -> ErrorTextReading {
        match self.0 {
            Reading::Value(m, ..) => ErrorTextReading::Value(m),
            Reading::Enclosure { lo, hi, .. } => ErrorTextReading::Enclosure { lo, hi },
            Reading::Invalid => ErrorTextReading::Invalid,
        }
    }

    /// **The recourse a sized decision's band-decided arm ends in**
    /// (D4 ¶1 (i)), by what this margin shows the decision ([`Shows`]):
    /// the lever, and one of —
    ///
    /// - where a tolerance a run admits decides the margin passing, "or,
    ///   if this {size} is intended, tighten the tolerance below `|m|/K`",
    ///   `K` the band's multiplier, `m` the end nearer zero;
    /// - where the margin shows no size — an exact or proved zero, or a
    ///   reading in band or past it wholly on a side the decision
    ///   refuses — [`SizedWords::no_size`], or the ending
    ///   [`SizedWords::refused`] names in its place;
    /// - where only a tolerance at or below [`EPS_MIN`](crate::tolerance::EPS_MIN) decides it,
    ///   [`floor_note`];
    /// - where it is poisoned, [`SizedWords::unreadable`]
    ///   ([`MarginDiag::unreadable_note`]);
    /// - nothing, where it lies past the band on a side the decision
    ///   passes (decided at this tolerance already) or is an enclosure
    ///   whose sign is unresolved, which the payload prints.
    ///
    /// The choice is made here, from the number, and only a sentence
    /// leaves. Because the sentence is chosen from the number, reading
    /// it is reading the margin: its production callers are the
    /// sized-decision table alone, counted by
    /// `scripts/gates/reporting-margin-door.sh`.
    #[must_use]
    pub fn sized_recourse(self, band: Band, words: SizedWords<'_>) -> String {
        self.shows(band, words.passes).ending(words)
    }

    /// **The standing of [`Self::sized_recourse`]'s ending**: the same
    /// class of the same reading, ranked by this margin where the ending
    /// offers a tolerance, as a reading of the decision `predicate`.
    ///
    /// # Errors
    ///
    /// [`crate::ladder::Aborts`] where it ends in a defect.
    pub fn sized_standing(
        self,
        band: Band,
        predicate: crate::Predicate,
        words: SizedWords<'_>,
    ) -> Result<crate::ladder::Refusal, crate::ladder::Aborts> {
        let read = Indeterminate {
            margin: self,
            band,
            predicate,
            terminal_sliver: false,
        };
        self.shows(band, words.passes)
            .standing(words.refused, Some(read))
    }

    /// **Whether this reading is certainly on the refused side** of a
    /// decision passing `passes`: it shows no size — an exact or proved
    /// zero, or a reading in band or past it wholly on a side the
    /// decision refuses — so [`MarginDiag::sized_recourse`] ends it as
    /// [`SizedWords::refused`] says. A class, never the number; like the
    /// sentence it reads the margin's side, so its production callers are
    /// counted by `scripts/gates/reporting-margin-door.sh`.
    #[must_use]
    pub fn shows_no_size(self, band: Band, passes: SizedPass) -> bool {
        matches!(self.shows(band, passes), Shows::NoSize | Shows::Refused)
    }

    /// **The sized recourse read at the import door** (D4 ¶1, D7): a size
    /// within ε_in is not one the file can tell from zero, so no refusal
    /// offers to keep it by tightening alone. One sentence for every
    /// band-decided arm whose margin's nearer end lies within ε_in,
    /// whichever arm the run's own band placed it on: it says the file
    /// cannot tell the size from zero (or, where the farther end lies past
    /// ε_in, that the size may lie within it and the file might not tell
    /// it from zero), then names the lever, and — where a tolerance a run
    /// admits decides the margin passing — "or, if this {size} is
    /// intended, re-export the file with its uncertainty declared below
    /// {near} m and tighten the tolerance below {near/K} m", both steps
    /// together, since neither alone keeps the size; where only a
    /// tolerance at or below [`EPS_MIN`](crate::tolerance::EPS_MIN) decides it, [`floor_note`], true
    /// of the number whatever the file stores. No decision's note rides
    /// there: the door cannot tell a zero the file stores exactly from a
    /// rounded one, and one message serves every reading within ε_in
    /// (D4 ¶1 (i), (iii)).
    ///
    /// A nearer end past ε_in, and a poisoned margin, end as
    /// [`MarginDiag::sized_recourse`] ends them. The comparison picks the
    /// words and nothing else; only a sentence leaves, and its production
    /// callers are counted with `sized_recourse`'s by
    /// `scripts/gates/reporting-margin-door.sh`.
    #[must_use]
    pub fn sized_recourse_in_file(
        self,
        band: Band,
        words: SizedWords<'_>,
        file: FileCoincidence,
    ) -> String {
        let SizedWords {
            lever,
            size,
            passes,
            ..
        } = words;
        let eps_in = file.eps_in;
        let eps_told =
            Told::given_reading(told::Reading::value(eps_in), Dimension::Length).of_the_tolerance();
        let eps_shown = eps_told.told_in(Notation::CANONICAL);
        let (Some((near, _)), Some(within)) = (self.magnitudes(), self.within(eps_in)) else {
            return self.sized_recourse(band, words);
        };
        let untold = match within {
            Within::Wholly => format!(
                "This {size} is within the file's declared coincidence distance ε_in = \
                 {eps_shown}, so the file cannot tell it from zero."
            ),
            Within::Partly => format!(
                "This {size} may lie within the file's declared coincidence distance ε_in = \
                 {eps_shown}, so the file might not tell it from zero."
            ),
        };
        match self.shows(band, passes) {
            Shows::Offer(below) => format!(
                "{untold} Recourse: {lever}, or, if this {size} is intended, re-export the file \
                 with its uncertainty declared below {} and tighten the tolerance below \
                 {}",
                Told::at_most_reading(told::Reading::value(near), Dimension::Length, None)
                    .of_the_tolerance()
                    .told_in(Notation::CANONICAL),
                below.told_in(Notation::CANONICAL)
            ),
            Shows::Floor => format!("{untold} Recourse: {lever}; {}", floor_note(size)),
            // Decided at this tolerance already, yet a size the file cannot
            // tell from zero: the lever alone, as at rest.
            Shows::NoSize | Shows::Unresolved | Shows::Past | Shows::Refused => {
                format!("{untold} Recourse: {lever}")
            }
            // A poisoned reading has no magnitude, so it ended above; it
            // keeps its unreadable note wherever it is read.
            Shows::Unreadable => self.sized_recourse(band, words),
        }
    }

    /// How much of the reading lies at or below `eps_in`, by its distance
    /// from zero: `None` where none does, or the reading is poisoned. The
    /// import door's one test of nearer against farther end, for both of
    /// its sentences.
    fn within(self, eps_in: f64) -> Option<Within> {
        match self.magnitudes()? {
            (_, far) if far <= eps_in => Some(Within::Wholly),
            (near, _) if near <= eps_in => Some(Within::Partly),
            _ => None,
        }
    }

    /// [`Indeterminate::edge_reach`] of this reading against `band`.
    fn edge_reach(self, band: Band) -> EdgeReach {
        let (lo, hi) = match self.0 {
            Reading::Value(m, ..) => (m, m),
            Reading::Enclosure { lo, hi, .. } => (lo, hi),
            Reading::Invalid => {
                return EdgeReach {
                    below: true,
                    above: true,
                };
            }
        };
        EdgeReach {
            below: lo <= -band.escalate,
            above: hi >= band.escalate,
        }
    }

    /// **Whether the reading is a number, or lies between two**: `false`
    /// where it was poisoned, and where an enclosure's end is infinite, so
    /// that nothing says how far off the quantity is.
    #[must_use]
    pub fn is_bounded(self) -> bool {
        self.magnitudes().is_some_and(|(_, far)| far.is_finite())
    }

    /// The reading's nearer and farther distance from zero, or `None` for
    /// a poisoned one: a straddling enclosure is nearest at zero.
    fn magnitudes(self) -> Option<(f64, f64)> {
        match self.0 {
            Reading::Value(m, ..) => Some((m.abs(), m.abs())),
            Reading::Enclosure { lo, hi, .. } => {
                let far = lo.abs().max(hi.abs());
                Some(if lo <= 0.0 && hi >= 0.0 {
                    (0.0, far)
                } else {
                    (lo.abs().min(hi.abs()), far)
                })
            }
            Reading::Invalid => None,
        }
    }

    /// The reading as a sentence tells a computed length
    /// ([`Told::computed`]), without the unit word its callers write.
    #[must_use]
    pub fn readable(self) -> impl fmt::Display {
        self.told_number(|m| m, |lo, hi| (lo, hi))
    }

    /// [`Self::readable`] of how far the reading lies below zero, for a
    /// payload that states a decided negative as a positive amount: `-m`,
    /// or `[-hi, -lo]` for an enclosure.
    #[must_use]
    pub fn readable_below_zero(self) -> impl fmt::Display {
        self.told_number(|m| -m, |lo, hi| (-hi, -lo))
    }

    fn told_number(
        self,
        value: fn(f64) -> f64,
        ends: fn(f64, f64) -> (f64, f64),
    ) -> impl fmt::Display {
        fmt::from_fn(move |f| {
            let reading = match self.0 {
                Reading::Value(m, ..) => told::Reading::value(value(m)),
                Reading::Enclosure { lo, hi, .. } => {
                    let (lo, hi) = ends(lo, hi);
                    told::Reading::enclosure(lo, hi)
                }
                Reading::Invalid => return f.write_str(INVALID_READING),
            };
            fmt::Display::fmt(
                &Told::computed_reading(reading, Dimension::Length).number(),
                f,
            )
        })
    }

    /// Writes the reading with `f`'s own number format applied to each
    /// number: `m`, `[lo, hi]`, or words for poison.
    fn render(
        self,
        f: &mut fmt::Formatter<'_>,
        num: fn(&f64, &mut fmt::Formatter<'_>) -> fmt::Result,
    ) -> fmt::Result {
        match self.0 {
            Reading::Value(m, ..) => num(&m, f),
            Reading::Enclosure { lo, hi, .. } => {
                f.write_str("[")?;
                num(&lo, f)?;
                f.write_str(", ")?;
                num(&hi, f)?;
                f.write_str("]")
            }
            Reading::Invalid => f.write_str(INVALID_READING),
        }
    }
}

/// A poisoned reading, as every rendering of one says it.
const INVALID_READING: &str = "invalid (NaN or a refused enclosure)";

/// The reading as text: `m`, `[lo, hi]`, or
/// `invalid (NaN or a refused enclosure)`.
///
/// **"Refused", not "poisoned", on the enclosure half.** The one way an
/// enclosure reads [`MarginKind::Invalid`] is interval classification's
/// uncertified arm, which a `Trv` clamp with ordinary endpoints reaches
/// and which `Interval::is_poison` answers `false` for. Poison is the
/// `f64` lane's word ([`crate::Real::is_poison`], a NaN margin), and it
/// stays this reading's own name.
impl fmt::Display for MarginDiag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.render(f, fmt::Display::fmt)
    }
}

/// As `Display`, each number in exponent form.
impl fmt::LowerExp for MarginDiag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.render(f, fmt::LowerExp::fmt)
    }
}

/// **A sign the classifier settled** ([`Decide::sign_within`]'s answer):
/// what [`Decided`] is, but for the decision, which a scalar's classifier
/// cannot know. A door of the funnel ([`crate::k_stats`]) names it
/// ([`SettledSign::named`]), as it names an [`OpenSign`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettledSign {
    /// The sign the margin was classified to.
    pub sign: Sign,
    /// What the classifier saw ([`Decided::margin`]).
    pub margin: MarginDiag,
}

impl SettledSign {
    /// **The answer of the decision `name`** settled here.
    #[must_use]
    pub fn named(self, name: crate::Predicate) -> Decided {
        let Self { sign, margin } = self;
        Decided {
            sign,
            margin,
            predicate: name,
        }
    }
}

impl From<Decided> for SettledSign {
    fn from(decided: Decided) -> Self {
        let Decided { sign, margin, .. } = decided;
        Self { sign, margin }
    }
}

/// A definite outcome of a decision ([`crate::k_stats::decide_reported`]):
/// the sign the margin was classified to, the reporting margin it was
/// classified on, and the decision it answers, so a refusal built on it
/// quotes no margin under another decision's name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Decided {
    /// The sign the margin was classified to.
    pub sign: Sign,
    /// What the classifier saw, for error reporting only
    /// ([`MarginDiag`]).
    pub margin: MarginDiag,
    /// The decision that was made.
    pub predicate: crate::Predicate,
}

impl Decided {
    /// **The margin, where it was decided zero**: the Zero a form taken
    /// on this answer rests on ([`Decide::resting_on`]).
    #[must_use]
    pub fn at_zero(self) -> Option<MarginDiag> {
        (self.sign == Sign::Zero).then_some(self.margin)
    }
}

/// Typed outcome when a sign cannot be certified — the predicate layer's
/// D4 ¶3-style actionable error.
///
/// At `f64` this means the margin landed in the ambiguity band (or was
/// NaN — see [`MarginDiag`]); at the interval instantiation (M0 PR 4) it
/// means the enclosure straddles a decision boundary or was poisoned, and
/// Q1's subdivision driver responds by splitting the parameter box and
/// re-running. Construction code propagates it with `?`.
///
/// Fields are public: this is honest diagnostic data (the achieved
/// margin's reporting view, both thresholds, and the predicate that was
/// being decided), enough for actionable error messages and later
/// margin telemetry without any persisted decision log (dropped per
/// Q1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Indeterminate {
    /// What the classifier saw — the in-band margin, or the fact that
    /// the margin was invalid — for error reporting only
    /// ([`MarginDiag`]).
    pub margin: MarginDiag,
    /// **The classifier's verdict: is subdivision futile?** Recorded
    /// where the escalation is minted, as a definite outcome records its
    /// sign: `true` when interval classification found the enclosure
    /// wholly inside one open sliver band, `(zero, escalate)` or its
    /// mirror, and no smaller box could decide it (DESIGN Q1: such an
    /// enclosure is *terminal* for the driver). Interval enclosures shrink
    /// monotonically, so a sub-box's stays inside the band its parent's
    /// was inside. A margin carrying a bound ([`Margin::less`]) can leave
    /// it, since a bound read off an enclosure shrinks with the box; that
    /// it is in band at every smaller bound too is how a final one is told
    /// today. `false` for every other escalation: a straddling enclosure,
    /// a point margin, a poisoned one, and every escalation minted outside
    /// the classifier. The driver reads this, never the margin.
    ///
    /// It answers that one question, not D9's row-1 terminal-vs-curable
    /// axis in full: a `Value`-kind escalation is terminal there (a
    /// statement about the input), and reads `false` here, because no
    /// box is being subdivided.
    ///
    /// The field is public like its neighbours, so what keeps a caller
    /// from writing `true` on a straddle is
    /// `scripts/gates/reporting-margin-door.sh`, which pins such
    /// literals in production code to none: gate-held, not type-held.
    pub terminal_sliver: bool,
    /// The band the margin was classified against.
    pub band: Band,
    /// The decision that was being made.
    pub predicate: crate::Predicate,
}

/// **A sign the classifier left open** ([`Decide::sign_within`]'s error):
/// what [`Indeterminate`] is, but for the decision, which a scalar's
/// classifier cannot know. A door of the funnel ([`crate::k_stats`]) names
/// it ([`OpenSign::named`]), so an escalation that travels names its
/// decision and one read raw does not pass for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenSign {
    /// What the classifier saw ([`Indeterminate::margin`]).
    pub margin: MarginDiag,
    /// Whether subdivision is futile ([`Indeterminate::terminal_sliver`]).
    pub terminal_sliver: bool,
    /// The band the margin was classified against.
    pub band: Band,
}

impl OpenSign {
    /// **The escalation of the decision `name`** left open here. The funnel's
    /// doors call it and record what it gives; elsewhere it escalates off the
    /// record.
    #[must_use]
    pub fn named(self, name: crate::Predicate) -> Indeterminate {
        let Self {
            margin,
            terminal_sliver,
            band,
        } = self;
        Indeterminate {
            margin,
            terminal_sliver,
            band,
            predicate: name,
        }
    }

    /// **The sign of a floor short of `band`'s escalation**, open where the
    /// whole of `floor` lies past the band's zero, and `None` anywhere else.
    /// Final as the classifier has it: at a scalar that certifies, where it
    /// holds the floor itself (`held`), and never for one held as an `f64`
    /// bound, which can rise on a smaller box and is in the band all the same.
    pub(crate) fn of_a_short_floor(
        floor: MarginDiag,
        held: bool,
        band: Band,
        witness: Witness,
    ) -> Option<Self> {
        let (lo, hi) = floor.ends()?;
        let open = (band.zero < lo && hi < band.escalate).then_some(Self {
            margin: floor,
            terminal_sliver: witness == Witness::Exact,
            band,
        });
        if held {
            open
        } else {
            open.map(Self::a_split_may_decide)
        }
    }

    /// **An open sign over the two `ends` of one bounded quantity**. A
    /// split narrows the ends, so it may decide them, but for ends in one
    /// sliver: the quantity is in it at every member, and that is final.
    pub(crate) fn over_ends(ends: MarginDiag, against: Against, witness: Witness) -> Self {
        let band = against.band();
        Self {
            margin: ends.ends_held_at(witness),
            band,
            terminal_sliver: ends.in_one_sliver(band),
        }
    }

    /// [`Indeterminate::in_band`], of a sign no decision has named.
    pub(crate) fn in_band(&self) -> bool {
        self.margin.kind() == MarginKind::Value || self.terminal_sliver || self.margin.open()
    }

    /// This sign where a smaller box may decide it: final no more, and in the
    /// band where it was ([`Self::in_band`]).
    pub(crate) fn a_split_may_decide(self) -> Self {
        Self {
            margin: self.margin.with_open(self.in_band()),
            terminal_sliver: false,
            ..self
        }
    }
}

/// **The mark a [`Predicate`](crate::Predicate) slot carries where no
/// decision was made**: what the K recorder holds for a reading taken
/// outside every decide door. It is a mark, never a funnel name: no
/// decision is made under it, and an [`Indeterminate`] a door returns
/// never holds it.
pub const UNNAMED_PREDICATE: crate::Predicate = crate::Predicate::UNNAMED;

/// The unified sub-ε_input recourse sentence (the two-tolerance
/// principle, D4 ¶1 addendum, #129): below ε_input, "exactly on the
/// coincidence" and "in the ambiguity band" are ONE user situation —
/// coincident at any precision the user could care about — with one
/// recourse, phrased once, here. The margin rides the error payload as
/// data; kernel semantics keep the distinction.
///
/// **The levers, and only the levers.** D4 ¶1 (i) offers *tighten the
/// tolerance* on the band-decided arms alone, "phrased conditionally
/// and with the value the margin gives", so no tolerance arm can be a
/// `&'static str`: the value comes from the margin. A site holding the
/// escalation composes the whole ending through
/// [`Indeterminate::ending`], which adds that arm where the margin
/// gives one; a site whose verdict is definite has no size to tighten
/// below and composes this fragment alone.
///
/// Message-pinning tests pin the fragment with `contains`, never with
/// full-string pins that rot.
pub const COINCIDENCE_RECOURSE: &str = crate::coincidence_move_arm!();

/// [`COINCIDENCE_RECOURSE`] as a whole ending, labelled: the recourse of
/// a reading in band that no margin sizes.
pub const MOVE_RECOURSE: &str = crate::move_recourse!();

/// The one recourse for a quantity the floating-point format cannot
/// hold — a length that overflows the norm or underflows to zero while
/// its direction is good. No tolerance reaches it, so it never rides
/// with [`COINCIDENCE_RECOURSE`]; every site that refuses on the
/// format's range composes this fragment, and message-pinning tests pin
/// it with `contains`.
pub const RANGE_RECOURSE: &str = crate::range_recourse!();

/// [`RANGE_RECOURSE`] labelled as a whole ending, `Recourse: {it}`: the
/// spelling for a site that returns its recourse as a `&'static str`.
pub const RANGE_ENDING: &str = concat!("Recourse: ", crate::range_recourse!());

/// [`RANGE_RECOURSE`] as a literal for `concat!`; both constants are
/// defined through it, so the fragment has one spelling.
#[doc(hidden)]
#[macro_export]
macro_rules! range_recourse {
    () => {
        "scale the geometry into the session's range"
    };
}

/// What a direction-length decision decides, in words: the one subject
/// every door that asks whether a direction vector has any length
/// renders (`UnitVec3Error::Escalated`, and the decision-word tables of
/// `topo`'s Boolean, `profile`'s path validation and `editor-core`'s
/// evaluation), so the question reads the same wherever it escalates.
pub const DIRECTION_LENGTH_SUBJECT: &str = "whether a direction has any length";

/// [`COINCIDENCE_RECOURSE`] at a split, whose plane is the first
/// lever.
pub const SPLIT_PLANE_RECOURSE: &str = crate::split_plane_recourse!();

/// [`SPLIT_PLANE_RECOURSE`] as a literal, for `concat!`.
#[doc(hidden)]
#[macro_export]
macro_rules! split_plane_recourse {
    () => {
        "move the split plane or the geometry"
    };
}

/// The one ending of a refusal that only a kernel defect reaches:
/// nothing the user changes in the model is a way through, so the
/// sentence says so plainly and asks for the report.
///
/// **An ending, not a recourse: a whole sentence, marker included.**
/// The `*_RECOURSE` neighbours are repairs a site labels `Recourse:`;
/// a dead end is not a recourse and carries no
/// such label, and the words that say there is none ARE the marker a
/// refusal's shape is checked by (`test_utils::refusal::recourse_markers`
/// counts `There is no way through`). So a site appends this after its
/// own sentence and adds nothing: the ending is here, whole, once.
///
/// A site that must compose it into a `&'static str` reaches the same
/// literal through the hidden `geom_core::kernel_defect_ending!` macro.
pub const KERNEL_DEFECT_ENDING: &str = crate::kernel_defect_ending!();

/// [`KERNEL_DEFECT_ENDING`] where the thing refused may have been
/// READ rather than built: a body or record at rest, which a damaged
/// file reaches as surely as a defective operation does. The user's
/// report is the same; what it is about is not, so the sentence names
/// both. A refusal over something the kernel computed on the spot — a
/// description the constructors already validated — ends in
/// [`KERNEL_DEFECT_ENDING`], since no file stands between them.
pub const KERNEL_OR_FILE_DEFECT_ENDING: &str = crate::kernel_or_file_defect_ending!();

/// The ending of a refusal the import door reads past the file's
/// declared coincidence distance, where the file's own data contradicts
/// itself or states what no construction produces: nothing the user
/// changes in the model is a way through, and the file, not the kernel,
/// is what the report is about.
pub const DAMAGED_FILE_ENDING: &str = crate::damaged_file_ending!();

/// The subject a door states for an escalation whose decision it has no
/// words for: a name its table does not carry. One phrase for every
/// door, so the refusal-shape guard can read it as no subject: a row that
/// renders it is red unless admitted by name.
pub const UNNAMED_DECISION: &str = "an unnamed decision";

/// The one ending of a refusal at a shape or configuration the kernel
/// does not build or check yet: nothing the user changes gets through
/// today, and nothing is wrong with what they asked for.
pub const NOT_YET_ENDING: &str = crate::not_yet_ending!();

/// [`NOT_YET_ENDING`] as a literal for `concat!`.
#[doc(hidden)]
#[macro_export]
macro_rules! not_yet_ending {
    () => {
        "There is no way through yet"
    };
}

/// The qualifier a refusal at a kernel approximation limit puts on its
/// one recourse, loosening the tolerance (D4 ¶1 (i)): a kernel
/// approximation limit — an offset fit that stalls, a quadrature budget
/// spent, a built curve's residual — leaves the user no lever but ε,
/// and the kernel falling short there may be a defect.
///
/// **It follows the lever, not stands alone.** It ends the message, but
/// only after the site's own lever and the value its payload gives
/// (`Recourse: loosen the tolerance to {best} m or more, `), appended
/// after a comma so the value stays in the one sentence the marker
/// labels. A site whose payload gives no value writes the whole
/// sentence [`KERNEL_LIMIT_RECOURSE`]. A refusal that names any other
/// recourse — a geometry lever such as splitting the face — names that
/// instead, and no loosening at all: this is for the site that would
/// otherwise name none.
///
/// A site that must compose it into a `&'static str` reaches the same
/// literal through the hidden `geom_core::kernel_limit_last_resort!`
/// macro.
pub const KERNEL_LIMIT_LAST_RESORT: &str = crate::kernel_limit_last_resort!();

/// The whole last-resort recourse for a site whose payload gives no
/// value to size the loosening to: the lever, then
/// [`KERNEL_LIMIT_LAST_RESORT`].
pub const KERNEL_LIMIT_RECOURSE: &str = crate::kernel_limit_recourse!();

/// [`KERNEL_DEFECT_ENDING`] as a literal, for `concat!` at a site
/// whose prose is a `&'static str` (a constant cannot be spliced into
/// one). The constant is defined through this macro, so the two are
/// one spelling.
#[doc(hidden)]
#[macro_export]
macro_rules! kernel_defect_ending {
    () => {
        "There is no way through: this is a kernel defect; report it"
    };
}

/// [`COINCIDENCE_RECOURSE`]'s geometry arm as a literal, for `concat!`;
/// see `kernel_defect_ending!`.
#[doc(hidden)]
#[macro_export]
macro_rules! coincidence_move_arm {
    () => {
        "move the geometry"
    };
}

/// [`KERNEL_LIMIT_LAST_RESORT`] as a literal, for `concat!`; see
/// `kernel_defect_ending!`.
#[doc(hidden)]
#[macro_export]
macro_rules! kernel_limit_last_resort {
    () => {
        "as a last resort; this refusal may indicate a kernel bug worth reporting"
    };
}

/// [`KERNEL_LIMIT_RECOURSE`] as a literal, for `concat!`; see
/// `kernel_defect_ending!`.
#[doc(hidden)]
#[macro_export]
macro_rules! kernel_limit_recourse {
    () => {
        concat!(
            "Recourse: loosen the tolerance, ",
            $crate::kernel_limit_last_resort!()
        )
    };
}

/// **The move a site names more closely, as a lever**:
/// `move_lever!("so the surfaces clearly part")` is `move the geometry so
/// the surfaces clearly part`, the fragment [`COINCIDENCE_RECOURSE`] and
/// the site's condition, for a slot a recourse label is put before (a
/// `LeverOnly`'s or a `SizedDecision`'s `lever`, a refusal's own
/// sentence). The literal must start with `so `, checked at compile
/// time; that form is an expression, not a literal, so it does not nest
/// in `concat!`. `move_recourse!` is this lever labelled. Its `@words`
/// arm is the two macros' shared inner form, which skips the check; no
/// crate but this one names it (`scripts/gates/recourse-ending-by-hand.sh`).
#[doc(hidden)]
#[macro_export]
macro_rules! move_lever {
    (@words $so:expr) => {
        concat!($crate::coincidence_move_arm!(), " ", $so)
    };
    ($so:expr) => {{
        const _: () = assert!(
            $crate::predicate::continues_with_so($so),
            "move_lever!'s condition starts with \"so \""
        );
        $crate::move_lever!(@words $so)
    }};
}

/// [`MOVE_RECOURSE`] as a literal, for `concat!`; see
/// `kernel_defect_ending!`. With a literal, `move_lever!` labelled, as
/// a whole ending: `move_recourse!("so the surfaces clearly part")` is
/// `Recourse: move the geometry so the surfaces clearly part`. The
/// literal must start with `so `, checked at compile time; that form is
/// an expression, not a literal, so it does not nest in `concat!`.
#[doc(hidden)]
#[macro_export]
macro_rules! move_recourse {
    () => {
        concat!("Recourse: ", $crate::coincidence_move_arm!())
    };
    ($so:expr) => {{
        const _: () = assert!(
            $crate::predicate::continues_with_so($so),
            "move_recourse!'s condition starts with \"so \""
        );
        concat!("Recourse: ", $crate::move_lever!(@words $so))
    }};
}

/// Whether `s` starts with `so `: `move_recourse!`'s condition, checked
/// at compile time.
#[doc(hidden)]
#[must_use]
pub const fn continues_with_so(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() > 3 && b[0] == b's' && b[1] == b'o' && b[2] == b' '
}

/// [`KERNEL_OR_FILE_DEFECT_ENDING`] as a literal, for `concat!`; see
/// `kernel_defect_ending!`.
#[doc(hidden)]
#[macro_export]
macro_rules! kernel_or_file_defect_ending {
    () => {
        "There is no way through: this is a kernel defect or a damaged file; report it"
    };
}

/// [`DAMAGED_FILE_ENDING`] as a literal, for `concat!`; see
/// `kernel_defect_ending!`.
#[doc(hidden)]
#[macro_export]
macro_rules! damaged_file_ending {
    () => {
        concat!(
            "There is no way through: the file is damaged; report it ",
            $crate::to_the_files_writer!()
        )
    };
}

/// Whom a damaged file is reported to, as a literal for `concat!`: the
/// one spelling every sentence that names a damaged file shares
/// ([`DAMAGED_FILE_ENDING`], [`UNREADABLE_FILE_MARGIN_NOTE`], and the
/// import door's miss that may persist past ε_in).
#[doc(hidden)]
#[macro_export]
macro_rules! to_the_files_writer {
    () => {
        "to the program that wrote it"
    };
}

/// **How an undecided decision's refusal ends** (D4 ¶1 (i)), with the
/// decision's own lever: the kind a door's closed decision type gives
/// each decision it renders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndingKind {
    /// A size the user may intend, which a smaller ε decides for the
    /// request: the lever, and the conditional, valued tolerance arm
    /// ([`Indeterminate::ending`]).
    Sized(&'static str),
    /// No size a smaller ε decides for the request (an angle, a gauge,
    /// an exact-order comparison, a threshold that grows as ε shrinks):
    /// the lever alone, noted where the margin could not be read
    /// ([`Indeterminate::lever_ending`]).
    Lever(&'static str),
}

impl EndingKind {
    /// The lever, after "Recourse: ".
    #[must_use]
    pub const fn lever(self) -> &'static str {
        match self {
            Self::Sized(lever) | Self::Lever(lever) => lever,
        }
    }

    /// The same kind with another lever: a site whose levers are its
    /// own keeps the decision's kind.
    #[must_use]
    pub const fn with_lever(self, lever: &'static str) -> Self {
        match self {
            Self::Sized(_) => Self::Sized(lever),
            Self::Lever(_) => Self::Lever(lever),
        }
    }

    /// The ending of `source` under this kind, read at the build.
    #[must_use]
    pub fn end(self, source: &Indeterminate) -> String {
        match self {
            Self::Sized(lever) => source.ending(lever),
            Self::Lever(lever) => source.lever_ending(lever),
        }
    }

    /// `source`'s payload, what its reading is, and this kind's ending:
    /// the sentence for a door that states its own subject before it.
    #[must_use]
    pub fn under(self, source: &Indeterminate) -> IndeterminateUnder<'_> {
        match self {
            Self::Sized(lever) => source.under(lever),
            Self::Lever(lever) => source.under_lever(lever),
        }
    }
}

/// The one answer a refusal gives when the table that routes its
/// recourse by predicate name does not carry the name that escalated:
/// it states the hole. The name is routing, so it stays on the escalation
/// ([`Indeterminate::predicate`]) rather than in the sentence. Never a
/// category asserted over the unknown name, never silence — both read as
/// a statement about the escalation, and neither is one anybody made.
///
/// Every `Display` that routes a recourse by predicate name composes
/// this on its fall-through arm, through [`Indeterminate::ending_by`].
/// The home is here, with the ending it tails, so a routing table in
/// any crate reaches it; `editor-core`'s decision table is the one that
/// routes by name today.
///
/// **It reports an absence, never a denial.** The refusal it tails has
/// already rendered [`Indeterminate`]'s own Display, which ends in
/// [`COINCIDENCE_RECOURSE`] — real advice. So this says the TABLE holds
/// nothing further, not that the advice above is not advice; a door
/// that has DECIDED a predicate needs nothing further says so itself
/// rather than reaching this sentence.
#[derive(Debug, Clone, Copy)]
pub struct MissingRecourse;

impl fmt::Display for MissingRecourse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no recourse is recorded for this decision")
    }
}

/// Borrowed margin-payload view of an [`Indeterminate`]: the
/// margin/enclosure data and the band — WITHOUT the shared recourse
/// tail, and without the predicate's name, which is routing a developer
/// reads in `Debug` rather than anything the person holding the mouse
/// can act on. For per-site Display impls that compose the
/// two-tolerance message themselves (site context + this payload +
/// [`COINCIDENCE_RECOURSE`]) and must not double the recourse; the
/// bare [`Indeterminate`] Display is this payload plus the shared
/// tail.
///
/// Where a gate rejected a sign it decided past the band
/// ([`MarginDiag::rejected_sign`]), which a lead that calls the refusal
/// undecided does not tell, the payload says so after the placement,
/// " — {word}", so every composition of a payload and an ending tells
/// it, whoever's ending follows. A reading past the band that no gate
/// tagged (a bound reported where it stands) was decided by nobody, and
/// gets no word.
#[derive(Debug, Clone, Copy)]
pub struct IndeterminatePayload<'a>(&'a Indeterminate);

/// [`Indeterminate::undecided`]'s sentence, rendered by its `Display`.
#[derive(Debug, Clone, Copy)]
pub struct UndecidedRefusal<'a, S, E> {
    subject: S,
    cause: &'a Indeterminate,
    ending: E,
}

impl<S: fmt::Display, E: fmt::Display> fmt::Display for UndecidedRefusal<'_, S, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            subject,
            cause,
            ending,
        } = self;
        write!(
            f,
            concat!(crate::undecided!("{}", payload), ". {}"),
            subject,
            cause.payload(),
            ending
        )
    }
}

/// **The verdict of a decision no reading settled, as a clause**:
/// `undecided!("whether …")` is `"whether … is undecided"`, and
/// `undecided!()` the verdict alone, and `undecided!("whether …",
/// payload)` the clause with its payload's joint, `"whether … is
/// undecided: {}"`. The one spelling of that word and that joint, for a
/// sentence that carries no payload (an at-rest finding, a clause inside
/// a longer reason), for one whose ending is someone else's, and for
/// [`Indeterminate::undecided`]'s.
#[doc(hidden)]
#[macro_export]
macro_rules! undecided {
    () => {
        " is undecided"
    };
    ($subject:expr) => {
        concat!($subject, $crate::undecided!())
    };
    ($subject:expr, payload) => {
        concat!($crate::undecided!($subject), ": {}")
    };
}

impl fmt::Display for IndeterminatePayload<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (zero, escalate) = (self.0.band.zero, self.0.band.escalate);
        let margin = self.0.margin;
        let noun = match margin.kind() {
            MarginKind::Enclosure => "enclosure",
            MarginKind::Value | MarginKind::Invalid => "margin",
        };
        match margin.placement(self.0.band) {
            // A zero verdict of a decision that does not pass at zero,
            // carried with the margin its band decided.
            Placement::ZeroBand => {
                write!(f, "{noun} {margin:e} lies within the zero band (±{zero:e})")
            }
            // A decided sign on the side the decision does not pass, or
            // a bound reported where it stands past the band (a declared
            // pair's reach, read above as no sign passes).
            Placement::Past => write!(
                f,
                "{noun} {margin:e} lies past the ambiguity band ({zero:e}, {escalate:e})"
            ),
            Placement::Undecided if margin.kind() == MarginKind::Value => write!(
                f,
                "margin {margin:e} lies inside the ambiguity band ({zero:e}, {escalate:e})"
            ),
            // A proof decided it, so the enclosure is only where the
            // numbers stand.
            Placement::Undecided if margin.marked_proven() => write!(
                f,
                "enclosure {margin:e} reaches into the ambiguity band ({zero:e}, {escalate:e})"
            ),
            Placement::Undecided => write!(
                f,
                "enclosure {margin:e} cannot be classified against the ambiguity \
                 band ({zero:e}, {escalate:e})"
            ),
            Placement::Invalid => write!(
                f,
                "margin is invalid (NaN or a refused enclosure) against the ambiguity \
                 band ({zero:e}, {escalate:e})"
            ),
        }?;
        match self.0.payload_word() {
            Some(word) => write!(f, " — {word}"),
            None => Ok(()),
        }
    }
}

/// **Which escalation edges of its band an undecided reading reaches**
/// ([`Indeterminate::edge_reach`]): on each side, whether some value
/// the reading holds stands at or past the edge the classifier held it
/// against. A verdict, read as two bits, never the number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeReach {
    /// Some value lies at or below `-escalate`.
    pub below: bool,
    /// Some value lies at or above `escalate`.
    pub above: bool,
}

impl EdgeReach {
    /// Neither edge is reached: every value the reading holds lies
    /// strictly inside the band.
    #[must_use]
    pub const fn inside(self) -> bool {
        !self.below && !self.above
    }
}

impl Indeterminate {
    /// **Which of the band's escalation edges this reading reaches**
    /// ([`EdgeReach`]): whether it is undecided for lying in the band, or
    /// for spanning past it. A point margin the classifier left undecided
    /// reaches neither. An enclosure reaches the side its end stands on
    /// at or past the edge: a box wider than the band, or a straddle (a
    /// bound decided past the band beside a datum decided zero,
    /// [`crate::ladder::data_beneath_sum`]), whose hull is no set of
    /// values but whose upper end the band does not answer for. A
    /// poisoned reading holds nothing, and reaches both.
    ///
    /// It differs from [`Self::in_band`] on an enclosure straddling zero
    /// inside both edges: every value lies in the band, and a finer reading
    /// may still decide it.
    #[must_use]
    pub fn edge_reach(&self) -> EdgeReach {
        self.margin.edge_reach(self.band)
    }

    /// **Whether some value the reading holds may lie in the band's zero**.
    /// A point margin the classifier left undecided lies past it, as does an
    /// enclosure with both its ends on one side of it, whether or not it
    /// reaches the escalation. A poisoned reading holds nothing, and may be
    /// zero.
    #[must_use]
    pub fn may_be_zero(&self) -> bool {
        let nearest = self.margin.magnitudes().map(|(near, _)| near);
        nearest.is_none_or(|near| near <= self.band.zero)
    }

    /// **Whether the reading lies in the band**: a point margin the
    /// classifier left undecided, or an enclosure wholly inside one sliver
    /// band. One straddling the band's edge is not, nor is a poisoned
    /// margin, nor an escalation of several readings of which one is not
    /// ([`crate::k_stats::read_in_turn_with`]).
    ///
    /// **It says nothing of the box's members**, nor whether a split helps:
    /// a margin under a bound may lie in the band here and past it at a member
    /// or on a smaller box, whose bound is smaller. That every member lies in
    /// the band is [`Indeterminate::terminal_sliver`].
    #[must_use]
    pub fn in_band(&self) -> bool {
        self.open_sign().in_band()
    }

    /// The reading, without the decision it was read for.
    fn open_sign(&self) -> OpenSign {
        OpenSign {
            margin: self.margin,
            terminal_sliver: self.terminal_sliver,
            band: self.band,
        }
    }

    /// **Whether the reading is an enclosure that lies in the band**:
    /// [`Self::in_band`] of an enclosure, and never of a point margin.
    #[must_use]
    pub fn encloses_in_band(&self) -> bool {
        self.terminal_sliver || self.margin.open()
    }

    /// **Whether the reading is an enclosure some of whose values are zero
    /// in the band**: another reading of the same quantity may then be the
    /// one that shows it zero. A point margin is undecided only between the
    /// zero and the escalation, and a poisoned one encloses nothing, so
    /// neither is.
    #[must_use]
    pub fn encloses_a_zero(&self) -> bool {
        self.margin.kind() == MarginKind::Enclosure
            && self
                .margin
                .ends()
                .is_some_and(|(lo, hi)| lo <= self.band.zero && hi >= -self.band.zero)
    }

    /// This escalation where a smaller box may decide it: final no more,
    /// and in the band where it was ([`Self::in_band`]).
    #[must_use]
    pub fn a_split_may_decide(self) -> Self {
        let OpenSign {
            margin,
            terminal_sliver,
            band: _,
        } = self.open_sign().a_split_may_decide();
        Self {
            margin,
            terminal_sliver,
            ..self
        }
    }

    /// This escalation read on `margin`, in the band where it was.
    pub(crate) fn on(self, margin: MarginDiag) -> Self {
        Self {
            margin: margin.with_open(self.margin.open()),
            ..self
        }
    }

    /// **This escalation beside a reading that did not settle**: final no
    /// more, since a narrower box may settle the other, and no reading in
    /// the band.
    #[must_use]
    pub fn beside_unsettled(self) -> Self {
        Self {
            margin: self.margin.with_open(false),
            terminal_sliver: false,
            ..self
        }
    }

    /// The decision this escalation was decided under, as the family `D`
    /// declares it: `None` where another family decided it
    /// ([`crate::decision::Decision::of`]).
    #[must_use]
    pub fn decided<D: crate::decision::Decision>(&self) -> Option<D> {
        D::of(self.predicate)
    }

    /// The margin-payload view (name + margin data + band, no recourse
    /// tail) — see [`IndeterminatePayload`].
    pub fn payload(&self) -> IndeterminatePayload<'_> {
        IndeterminatePayload(self)
    }

    /// **An undecided refusal's sentence** (D4 ¶1):
    /// `{subject} is undecided: {payload}. {ending}` — the question the
    /// decision asks, this escalation's [`Indeterminate::payload`], and
    /// the refusal's ending, whether a decision's table composes it or
    /// the door holds a constant one. The one spelling of that shape,
    /// for every door's Display.
    #[must_use]
    pub fn undecided<S: fmt::Display, E: fmt::Display>(
        &self,
        subject: S,
        ending: E,
    ) -> UndecidedRefusal<'_, S, E> {
        UndecidedRefusal {
            subject,
            cause: self,
            ending,
        }
    }

    /// **The whole ending this escalation's refusal carries** (D4 ¶1
    /// (i)): `levers` — the ones the door holding it has, such as
    /// [`COINCIDENCE_RECOURSE`] — labelled `Recourse:`, and, where the
    /// margin gives a value, the conditional tolerance arm below which
    /// a smaller tolerance decides the margin passing.
    ///
    /// The classifier's escalation is a band-decided arm (the margin
    /// lies inside the ambiguity band, or is unreadable) of a decision
    /// that passes on a nonzero sign — a coincidence it could not rule
    /// out — so the arm belongs here and its value is the margin's. A
    /// gate's rejection carries the signs its gate passes, and the arm
    /// is offered only where a smaller tolerance decides the margin onto
    /// one of them: never for a decided sign the gate rejects, nor for a
    /// zero on the side it rejects. The words are
    /// [`MarginDiag::sized_recourse`]'s, which is also where an
    /// undecided enclosure and an unreadable margin lose the offer:
    /// neither names a tolerance that decides. Each takes its own first
    /// lever in front of the door's instead. An enclosure the band
    /// leaves undecided over a box can be subdivided, unless no smaller box
    /// could decide it ([`Indeterminate::terminal_sliver`]). A margin
    /// nobody could read at a build is a question about the operation's
    /// inputs, and takes the build's note ([`UNREADABLE_MARGIN_NOTE`]).
    #[must_use]
    pub fn ending(&self, levers: &str) -> String {
        self.ending_with(levers, KindLever::Inputs, UNREADABLE_MARGIN_NOTE)
    }

    /// [`Indeterminate::ending`] for a reader over stored geometry, with
    /// `unreadable` the note a poisoned margin takes: the one its
    /// reader's door gives. That note speaks for the poison, so no
    /// operation's inputs are named in front of the levers.
    #[must_use]
    pub fn ending_noted(&self, levers: &str, unreadable: &str) -> String {
        self.ending_with(levers, KindLever::Door, unreadable)
    }

    /// **The ending of a decision on no size the user chose**, read at
    /// the build (D4 ¶1 (i)): `levers` alone, labelled `Recourse:`, since
    /// no smaller tolerance is its recourse, and
    /// [`UNREADABLE_MARGIN_NOTE`] after them on a margin nobody could
    /// read. Fixed to the build reading: a reader over stored geometry
    /// takes its own note instead.
    #[must_use]
    pub fn lever_ending(&self, levers: &str) -> String {
        lever_recourse(levers, self.margin.unreadable_note(UNREADABLE_MARGIN_NOTE))
    }

    /// **The ending a door's decision table gives this escalation**, read
    /// at the build: its row's kind ([`EndingKind::end`]), or, with no
    /// row, the sized ending followed by the hole
    /// ([`MissingRecourse`]).
    #[must_use]
    pub fn ending_by(&self, kind: Option<EndingKind>) -> String {
        match kind {
            Some(kind) => kind.end(self),
            None => format!(
                "{} — {}",
                self.ending(COINCIDENCE_RECOURSE),
                MissingRecourse
            ),
        }
    }

    /// The ending, with `poisoned` the lever an unreadable margin puts
    /// in front of the door's.
    fn ending_with(&self, levers: &str, poisoned: KindLever, unreadable: &str) -> String {
        let lever = match self.reading().1 {
            KindLever::Inputs => poisoned,
            lever => lever,
        };
        let levers = match lever {
            KindLever::Subdivide => {
                format!("subdivide the parameter box for a tighter enclosure, or {levers}")
            }
            KindLever::Inputs => format!("check the operation's inputs upstream, then {levers}"),
            KindLever::Door => levers.to_owned(),
        };
        self.margin.sized_recourse(
            self.band,
            SizedWords {
                lever: &levers,
                size: "size",
                passes: self.passes(),
                no_size: None,
                unreadable,
                refused: RefusedReading::AsShown,
            },
        )
    }

    /// **What this reading is, and the lever its margin kind puts first**
    /// — the word read from what the margin shows the refused decision
    /// ([`MarginDiag::shows`]) and its kind alone, never from which route
    /// carried it, so a class says one thing and its ending
    /// ([`Indeterminate::ending`], the same class) agrees. Read for the
    /// word by [`UnderTail`] and by [`Indeterminate::ending`] for the
    /// lever.
    ///
    /// A reading past the band has no word here: whether a sign was
    /// decided there is the gate's tag, which the payload reads. A
    /// reading that shows no size stays off every sign the decision
    /// passes at any smaller tolerance, and a zero the symbolic tier
    /// proved is no size the user may intend, which no subdivision
    /// unproves. Every other reading says what it is; what a tolerance
    /// does for it is the ending's.
    fn reading(&self) -> (Option<&'static str>, KindLever) {
        let (margin, band) = (self.margin, self.band);
        let undecided_value =
            margin.kind() == MarginKind::Value || margin.placement(band) == Placement::ZeroBand;
        match margin.shows(band, self.passes()) {
            // Past the band: a gate's rejection says so in the payload
            // ([`IndeterminatePayload`]), and a bound reported where it
            // stands was decided by nobody.
            Shows::Past | Shows::Refused => (None, KindLever::Door),
            Shows::Unreadable => (None, KindLever::Inputs),
            Shows::NoSize if margin.marked_proven() => (
                Some("a zero the symbolic tier proved, which no tolerance makes a size"),
                KindLever::Door,
            ),
            Shows::NoSize => (
                Some("a reading with no size on the side this decision accepts"),
                KindLever::Door,
            ),
            Shows::Offer(_) | Shows::Floor | Shows::Unresolved if margin.may_be_exact() => (
                Some("a zero within the tolerance, which may be exact"),
                KindLever::Door,
            ),
            Shows::Offer(_) | Shows::Floor | Shows::Unresolved if undecided_value => {
                (Some("a near-coincidence"), KindLever::Door)
            }
            Shows::Offer(_) | Shows::Floor | Shows::Unresolved if self.terminal_sliver => {
                (None, KindLever::Door)
            }
            Shows::Offer(_) | Shows::Floor | Shows::Unresolved if !margin.over_a_box() => {
                (None, KindLever::Door)
            }
            Shows::Offer(_) | Shows::Floor | Shows::Unresolved => (None, KindLever::Subdivide),
        }
    }
}

/// The lever a margin kind puts in front of the door's
/// ([`Indeterminate::reading`]).
#[derive(Clone, Copy)]
enum KindLever {
    /// An enclosure subdivision can still tighten.
    Subdivide,
    /// An unreadable margin, at a build: the operation's inputs.
    Inputs,
    /// The door's levers alone.
    Door,
}

impl Indeterminate {
    /// The signs the refused decision passes: its gate's, on a gate's
    /// rejection; a nonzero sign otherwise (a coincidence the classifier
    /// could not rule out).
    fn passes(&self) -> SizedPass {
        self.margin.tag().map_or(SizedPass::NonZero, |r| r.passes)
    }

    /// This escalation, its undecided reading tagged as a decision
    /// passing only `passes` left it ([`MarginDiag::undecided_passing`]).
    pub(crate) fn undecided_passing(mut self, passes: SizedPass) -> Self {
        self.margin = self.margin.undecided_passing(passes);
        self
    }

    /// The word this escalation's payload says after its placement, read
    /// from the gate's tag alone: where a gate rejected a nonzero sign. A
    /// rejected zero's verdict is told by its placement.
    fn payload_word(&self) -> Option<&'static str> {
        matches!(
            self.margin.rejected_sign(),
            Some(Sign::Positive | Sign::Negative)
        )
        .then_some("a decided sign this decision cannot use")
    }

    /// Whether [`Indeterminate::ending`] offers a tolerance: a smaller
    /// one a run admits, above [`EPS_MIN`](crate::tolerance::EPS_MIN) (D4 ¶4), decides the margin
    /// onto a sign the refused decision passes.
    /// For a door that re-quotes an escalation at a reading it meters,
    /// which only an escalation with a tolerance to offer can be.
    #[must_use]
    pub fn offers_tolerance(&self) -> bool {
        self.offer().is_some()
    }

    /// The tolerance [`Indeterminate::ending`] offers, as it tells it:
    /// the one reading of whether this refusal offers one.
    fn offer(&self) -> Option<Told> {
        match self.margin.shows(self.band, self.passes()) {
            Shows::Offer(offer) => Some(offer),
            _ => None,
        }
    }

    /// **The band at the tolerance this refusal offers**: `(ε′, K·ε′)`,
    /// `ε′` the tolerance [`Indeterminate::ending`] offers to tighten
    /// below, the float its sentence spells, and `K` this escalation's
    /// band's. At it the refused margin stands at or past the
    /// escalation edge, so a reading decided in it is decided as a run
    /// at the offered tolerance decides it. `None` where the refusal
    /// offers no tolerance ([`Indeterminate::offers_tolerance`]).
    #[must_use]
    pub fn offered_band(&self) -> Option<Band> {
        let k = self.band.k();
        self.offer()?.spelled().map(|eps| {
            Band::from_thresholds(eps, k).unwrap_or_else(|e| {
                unreachable!("an offered tolerance is above the least a run admits: {e:?}")
            })
        })
    }
}

/// The escalation's sentence under [`COINCIDENCE_RECOURSE`].
impl fmt::Display for Indeterminate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.under(COINCIDENCE_RECOURSE))
    }
}

/// An [`Indeterminate`] rendered with what its reading is and the
/// LEVERS the door supplies in place of [`COINCIDENCE_RECOURSE`]. The
/// ending itself, label, the margin kind's own first lever and the
/// valued tolerance arm, is [`Indeterminate::ending`]'s; the bare
/// [`Indeterminate`] Display is this view under
/// [`COINCIDENCE_RECOURSE`].
#[derive(Debug, Clone, Copy)]
pub struct IndeterminateUnder<'a> {
    diag: &'a Indeterminate,
    recourse: &'a str,
    lever_only: bool,
}

impl Indeterminate {
    /// This escalation's sentence with `recourse` as the levers the
    /// door has — see [`IndeterminateUnder`].
    pub fn under<'a>(&'a self, recourse: &'a str) -> IndeterminateUnder<'a> {
        IndeterminateUnder {
            diag: self,
            recourse,
            lever_only: false,
        }
    }

    /// [`Indeterminate::under`] for a decision on no size the user chose:
    /// the ending is [`Indeterminate::lever_ending`]'s, `lever` alone.
    pub fn under_lever<'a>(&'a self, lever: &'a str) -> IndeterminateUnder<'a> {
        IndeterminateUnder {
            diag: self,
            recourse: lever,
            lever_only: true,
        }
    }
}

impl<'a> IndeterminateUnder<'a> {
    /// What this sentence says after its payload ([`Indeterminate::payload`]):
    /// the reading's advice and its ending, for a sentence that says the
    /// payload in a place of its own.
    #[must_use]
    pub fn tail(self) -> UnderTail<'a> {
        UnderTail(self)
    }
}

/// What an [`IndeterminateUnder`] says after its payload
/// ([`IndeterminateUnder::tail`]).
#[derive(Debug, Clone, Copy)]
pub struct UnderTail<'a>(IndeterminateUnder<'a>);

impl fmt::Display for IndeterminateUnder<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.diag.payload(), self.tail())
    }
}

impl fmt::Display for UnderTail<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let UnderTail(under) = self;
        match (under.diag.payload_word(), under.diag.reading().0) {
            (Some(_), _) => f.write_str("; ")?,
            (None, Some(reading)) => write!(f, " — {reading}; ")?,
            (None, None) => f.write_str(" — ")?,
        }
        if under.lever_only {
            f.write_str(&under.diag.lever_ending(under.recourse))
        } else {
            f.write_str(&under.diag.ending(under.recourse))
        }
    }
}

impl std::error::Error for Indeterminate {}

/// Scalars that can classify their sign against a [`Band`] — the single
/// door from numbers to decisions.
///
/// Deliberately a **separate trait** from [`Real`](crate::real::Real) (a supertrait, not an
/// extra bound at use sites): evaluation code that merely computes stays
/// generic over `Real` alone and *cannot* branch on values; only code
/// that genuinely decides — predicate definitions, classification steps —
/// takes `T: Decide`. The split keeps the no-comparison discipline
/// structural (see the evaluation-code discipline in [`crate::real`]) and
/// makes decision points findable: every topology-determining branch is a
/// `sign_within` call site.
///
/// Implemented for `f64` here; the interval instantiation lands in M0
/// PR 4 (enclosure-based classification, indeterminate when the enclosure
/// straddles a boundary), and dual numbers in M0 PR 5 classify their
/// value part only — a derivative never influences a branch.
///
/// [`SpanLocate`] (M5 PR 3) is a supertrait (which brings
/// [`Real`](crate::real::Real) with
/// it): every decision-capable scalar has an authoritative
/// value/enclosure channel, and knot-span selection reads exactly that —
/// so `T: Decide` code (the topology layer's bound) can evaluate NURBS
/// carriers without naming the sealed span seam. Purely additive:
/// `SpanLocate` grants structure *selection* (span indices), never value
/// comparison or bound extraction.
pub trait Decide: SpanLocate {
    /// Classifies this value's sign against a [`Band`], per the boundary
    /// semantics in the [module docs](self); against a claim's one-sided
    /// reading of a band, which only this crate can build, as
    /// [`Against`] says. Every outcome carries the
    /// reporting margin the classifier saw ([`SettledSign::margin`],
    /// [`OpenSign::margin`]), minted here and nowhere else.
    ///
    /// # Errors
    ///
    /// [`OpenSign`] when the sign cannot be certified: the margin
    /// lies strictly inside the ambiguity band, or is invalid (NaN /
    /// empty enclosure). The error carries the margin diagnostic and the
    /// band, and names no decision: the funnel's doors
    /// ([`crate::k_stats`]) make the [`Indeterminate`] that does.
    fn sign_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign>;

    /// **The sign of a value that is a bound over a stretch**
    /// ([`HullBound`]), on its cheap readings alone: its number, and at
    /// [`crate::Sym`] over a box the first-order enclosure of its
    /// expression. What neither settles is undecided, where
    /// [`Decide::sign_within`] goes on to the identity test and the normal
    /// form's enclosure; a definite sign is the same at both.
    ///
    /// The two differ at [`crate::Sym`] alone. A hull's expression runs
    /// over every coefficient of a form and over the norms it is divided
    /// by, so its normal form is the dearest thing to ask of it, and says
    /// no more than that each coefficient is zero. So the identity test is
    /// not asked of a bound. A caller whose form may vanish identically
    /// asks it of the form ([`Decide::free_identity`]), where this leaves
    /// the bound undecided.
    ///
    /// A `Zero` read here is marked as asked for no proof, which a
    /// refusal of it tells where its enclosure holds 0, and no debug build
    /// checks a proof of it against its enclosure, there being none.
    ///
    /// # Errors
    ///
    /// [`Decide::sign_within`]'s.
    fn hull_bound_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        // The trait's own default: a scalar with no expression has one read.
        self.sign_within(against)
    }

    /// **The sign of a value whose zero is taken as its number reads it**
    /// ([`ZeroAsRead`]): [`Decide::sign_within`]'s in everything else, with no
    /// identity test asked of a zero that the number reads over the whole box.
    /// The two differ at [`crate::Sym`] alone, and in the cost and the
    /// `proven` mark of that zero alone.
    ///
    /// # Errors
    ///
    /// [`Decide::sign_within`]'s.
    fn zero_as_read_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        // The trait's own default: a scalar with no expression has one read.
        self.sign_within(against)
    }

    /// **This value, a length, as the reach it states over the box**
    /// ([`Reach::of`](crate::solved::Reach::of)): its upper end, and no
    /// number where it does not certify or is no length. A bound read for
    /// a margin's term, which no caller gets the number of.
    ///
    /// Every scalar states its own, so there is no default to fall into:
    /// an end read off the wrong channel would bound nothing.
    fn reach_over(self) -> crate::solved::Reach;

    /// **A quantity between two `f64` bounds that they leave undecided**, as
    /// this scalar tells and records it: no margin of it is classified.
    fn undecided_between((lo, hi): (f64, f64), against: Against) -> OpenSign {
        OpenSign::over_ends(MarginDiag::enclosure(lo, hi), against, Self::WITNESS)
    }

    /// **The certified enclosure this value would be classified on**,
    /// for the shape report's use only ([`crate::sym::report`]'s
    /// `DecisionShape::enclosure`). `None` at every scalar that has no
    /// enclosure, which is the default and the only implementation
    /// outside [`crate::Interval`].
    ///
    /// It exists because "what bounds this document" is not answerable
    /// from predicate NAMES: several predicates can be over the band at
    /// once, and which one a drive reports is evaluation order. Reading
    /// the SET with its enclosures is what makes the bound a
    /// measurement (M10-9's fix pass; adopted from a review probe).
    ///
    /// It is an instrument, not a decision channel: nothing in the
    /// funnel may branch on it, and it is read at the report's call
    /// sites only. The read itself is two `f64` copies at `Interval`,
    /// so it is not guarded — a guard would cost what it saves.
    fn enclosure_probe(self) -> Option<(f64, f64)> {
        None
    }

    /// **A carrier limb's identity door** (ERROR-DESIGN E12 at C2's
    /// limb 2 and C7's touch): this margin, carrying as its symbolic
    /// identity the residual `identity` builds from a FREE parameter.
    ///
    /// `identity` is handed a minting function: given the value at
    /// which a carrier is read, it returns that value as the identity's
    /// free variable. The identity is the residual of the carrier's own
    /// description against its surfaces, written in that variable: zero
    /// as a form only where the carrier lies on them at every one of its
    /// parameters, for every member of the box. Its zero form must imply
    /// that the margin's real is zero at every member: limb 2's margin
    /// (a bound on the carrier's distance from one surface), the
    /// touch's (the pair's signed separation along the carrier) and the
    /// contact's (a bound on the dihedral's sine along it) are.
    /// The converse need not hold; where it does not, the number decides.
    ///
    /// At every scalar but [`crate::Sym`] this is `self`, and
    /// `identity` is never called: the margin is its numeric channel.
    /// At `Sym` the value channel is `self`'s, unchanged, and the node
    /// is the identity's, so the ordinary decision
    /// ([`Decide::sign_within`]) reads the numeric channel first and
    /// asks the identity's normal form only where that channel does not
    /// decide. **Past its number, a zero the identity test proves is the
    /// one answer**: the number bounds the margin's real and the node is
    /// another real, so no enclosure of the node is met with the number,
    /// which could leave 0 alone where neither is 0. That holds of the
    /// margin as this returns it; a value computed from it is read by its
    /// number alone, as the node's zero is no zero of it.
    ///
    /// The identity is a claim about the margin, so it is minted only
    /// where both are formed: through [`Margin::between_with_identity`], by
    /// limb 2 and the touch (`geom_brep::edge_nurbs`), and by a contact's
    /// bound (`geom_brep::contact`), the files
    /// `scripts/gates/free-identity-allowlist.sh` admits.
    fn free_identity<F>(self, identity: F) -> Self
    where
        F: FnOnce(&dyn Fn(Self) -> Self) -> Self,
    {
        let _ = identity;
        self
    }

    /// **This value as a number a form states that was chosen on
    /// `zero`** (`[coincidence.structural]`): the same number, and at a
    /// deferring session's [`crate::Sym`] marked with that Zero
    /// ([`crate::sym::resting`]), which every value computed from it
    /// inherits, so a reader of a proof over it finds the Zero the form
    /// holds on whether or not the proof's margin still shows it.
    ///
    /// A construction that takes a closed form where a margin read Zero
    /// marks the numbers that are the form's only while the margin is
    /// zero ([`crate::scalar_map::resting_on`] marks a record's). It does
    /// not mark a Zero it hands on as a coincidence the lint reads
    /// (`topo::Coincidence`), whose own finding speaks for it.
    ///
    /// At every scalar but [`crate::Sym`] this is `self`.
    #[must_use]
    fn resting_on(self, zero: MarginDiag) -> Self {
        let _ = zero;
        self
    }

    /// **This value as a number that a form states only while `gap` stays
    /// zero, its slope unknown where `gap` leaves zero**: a dual's
    /// derivative in each slot along which `gap`'s own is not exactly zero
    /// ([`crate::scalar_map::slope_resting_on`] takes a record's).
    ///
    /// [`Decide::resting_on`] says to a proof what the form rests on, and
    /// this says it to a derivative. Along a parameter that moves `gap` the
    /// model leaves the form at once, so the form's numbers have no slope
    /// of the model's there, and one computed through the form would be
    /// wrong with nothing to say so. Along every other parameter the form
    /// holds and its slope is right. So a slope that rests on an unknown
    /// one is unknown (DESIGN `[scalars]`), and the derivative loses its
    /// uses while nothing refuses (ERROR-DESIGN E9): the value, and so every
    /// verdict, keeps its bits.
    ///
    /// `gap` is the signed difference that the form is chosen on, not a
    /// magnitude or a greatest, whose slope at the tie is a convention's.
    /// Marking a number with [`Decide::resting_on`] does not call this: a
    /// construction that marks a Zero says nothing of its slopes until it
    /// hands its gap here.
    ///
    /// At every scalar with no derivative this is `self`, and at
    /// [`crate::Sym`], whose number is its node evaluated and which no
    /// evaluation runs over a dual.
    #[must_use]
    fn slope_resting_on(self, gap: Self) -> Self {
        let _ = gap;
        self
    }
}

/// `f64` classification: |m| ≤ `zero` ⇒ `Zero`; |m| ≥ `escalate` ⇒ the
/// sign of m; strictly between ⇒ [`OpenSign`]; NaN ⇒
/// [`OpenSign`] with an invalid [`MarginDiag`]. A reading that asks
/// for no sign ([`Against`]) answers `Zero` in between where that answers
/// it. Every outcome
/// reports the margin as submitted ([`MarginDiag::value`]).
///
/// Deterministic per D9: built from IEEE comparisons and `abs` (exact,
/// bit-identical on every conforming platform). Raw comparison is
/// allowed *inside* scalar implementations — it is generic evaluation
/// code that must not branch on values (Q1); this impl is precisely the
/// place where comparisons are turned into certified decisions.
impl Decide for f64 {
    /// The number itself, which is every member there is.
    fn reach_over(self) -> crate::solved::Reach {
        crate::solved::Reach::metres(self)
    }

    fn sign_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        let against = against.into();
        let band = against.band;
        if self.is_nan() {
            return Err(OpenSign {
                margin: MarginDiag::INVALID,
                band,
                terminal_sliver: false,
            });
        }
        let margin = MarginDiag::value(self);
        let magnitude = self.abs();
        let sign = if magnitude <= band.zero {
            // Includes both signed zeros (|±0.0| = +0.0 ≤ zero).
            Sign::Zero
        } else if magnitude >= band.escalate {
            // Includes ±∞: an infinite margin is maximally definite.
            // `self` is non-NaN with |self| ≥ escalate > 0 here, so it is
            // strictly one-signed.
            if self > 0.0 {
                Sign::Positive
            } else {
                Sign::Negative
            }
        } else if against.answered_over(self, self) {
            Sign::Zero
        } else {
            // A point margin says nothing about a box.
            return Err(OpenSign {
                margin,
                band,
                terminal_sliver: false,
            });
        };
        Ok(SettledSign { sign, margin })
    }
}

#[cfg(test)]
mod allowance_rows;

#[cfg(test)]
mod held_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::Readable;
    use crate::interval::certification::Certification;
    use crate::tolerance::{EPS_MIN, Tol};
    use proptest::prelude::*;

    crate::decisions! {
        /// What this file's rows decide.
        enum PredicateAsked {
            SideOfPlane,
            Transversality,
        }
    }

    /// The band door at each scalar: the width at `f64`, its point at an
    /// interval, one literal at `Sym` and no tangent at a dual; and a
    /// combination has the bits the `f64` expression has.
    #[test]
    fn a_band_width_is_a_point_a_literal_and_no_tangent() {
        use crate::{Dual64, Interval, Real, Sym, lit};
        let band = Band::linear(Tol::witness()).unwrap();
        let pad = band.escalate_width() + band.zero_width().times(lit!(2.0));
        let want = band.escalate() + 2.0 * band.zero();
        assert_eq!(pad.get().to_bits(), want.to_bits());
        assert_eq!(pad.at::<f64>().to_bits(), want.to_bits());
        let room = band.escalate_width() - band.zero_width();
        assert_eq!(
            room.get().to_bits(),
            (band.escalate() - band.zero()).to_bits()
        );
        assert_eq!(
            BandWidth::of_eps(Tol::witness()).get(),
            Tol::witness().eps()
        );
        let i = pad.at::<Interval>();
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(i),
                crate::test_support::RawEnds::hi(i)
            ),
            (want, want)
        );
        let d = pad.at::<Dual64>();
        assert_eq!((d.value, d.deriv), (want, 0.0));
        let s = pad.at::<Sym<f64>>();
        assert_eq!(s.node(), <Sym<f64> as Real>::from_f64(want).node());
        assert_ne!(s.node(), <Sym<f64> as Real>::from_computed(want).node());
    }

    /// **The larger of two misses reads the larger quantity**: each end
    /// the larger of the two readings' ends at that end, so `[2, 10]` and
    /// `[5, 6]` read `[5, 10]` — wholly past `4`, as the `[5, 6]` miss is,
    /// where the farther-reaching `[2, 10]` alone reads only partly past
    /// it. Two equal ends read a value; a poisoned reading poisons it.
    #[test]
    fn the_larger_of_two_misses_reads_the_larger_quantity() {
        let (a, b) = (
            MarginDiag::enclosure(2.0, 10.0),
            MarginDiag::enclosure(5.0, 6.0),
        );
        for (x, y) in [(a, b), (b, a)] {
            let larger = x.larger(y);
            assert_eq!(larger.magnitudes(), Some((5.0, 10.0)), "{larger:?}");
            assert!(larger.within(4.0).is_none(), "wholly past 4: {larger:?}");
        }
        assert_eq!(
            a.within(4.0),
            Some(Within::Partly),
            "the wide miss alone reads partly"
        );
        let v = MarginDiag::value(3.0).larger(MarginDiag::value(1.0));
        assert_eq!(v.magnitudes(), Some((3.0, 3.0)));
        assert_eq!(v.kind(), MarginKind::Value, "{v:?}");
        assert!(MarginDiag::INVALID.larger(a).is_invalid());
    }

    /// **A signed reading told as a distance** ([`MarginDiag::distance`]):
    /// the same on either side of zero, down to zero where it reaches it,
    /// and poison where it is.
    #[test]
    fn a_signed_reading_is_told_as_a_distance() {
        let of = |lo, hi| MarginDiag::enclosure(lo, hi).distance();
        assert_eq!(of(2.0, 3.0), MarginDiag::enclosure(2.0, 3.0));
        assert_eq!(of(-3.0, -2.0), MarginDiag::enclosure(2.0, 3.0));
        assert_eq!(of(-3.0, 2.0), MarginDiag::enclosure(0.0, 3.0));
        assert_eq!(of(-2.0, 3.0), MarginDiag::enclosure(0.0, 3.0));
        assert_eq!(MarginDiag::value(-3.0).distance(), MarginDiag::value(3.0));
        assert!(MarginDiag::INVALID.distance().is_invalid());
    }

    /// **The session box's arm is the box's extent, and levers as one.**
    /// A sine of 1e-12 levered at it reads the displacement at the box's
    /// edge, `1e-12 · SESSION_BOX_EXTENT`; a box shrunk or the arm read
    /// as anything else reds the row.
    #[test]
    fn the_session_box_lever_is_the_boxs_extent() {
        let arm = Lever::<f64>::session_box();
        assert_eq!(
            arm.length().to_bits(),
            crate::tolerance::SESSION_BOX_EXTENT.to_bits(),
            "the arm"
        );
        assert_eq!(
            Margin::levered(1e-12, arm).value().to_bits(),
            (1e-12 * crate::tolerance::SESSION_BOX_EXTENT).to_bits(),
            "the levered sine"
        );
    }

    // Global-state discipline (see `crate::tolerance`'s test module):
    // bands here are built with explicit thresholds via `Band::new` or
    // the pure `Band::from_thresholds`, never via `Band::linear` /
    // `Band::angular_at`, which derive ε from the global `Tolerance`
    // and would race the lib test binary's single designated
    // global-touching test. The one exception is the `linear_at`
    // agreement row, which READS the witness (`Tol::witness().k()`) and
    // never commits a value: every run reaches the same committed
    // tolerance, so there is nothing to race. Anything that needs a
    // PARTICULAR tolerance — both arms of the constructors' `# Errors`
    // included — lives in `tests/band_tolerance.rs`, which re-execs a
    // child process per row.
    //
    // The spec-pinning test here is `f64_boundary_table`: it nails every
    // closure choice at the exact thresholds. The proptests below are
    // property checks over continuous generators, which (almost surely)
    // never land a margin on an exact boundary — so they corroborate the
    // structure but do not, and cannot, pin the boundary semantics.

    /// **A refusal's offered band is the band at the tolerance its
    /// sentence spells**, at the refused band's own K: the told offer,
    /// not the raw `|m|/K`; off an enclosure, the end nearer zero; and
    /// none where the refusal offers none. The refused margin decides
    /// in it, at both lanes.
    #[test]
    fn the_offered_band_stands_at_the_spelled_offer_with_the_refused_bands_k() {
        let band = Band::new(1e-9, 7e-9).unwrap();
        let k = band.k();
        let refused = |margin: MarginDiag| Indeterminate {
            margin,
            terminal_sliver: false,
            band,
            predicate: crate::test_support::StandIn::Reading.erased(),
        };
        let m = 3.456_789_012_345e-9;
        let offered = refused(MarginDiag::value(m)).offered_band().unwrap();
        let spelled = band.offer_deciding(m).unwrap();
        assert_eq!(offered.zero(), spelled, "the told offer");
        assert!(
            spelled < band.tolerance_deciding(m),
            "the fixture's offer is told below the raw one: {spelled:e}"
        );
        assert_eq!(offered.escalate(), k * spelled, "the refused band's K");
        assert!(
            refused(MarginDiag::value(m))
                .ending("L")
                .contains(&format!("{spelled:e} m")),
            "the sentence spells the band's zero: {}",
            refused(MarginDiag::value(m)).ending("L")
        );
        assert_eq!(m.sign_within(offered).map(|d| d.sign), Ok(Sign::Positive));
        let (lo, hi) = (2.345_678_901_2e-9, 6.5e-9);
        let boxed = refused(MarginDiag::enclosure(lo, hi))
            .offered_band()
            .unwrap();
        assert_eq!(
            boxed.zero(),
            band.offer_deciding(lo).unwrap(),
            "the end nearer zero"
        );
        assert_eq!(
            crate::Interval::from_bounds(lo, hi)
                .sign_within(boxed)
                .map(|d| d.sign),
            Ok(Sign::Positive)
        );
        for none in [
            MarginDiag::value(0.0),
            MarginDiag::value(f64::NAN),
            MarginDiag::enclosure(-2e-9, 3e-9),
            MarginDiag::value(0.5 * EPS_MIN),
        ] {
            assert_eq!(refused(none).offered_band(), None, "{none}");
        }
    }

    /// **The band one K-step finer is `(ε/K, ε)`**, its escalation the
    /// coarser band's zero to the bit, and a band whose `ε/K` underflows
    /// gets the least band.
    #[test]
    fn a_step_finer_ends_at_the_bands_own_zero() {
        let band = Band::new(1e-9, 7e-9).unwrap();
        let finer = band.a_step_finer();
        assert_eq!(finer.zero(), 1e-9 / (7e-9 / 1e-9));
        assert_eq!(finer.escalate(), 1e-9);
        // `ε/K` underflows to zero: the least band, in which only a zero
        // to the last subnormal reads Zero.
        let wide = Band::new(1e-300, 1e300).unwrap();
        for underflowing in [Band::least(), wide] {
            assert_eq!(
                underflowing.a_step_finer(),
                Band::least(),
                "{underflowing:?}"
            );
        }
        assert_eq!(
            f64::from_bits(1).sign_within(Band::least()).map(|d| d.sign),
            Ok(Sign::Zero)
        );
        assert!(
            f64::from_bits(2)
                .sign_within(Band::least())
                .is_ok_and(|d| d.sign == Sign::Positive)
        );
    }

    /// The fixed band used by the boundary table: exactly the default
    /// tolerance's linear band, but constructed purely.
    fn band_1e9() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// **The text places a reading where the classifier does.**
    /// `placement` restates the classifier's thresholds for the error
    /// text, so it is pinned against the classifier itself — `f64`'s and
    /// `Interval`'s `sign_within` — at every edge of the band and one
    /// ulp either side of it, both signs.
    #[test]
    fn placement_agrees_with_the_classifier_at_every_edge() {
        let band = band_1e9();
        let (z, e) = (band.zero(), band.escalate());
        let place = |r: Result<SettledSign, OpenSign>| match r {
            Ok(SettledSign {
                sign: Sign::Zero, ..
            }) => Placement::ZeroBand,
            Ok(_) => Placement::Past,
            Err(d) if d.margin.is_invalid() => Placement::Invalid,
            Err(_) => Placement::Undecided,
        };
        let mut points = vec![0.0, -0.0];
        for edge in [z, e] {
            for m in [edge.next_down(), edge, edge.next_up()] {
                points.extend([m, -m]);
            }
        }
        for &m in &points {
            assert_eq!(
                MarginDiag::value(m).placement(band),
                place(m.sign_within(band)),
                "point {m:e}"
            );
        }
        for &lo in &points {
            for &hi in &points {
                if lo > hi {
                    continue;
                }
                let iv = crate::Interval::from_bounds(lo, hi);
                assert_eq!(
                    MarginDiag::enclosure(lo, hi).placement(band),
                    place(iv.sign_within(band)),
                    "enclosure [{lo:e}, {hi:e}]"
                );
            }
        }
    }

    /// **Every outcome carries the margin it was classified on**: a
    /// definite `f64` verdict reports the margin as submitted, an
    /// interval one its enclosure, and the in-band and poisoned outcomes
    /// keep theirs.
    #[test]
    fn every_outcome_reports_its_margin() {
        let band = band_1e9();
        for m in [0.0, -0.0, 5e-10, -1e-9, 1e-8, -1.0] {
            let got = m.sign_within(band).unwrap();
            assert_eq!(got.margin, MarginDiag::value(m), "f64 {m:e}");
            let got = crate::Interval::point(m).sign_within(band).unwrap();
            assert_eq!(got.margin, MarginDiag::enclosure(m, m), "Interval {m:e}");
        }
        assert_eq!(
            5e-9.sign_within(band).unwrap_err().margin,
            MarginDiag::value(5e-9)
        );
        assert!(f64::NAN.sign_within(band).unwrap_err().margin.is_invalid());
    }

    /// Which margins a smaller tolerance decides passing, per pass set:
    /// a one-sided set tightens the margins on its side only, the
    /// two-sided set any nonzero one, and none tightens zero.
    #[test]
    fn each_pass_set_tightens_the_margins_it_accepts() {
        use SizedPass::{AnySign, Negative, NonNegative, NonZero, Positive, Zero};
        let rows = [
            (Zero, 5e-9, false),
            (Zero, -5e-9, false),
            (Zero, 0.0, false),
            (AnySign, 5e-9, true),
            (AnySign, -5e-9, true),
            (AnySign, 0.0, false),
            (Positive, 5e-9, true),
            (Positive, -5e-9, false),
            (NonNegative, 5e-9, true),
            (NonNegative, -5e-9, false),
            (NonZero, 5e-9, true),
            (NonZero, -5e-9, true),
            (Negative, -5e-9, true),
            (Negative, 5e-9, false),
            (Positive, 0.0, false),
            (NonNegative, -0.0, false),
            (NonZero, 0.0, false),
            (NonZero, -0.0, false),
            (Negative, -0.0, false),
        ];
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (pass, v, want) in rows {
            assert_eq!(
                matches!(MarginDiag::value(v).shows(band, pass), Shows::Offer(_)),
                want,
                "{pass:?} at {v:e}"
            );
        }
        assert!(
            !Positive.passes_zero()
                && !NonZero.passes_zero()
                && !Negative.passes_zero()
                && NonNegative.passes_zero()
                && AnySign.passes_zero()
                && Zero.passes_zero()
        );
    }

    /// **What a reading shows a sized decision**, over every class:
    /// an enclosure is offered its nearer end's `|m|/K` only with both
    /// ends on one accepted side, and one reaching a refused side too is
    /// unresolved; a reading with no point on an accepted side, an exact
    /// zero and a proved zero show no size; a size on an accepted side
    /// that only a tolerance at or below ε_min decides is the floor's;
    /// past the band, a reading wholly on a refused side is refused, and
    /// one on a passing side, and poison, are their own. Red if any row
    /// moves class.
    #[test]
    fn each_reading_shows_one_class() {
        use SizedPass::{AnySign, Negative, NonNegative, NonZero, Positive, Zero};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let v = MarginDiag::value;
        let e = MarginDiag::enclosure;
        let rows = [
            (Zero, v(5e-9), Shows::NoSize),
            (Zero, e(-2e-9, 3e-9), Shows::Unresolved),
            (Zero, v(5e-8), Shows::Refused),
            (
                NonZero,
                e(2e-9, 5e-9),
                Shows::Offer(Told::at_most(&2e-10, Dimension::Length).of_the_tolerance()),
            ),
            (
                NonZero,
                e(-5e-9, -2e-9),
                Shows::Offer(Told::at_most(&2e-10, Dimension::Length).of_the_tolerance()),
            ),
            (NonZero, e(-2e-9, 3e-9), Shows::Unresolved),
            (NonZero, e(0.0, 3e-9), Shows::Unresolved),
            (NonZero, e(0.0, 0.0), Shows::NoSize),
            (NonZero, v(-0.0), Shows::NoSize),
            (
                Positive,
                e(2e-9, 5e-9),
                Shows::Offer(Told::at_most(&2e-10, Dimension::Length).of_the_tolerance()),
            ),
            (Positive, e(-5e-9, -2e-9), Shows::NoSize),
            (Positive, e(-2e-9, 3e-9), Shows::Unresolved),
            (Positive, e(-1.5e-12, 6e-12), Shows::Unresolved),
            (Positive, e(-5e-10, 0.0), Shows::NoSize),
            (Positive, v(0.0), Shows::NoSize),
            (Positive, v(-5e-10), Shows::NoSize),
            (
                Positive,
                v(5e-10),
                Shows::Offer(Told::at_most(&5e-11, Dimension::Length).of_the_tolerance()),
            ),
            (Positive, v(1.5e-12), Shows::Floor),
            (Positive, e(1.5e-12, 3e-12), Shows::Floor),
            (Positive, v(5e-8), Shows::Past),
            (Positive, v(-5e-8), Shows::Refused),
            (Positive, e(-5e-8, -2e-8), Shows::Refused),
            (NonNegative, e(-5e-8, -2e-8), Shows::Refused),
            (Negative, v(5e-8), Shows::Refused),
            (Negative, v(-5e-8), Shows::Past),
            (NonZero, v(-5e-8), Shows::Past),
            (Positive, v(5e-10).as_proven(), Shows::NoSize),
            (NonNegative, v(-5e-10), Shows::NoSize),
            (
                Negative,
                e(-5e-9, -2e-9),
                Shows::Offer(Told::at_most(&2e-10, Dimension::Length).of_the_tolerance()),
            ),
            (Negative, e(2e-9, 5e-9), Shows::NoSize),
            (Negative, e(-2e-9, 0.0), Shows::Unresolved),
            (AnySign, v(-1.5e-12), Shows::Floor),
            (AnySign, MarginDiag::INVALID, Shows::Unreadable),
            // A set that passes zero reads zero as passing, as `admits`
            // does, so a reading at or across zero shows some size; its
            // sign is still unresolved, and no floor speaks for it.
            (NonNegative, e(-2e-9, 0.0), Shows::Unresolved),
            (NonNegative, e(0.0, 3e-9), Shows::Unresolved),
            (NonNegative, v(0.0), Shows::Unresolved),
            (AnySign, e(-2e-9, 3e-9), Shows::Unresolved),
            (AnySign, e(-1.5e-12, 3e-12), Shows::Unresolved),
            (AnySign, v(-0.0), Shows::Unresolved),
        ];
        for (pass, margin, want) in rows {
            // An offer is pinned by what the person reads.
            match (margin.shows(band, pass), want) {
                (Shows::Offer(got), Shows::Offer(want)) => assert_eq!(
                    crate::Tell::told_in(&got, quantity::Notation::CANONICAL).to_string(),
                    crate::Tell::told_in(&want, quantity::Notation::CANONICAL).to_string(),
                    "{pass:?} over {margin:e}"
                ),
                (got, want) => assert_eq!(got, want, "{pass:?} over {margin:e}"),
            }
        }
    }

    /// **A sign-certain refusal ends as its in-band sibling does** (D4 ¶1
    /// (iv)): a reading past the band wholly on a side the decision
    /// refuses, an in-band one there, and a refusal that keeps no reading
    /// ([`SizedWords::sign_certain_recourse`]) end alike, in the lever
    /// and the decision's note. Red if past the band ends otherwise.
    #[test]
    fn a_sign_certain_refusal_ends_as_its_in_band_sibling() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let words = SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size: Some("N"),
            unreadable: "U",
            refused: RefusedReading::AsShown,
        };
        let want = "Recourse: L; N";
        assert_eq!(words.sign_certain_recourse(), want, "no reading kept");
        for margin in [
            MarginDiag::value(-5e-10),
            MarginDiag::value(-5e-8),
            MarginDiag::value(-1.0),
            MarginDiag::enclosure(-5e-8, -2e-8),
        ] {
            assert_eq!(margin.sized_recourse(band, words), want, "{margin:e}");
        }
    }

    /// **Only a reading that shows no size reads [`SizedWords::refused`]**:
    /// over a reading of every class, each choice other than
    /// [`RefusedReading::AsShown`] changes the ending of
    /// [`Shows::NoSize`] and [`Shows::Refused`] alone, to its own
    /// ending, and of the sign-certain arm that is the refused class;
    /// every other class ends as it does without it. Red if another
    /// class reads the choice, or a no-size one ignores it.
    #[test]
    fn only_a_reading_with_no_size_reads_what_the_caller_knows_of_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let words = |refused| SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size: Some("N"),
            unreadable: "U",
            refused,
        };
        let plain = words(RefusedReading::AsShown);
        let margins = [
            MarginDiag::value(5e-9),
            MarginDiag::value(-5e-10),
            MarginDiag::value(1.5e-12),
            MarginDiag::enclosure(-1.5e-12, 6e-12),
            MarginDiag::value(1.0),
            MarginDiag::value(-1.0),
            MarginDiag::enclosure(-5e-8, -2e-8),
            MarginDiag::INVALID,
        ];
        let mut seen = Vec::new();
        for (culprit, ending) in [
            (StoredCulprit::KernelOrFile, KERNEL_OR_FILE_DEFECT_ENDING),
            (StoredCulprit::File, DAMAGED_FILE_ENDING),
        ] {
            let refused = RefusedReading::Defect(culprit);
            for margin in margins {
                let shows = margin.shows(band, SizedPass::Positive);
                seen.push(std::mem::discriminant(&shows));
                let want = match shows {
                    Shows::NoSize | Shows::Refused => ending.to_owned(),
                    _ => margin.sized_recourse(band, plain),
                };
                assert_eq!(
                    margin.sized_recourse(band, words(refused)),
                    want,
                    "{refused:?}: {shows:?} over {margin:e}"
                );
            }
            assert_eq!(words(refused).sign_certain_recourse(), ending);
        }
        for class in [
            Shows::Offer(Told::at_most(&0.0, Dimension::Length).of_the_tolerance()),
            Shows::NoSize,
            Shows::Floor,
            Shows::Unresolved,
            Shows::Past,
            Shows::Refused,
            Shows::Unreadable,
        ] {
            assert!(
                seen.contains(&std::mem::discriminant(&class)),
                "no row of class {class:?}"
            );
        }
        assert_eq!(plain.sign_certain_recourse(), "Recourse: L; N");
    }

    /// **Within ε_in the import door ignores what the caller knows of a
    /// refused reading** ([`MarginDiag::sized_recourse_in_file`]): a
    /// reading whose every point lies within the file's coincidence
    /// distance ends in the door's sentence and the lever, under every
    /// [`RefusedReading`], with no note and no defect ending, whether it
    /// is refused past the band, in band showing no size, or past the
    /// band on the passing side; past ε_in the refused reading reads the
    /// choice as [`MarginDiag::sized_recourse`] does. Red if the door's
    /// within-ε_in arm reads the choice.
    #[test]
    fn within_eps_in_the_door_ignores_what_the_caller_knows_of_a_refused_reading() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let file = FileCoincidence::new(1e-6);
        let words = |refused| SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size: Some("N"),
            unreadable: "U",
            refused,
        };
        let within = "This length is within the file's declared coincidence distance ε_in = \
                      1e-6 m, so the file cannot tell it from zero. Recourse: L";
        for refused in [
            RefusedReading::AsShown,
            RefusedReading::Defect(StoredCulprit::KernelOrFile),
            RefusedReading::Defect(StoredCulprit::File),
        ] {
            for margin in [
                MarginDiag::value(-5e-8),
                MarginDiag::enclosure(-5e-8, -2e-8),
                MarginDiag::value(-5e-10),
                MarginDiag::value(5e-8),
            ] {
                assert_eq!(
                    margin.sized_recourse_in_file(band, words(refused), file),
                    within,
                    "{refused:?} over {margin:e}"
                );
            }
        }
        let past = MarginDiag::value(-1e-3);
        assert_eq!(
            past.sized_recourse_in_file(band, words(RefusedReading::AsShown), file),
            "Recourse: L; N"
        );
        assert_eq!(
            past.sized_recourse_in_file(
                band,
                words(RefusedReading::Defect(StoredCulprit::File)),
                file
            ),
            DAMAGED_FILE_ENDING
        );
    }

    /// The sentence the reporting margin gives a sized decision: the
    /// valued offer where a smaller tolerance decides the margin passing
    /// and the door may name one, else the lever with the caller's note,
    /// or, on a poisoned margin, with the door's unreadable-margin note in
    /// its place.
    #[test]
    fn a_sized_recourse_quotes_the_value_or_names_the_lever() {
        let band = band_1e9();
        let words = |no_size| SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size,
            unreadable: "u",
            refused: RefusedReading::AsShown,
        };
        let offer = "Recourse: L, or, if this length is intended, tighten the tolerance below \
                     5e-11 m";
        let rows = [
            (MarginDiag::value(5e-10), words(None), offer.to_owned()),
            (
                MarginDiag::enclosure(5e-10, 8e-10),
                words(None),
                offer.to_owned(),
            ),
            (
                MarginDiag::value(0.0),
                words(Some("n")),
                "Recourse: L; n".to_owned(),
            ),
            (
                MarginDiag::value(-5e-10),
                words(None),
                "Recourse: L".to_owned(),
            ),
            (
                MarginDiag::value(5e-8),
                words(None),
                "Recourse: L".to_owned(),
            ),
            (
                MarginDiag::enclosure(2e-8, 5e-8),
                words(None),
                "Recourse: L".to_owned(),
            ),
            (
                MarginDiag::enclosure(-2e-10, 3e-10),
                words(Some("n")),
                "Recourse: L".to_owned(),
            ),
            (
                MarginDiag::enclosure(-5e-10, -2e-10),
                words(Some("n")),
                "Recourse: L; n".to_owned(),
            ),
            (
                MarginDiag::value(1.5e-12),
                words(Some("n")),
                format!("Recourse: L; {}", floor_note("length")),
            ),
            (
                MarginDiag::INVALID,
                words(Some("n")),
                "Recourse: L; u".to_owned(),
            ),
        ];
        for (margin, words, want) in rows {
            assert_eq!(margin.sized_recourse(band, words), want, "{margin}");
        }
    }

    /// **No offer quotes a tolerance at or below ε_min** (D4 ¶4): a
    /// positive margin whose `|m|/K` is no larger than [`EPS_MIN`](crate::tolerance::EPS_MIN) ends
    /// in the lever and the floor's sentence, never the decision's
    /// no-size note — at rest, as an enclosure and in a gate's
    /// escalation, whose whole sentence is pinned so the fact is said
    /// once — and after the door's sentence at the import door; one whose
    /// `|m|/K` lies just above it is offered. Red if the floor moves, an
    /// offer below it is quoted, a sub-floor size is told it has none, or
    /// the escalation says the floor twice.
    #[test]
    fn no_offer_quotes_a_tolerance_at_or_below_the_floor() {
        let words = SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size: Some("n"),
            unreadable: "u",
            refused: RefusedReading::AsShown,
        };
        // The largest margin whose deciding tolerance in `band` is
        // exactly ε_min, found by ulp search.
        let exact_floor = |band: Band| {
            let mut m = EPS_MIN * band.k();
            while band.tolerance_deciding(m) < EPS_MIN {
                m = m.next_up();
            }
            while band.tolerance_deciding(m) > EPS_MIN {
                m = m.next_down();
            }
            assert_eq!(band.tolerance_deciding(m), EPS_MIN, "{m:e}");
            m
        };
        let band = band_1e9();
        let k = band.k();
        let at_floor = exact_floor(band);
        assert_eq!(
            band.offer_deciding(at_floor),
            None,
            "the exact floor is withheld"
        );
        assert_eq!(
            band.offer_deciding(at_floor.next_up()),
            Some(band.tolerance_deciding(at_floor.next_up())),
            "one ulp above it is offered"
        );
        let above = at_floor.next_up();
        let file = FileCoincidence::new(1e-8);
        let head = "This length is within the file's declared coincidence distance ε_in = 1e-8 m, \
                    so the file cannot tell it from zero. Recourse: L";
        for margin in [
            MarginDiag::value(2.71e-27),
            MarginDiag::value(0.5 * at_floor),
            MarginDiag::value(at_floor),
            MarginDiag::enclosure(at_floor, 2.0 * at_floor),
        ] {
            assert_eq!(
                margin.sized_recourse(band, words),
                format!("Recourse: L; {}", floor_note("length")),
                "{margin}"
            );
            assert_eq!(
                margin.sized_recourse_in_file(band, words, file),
                format!("{head}; {}", floor_note("length")),
                "{margin}: at the import door"
            );
        }
        let offered = band.tolerance_deciding(above);
        assert!(offered > EPS_MIN);
        // The offer is told below the bound and still above the floor,
        // so a tolerance a run admits lies below what the sentence says.
        let typed = band.offer_deciding(above).unwrap();
        let told = format!("{} m", Readable(typed));
        assert!(EPS_MIN < typed && typed <= offered, "{told}");
        let unfloored = Told::at_most(&offered, Dimension::Length)
            .told_in(Notation::CANONICAL)
            .to_string();
        let on_the_grid: f64 = unfloored.trim_end_matches(" m").parse().unwrap();
        assert!(
            on_the_grid <= EPS_MIN,
            "this bound's grid spelling {unfloored} clears the floor unaided"
        );
        for margin in [
            MarginDiag::value(above),
            MarginDiag::enclosure(above, 1e-10),
        ] {
            assert_eq!(
                margin.sized_recourse(band, words),
                format!(
                    "Recourse: L, or, if this length is intended, tighten the tolerance below \
                     {told}"
                ),
                "{margin}"
            );
        }
        // In band at a run near the floor, a gate's escalation offers
        // nothing below it either.
        let near = Band::new(2.0 * EPS_MIN, 2.0 * k * EPS_MIN).unwrap();
        let escalated = |m: f64| Indeterminate {
            margin: MarginDiag::value(m).rejected_by(Sign::Zero, SizedPass::Positive),
            band: near,
            predicate: crate::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        assert!(
            !escalated(3.0 * EPS_MIN).offers_tolerance(),
            "|m|/K < ε_min"
        );
        let floor = floor_note("size");
        // The whole sentence: payload, word, lever, and the floor once.
        let whole = |m: f64, band: Band| {
            format!(
                "margin {m:e} lies within the zero band (±{:e}) — a near-coincidence; \
                 Recourse: {COINCIDENCE_RECOURSE}; {floor}",
                band.zero()
            )
        };
        assert_eq!(escalated(EPS_MIN).to_string(), whole(EPS_MIN, near));
        // At the exact floor ε = ε_min itself decides the margin, and the
        // sentence stays true: no tolerance a run admits below it does, and
        // the offer, which would ask for one below it, is withheld.
        let wide = Band::new(4.0 * k * EPS_MIN, 8.0 * k * EPS_MIN).unwrap();
        let m = exact_floor(wide);
        let exact = Indeterminate {
            band: wide,
            ..escalated(m)
        };
        assert!(m <= wide.zero() && !exact.offers_tolerance(), "{m:e}");
        assert_eq!(exact.to_string(), whole(m, wide));
        assert!(
            escalated(1.5 * k * EPS_MIN).offers_tolerance(),
            "|m|/K > ε_min"
        );
    }

    /// **A reading's word is its class's, whichever route carried it**:
    /// an exact zero a gate rejected and the same zero untagged both show
    /// no size, and render the same whole sentence. Red if the word is
    /// keyed on the gate's tag rather than the class.
    #[test]
    fn a_no_size_reading_says_one_word_tagged_or_not() {
        let band = band_1e9();
        let cause = |margin| Indeterminate {
            margin,
            band,
            predicate: crate::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let zero = MarginDiag::value(0.0);
        let tagged = cause(zero.rejected_by(Sign::Zero, SizedPass::Positive)).to_string();
        assert_eq!(tagged, cause(zero).to_string(), "tagged and untagged");
        assert_eq!(
            tagged,
            format!(
                "margin 0e0 lies within the zero band (±1e-9) — a reading with no size on the side \
                 this decision accepts; Recourse: {COINCIDENCE_RECOURSE}"
            )
        );
    }

    /// **One Zero deferred twice reads alike**: each time it is another
    /// entry of the list, and a held reading is compared with one derived
    /// again by their text. What the tier said still parts one text from
    /// another. Red where the text gives the entry's number.
    #[test]
    fn a_deferred_zeros_text_names_no_entry() {
        let zero = MarginDiag::value(0.0);
        let text = |margin: MarginDiag| format!("{margin:?}");
        assert_eq!(text(zero.deferred_at(4)), text(zero.deferred_at(9)));
        let apart = [
            zero,
            zero.as_proven(),
            zero.as_unasked(),
            zero.deferred_at(4),
        ]
        .map(text);
        for (i, one) in apart.iter().enumerate() {
            assert!(!apart[..i].contains(one), "{one} is said twice");
        }
    }

    /// **A margin the symbolic tier proved zero is offered no
    /// tolerance** (D4 ¶1 (i)): a proved zero is no size the user may
    /// intend, whatever its numeric reading, so a decision passing a
    /// positive sign ends in the lever and its note at rest, in the
    /// door's sentence and the lever at the import door, and in the lever
    /// in a gate's rejection, whose word names the proof and whose payload
    /// does not call the reading unclassifiable.
    /// The same reading unproven is offered one, in band, in the zero
    /// band and as an enclosure clear of 0. A proven enclosure straddles
    /// 0 where the tier proved the margin's own expression zero (the
    /// check on a proven zero, `sym::discharge_checked`), and need not
    /// where a free identity's caller measured it.
    #[test]
    fn a_proven_zero_is_offered_no_tolerance() {
        let band = band_1e9();
        let words = SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size: Some("n"),
            unreadable: "u",
            refused: RefusedReading::AsShown,
        };
        let file = FileCoincidence::new(1e-8);
        let head = "This length is within the file's declared coincidence distance ε_in = 1e-8 m, \
                    so the file cannot tell it from zero. Recourse: L";
        let rejected = |margin: MarginDiag| Indeterminate {
            margin: margin.rejected_by(Sign::Zero, SizedPass::Positive),
            band,
            predicate: crate::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let proved =
            "a zero the symbolic tier proved, which no tolerance makes a size; Recourse: L";
        // Each row: the reading unproven, the reading the tier may stamp
        // proven beside it, the offer, and the proven rejection's
        // payload. Each reading is asked unproven and proven: the value
        // rows and the clear enclosure's own twin differ only by the
        // proof, and the straddling twin is the reading a proven zero
        // of the margin's own expression has (`sym::discharge_checked`).
        let rows = [
            (
                MarginDiag::value(5e-9),
                MarginDiag::value(5e-9),
                "5e-10",
                "margin 5e-9 lies inside the ambiguity band (1e-9, 1e-8)",
            ),
            (
                MarginDiag::value(5e-10),
                MarginDiag::value(5e-10),
                "5e-11",
                "margin 5e-10 lies within the zero band (±1e-9)",
            ),
            (
                MarginDiag::enclosure(2e-9, 5e-9),
                MarginDiag::enclosure(-2e-9, 5e-9),
                "2e-10",
                "enclosure [-2e-9, 5e-9] reaches into the ambiguity band (1e-9, 1e-8)",
            ),
            (
                MarginDiag::enclosure(2e-9, 5e-9),
                MarginDiag::enclosure(2e-9, 5e-9),
                "2e-10",
                "enclosure [2e-9, 5e-9] reaches into the ambiguity band (1e-9, 1e-8)",
            ),
        ];
        for (unproven, twin, below, payload) in rows {
            let proven = twin.as_proven();
            assert_eq!(
                unproven.sized_recourse(band, words),
                format!(
                    "Recourse: L, or, if this length is intended, tighten the tolerance below \
                     {below} m"
                ),
                "{unproven}: unproven, at rest"
            );
            assert!(
                rejected(unproven).offers_tolerance(),
                "{unproven}: unproven, a gate's rejection"
            );
            assert_eq!(
                proven.sized_recourse(band, words),
                "Recourse: L; n",
                "{twin}: proven, at rest"
            );
            assert_ne!(
                unproven.sized_recourse_in_file(band, words, file),
                head,
                "{unproven}: unproven, at the import door"
            );
            assert_eq!(
                proven.sized_recourse_in_file(band, words, file),
                head,
                "{twin}: proven, at the import door"
            );
            assert_eq!(
                rejected(proven).under("L").to_string(),
                format!("{payload} — {proved}"),
                "{twin}: proven, a gate's rejection"
            );
        }
        // Only a proof takes the subdivision lever from an enclosure a
        // gate rejected in band: under the staged-ceiling dial, an
        // unproven one keeps it, straddling zero or not.
        for unproven in [
            MarginDiag::enclosure(2e-9, 5e-9),
            MarginDiag::enclosure(-2e-9, 5e-9),
        ] {
            let ending = rejected(unproven).ending("L");
            assert!(
                ending.starts_with("Recourse: subdivide the parameter box"),
                "{unproven}: unproven, a gate's rejection: {ending}"
            );
        }
        let straddling = MarginDiag::enclosure(-2e-9, 5e-9);
        assert_eq!(
            rejected(straddling.as_proven()).ending("L"),
            "Recourse: L",
            "{straddling}: proven, a gate's rejection"
        );
        // A free identity's zero (`Decide::free_identity`) is proven over
        // the bound its caller measured, which need not hold 0: the
        // limb-2 row (`geom-brep/src/edge_nurbs.rs`'s tests) returns
        // one over [1e-12, 3e-12]. Proven, it reads as every proven zero
        // does.
        let free = MarginDiag::enclosure(1e-12, 3e-12).as_proven();
        assert_eq!(
            free.sized_recourse(band, words),
            "Recourse: L; n",
            "{free}: at rest"
        );
        assert_eq!(
            free.sized_recourse_in_file(band, words, file),
            head,
            "{free}: at the import door"
        );
        assert_eq!(
            rejected(free).under("L").to_string(),
            format!("enclosure [1e-12, 3e-12] lies within the zero band (±1e-9) — {proved}"),
            "{free}: a gate's rejection"
        );
    }

    /// **An offer is the deciding tolerance told on its working side**,
    /// against `|m|/K` at every band and size: never above it, within
    /// the four-figure grid of it, above the least ε the band's K
    /// admits, and a tolerance below it does decide the margin.
    #[test]
    fn every_offer_is_at_most_the_deciding_tolerance_and_above_the_floor() {
        let mut offers = 0;
        for (zero, k) in [(1e-9, 10.0), (1e-9, 2.0), (1e-7, 10.0), (1e-11, 100.0)] {
            let band = Band::new(zero, zero * k).unwrap();
            let k = band.k();
            let mut m = eps_min(k) * k * 0.5;
            while m < 1.0 {
                for margin in [m, -m] {
                    let exact = m / k;
                    match band.offer_deciding(margin) {
                        None => assert!(exact <= eps_min(k), "{margin:e} is withheld"),
                        Some(y) => {
                            offers += 1;
                            assert!(eps_min(k) < y && y <= exact, "{margin:e}: {y:e}");
                            assert!(
                                exact - y <= exact * 1e-3,
                                "{margin:e}: {y:e} is off the grid of {exact:e}"
                            );
                            assert!(
                                k * y.next_down() < m,
                                "{margin:e}: following {y:e} does not decide"
                            );
                        }
                    }
                }
                m *= 1.37;
            }
        }
        assert!(offers > 300, "the sweep reached {offers} offers");
    }

    /// **Each number a sized ending names is told in its role**, on
    /// fixtures no rounding leaves alone: the margin's reading as a
    /// computed length, the uncertainty to declare and the tolerance to
    /// tighten below as bounds rounded down.
    #[test]
    fn a_sized_endings_numbers_are_told_in_their_roles() {
        let band = band_1e9();
        let margin = MarginDiag::value(5.000_49e-9);
        assert_eq!(margin.readable().to_string(), "5e-9");
        assert_eq!(
            MarginDiag::value(3.725_290_298_461_914e-9)
                .readable()
                .to_string(),
            "3.725e-9"
        );
        assert_eq!(
            MarginDiag::enclosure(-2.000_04e-9, -1.000_04e-9)
                .readable_below_zero()
                .to_string(),
            "[1e-9, 2.001e-9]"
        );
        let words = SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size: Some("n"),
            unreadable: "u",
            refused: RefusedReading::AsShown,
        };
        assert_eq!(
            MarginDiag::value(5.999_95e-9).sized_recourse(band, words),
            "Recourse: L, or, if this length is intended, tighten the tolerance below \
             5.999e-10 m"
        );
        assert_eq!(
            MarginDiag::value(5.999_95e-9).sized_recourse_in_file(
                band,
                words,
                FileCoincidence::new(1.000_000_04e-8)
            ),
            "This length is within the file's declared coincidence distance ε_in = \
             1.00000004e-8 m, so the file cannot tell it from zero. Recourse: L, or, if this \
             length is intended, re-export the file with its uncertainty declared below \
             5.999e-9 m and tighten the tolerance below 5.999e-10 m"
        );
    }

    /// **No offer at the import door keeps a size the file cannot tell
    /// from zero by tightening alone** (D4 ¶1), keyed on the margin's
    /// nearer end and nothing else: past ε_in, the at-rest sentence;
    /// within it, one sentence saying the file cannot tell the size from
    /// zero, an exact zero's included, with both steps that keep it where
    /// a smaller tolerance decides it, and the lever alone where none
    /// does.
    #[test]
    fn the_import_door_withholds_the_offer_for_a_size_within_eps_in() {
        let band = band_1e9();
        let words = SizedWords {
            lever: "L",
            size: "length",
            passes: SizedPass::Positive,
            no_size: Some("n"),
            unreadable: "u",
            refused: RefusedReading::AsShown,
        };
        let at = |eps_in| FileCoincidence::new(eps_in);
        // Wholly within ε_in, the size is one the file cannot tell from
        // zero; with only its nearer end there, one it might not.
        let head = |eps_in: f64, partly: bool| {
            let (lies, tells) = if partly {
                ("may lie within", "might not tell")
            } else {
                ("is within", "cannot tell")
            };
            format!(
                "This length {lies} the file's declared coincidence distance ε_in = {} m, so \
                 the file {tells} it from zero. Recourse: L",
                Readable(eps_in)
            )
        };
        let offer = |eps_in: f64, near: f64, partly: bool| {
            format!(
                "{}, or, if this length is intended, re-export the file with its uncertainty \
                 declared below {} m and tighten the tolerance below {}",
                head(eps_in, partly),
                Readable(near),
                band.offer_told(near).unwrap().told_in(Notation::CANONICAL)
            )
        };
        let both = |eps_in: f64, near: f64| offer(eps_in, near, false);
        let rows: [(MarginDiag, FileCoincidence, Option<String>); 13] = [
            // One in-band row whole, so the closures cannot drift with it.
            (
                MarginDiag::value(5e-9),
                at(1e-8),
                Some(
                    "This length is within the file's declared coincidence distance ε_in = \
                     1e-8 m, so the file cannot tell it from zero. Recourse: L, or, if this \
                     length is intended, re-export the file with its uncertainty declared below \
                     5e-9 m and tighten the tolerance below 5e-10 m"
                        .to_owned(),
                ),
            ),
            (MarginDiag::value(1e-9), at(1e-9), Some(both(1e-9, 1e-9))),
            // A zero-band margin reads as the in-band one does: the run's
            // own placement picks no other words.
            (MarginDiag::value(5e-10), at(1e-9), Some(both(1e-9, 5e-10))),
            // The nearer end decides that the sentence is read, the
            // farther whether the size is within ε_in or only may be: an
            // enclosure reaching past ε_in may hold sizes the file tells
            // from zero. One such row whole, too.
            (
                MarginDiag::enclosure(5e-10, 2e-9),
                at(1e-9),
                Some(
                    "This length may lie within the file's declared coincidence distance \
                     ε_in = 1e-9 m, so the file might not tell it from zero. Recourse: L, or, \
                     if this length is intended, re-export the file with its uncertainty \
                     declared below 5e-10 m and tighten the tolerance below 5e-11 m"
                        .to_owned(),
                ),
            ),
            (
                MarginDiag::enclosure(4e-10, 2e-9),
                at(1e-9),
                Some(offer(1e-9, 4e-10, true)),
            ),
            (
                MarginDiag::enclosure(2e-9, 2e-6),
                at(1e-6),
                Some(offer(1e-6, 2e-9, true)),
            ),
            // No smaller tolerance decides it: the lever alone, and no
            // decision's note, whatever the reading shows at rest.
            (MarginDiag::value(-5e-10), at(1e-9), Some(head(1e-9, false))),
            (MarginDiag::value(0.0), at(1e-9), Some(head(1e-9, false))),
            (
                MarginDiag::enclosure(-2e-10, 3e-10),
                at(1e-9),
                Some(head(1e-9, false)),
            ),
            // Past ε_in: the file tells the size from zero, so the offer
            // stands.
            (MarginDiag::value(5e-9), at(4e-9), None),
            (MarginDiag::value(5e-10), at(4e-10), None),
            (MarginDiag::enclosure(2e-9, 8e-9), at(1e-9), None),
            (MarginDiag::INVALID, at(1e-9), None),
        ];
        for (margin, file, want) in rows {
            let got = margin.sized_recourse_in_file(band, words, file);
            match want {
                Some(want) => assert_eq!(got, want, "{margin}"),
                None => assert_eq!(got, margin.sized_recourse(band, words), "{margin}"),
            }
        }
    }

    /// **A miss within ε_in but beyond ε names re-exporting the file** (D4 ¶1):
    /// a banded miss past the zero threshold, or a definite one, where its
    /// reading lies within ε_in, or "may lie" within it where only its
    /// nearer end does. A miss the kernel's fit may have made keeps the
    /// kernel-bug note and claims nothing of the file's data. Anything
    /// else keeps its at-rest ending.
    #[test]
    fn a_miss_within_eps_in_names_re_exporting_the_file() {
        let band = band_1e9();
        let file = FileCoincidence::new(1e-6);
        let file_words = |lies: &str, tail: &str| {
            format!(
                "This miss lies beyond the tolerance and {lies} the file's declared coincidence \
                 distance ε_in = 1e-6 m, to which alone the file's data claims to agree. \
                 Recourse: re-export the file more precisely{tail}"
            )
        };
        let fit_words = |lies: &str| {
            format!(
                "This miss lies beyond the tolerance and {lies} the file's declared coincidence \
                 distance ε_in = 1e-6 m, and may be the kernel's own approximation. Recourse: \
                 loosen the tolerance, as a last resort; this refusal may indicate a kernel bug \
                 worth reporting"
            )
        };
        let persists = "; a miss that persists there means the file is damaged, worth reporting \
                        to the program that wrote it";
        let banded = |m| MissReading::Banded(m, band);
        for (miss, lies) in [
            (banded(MarginDiag::value(5e-9)), Some("within")),
            (banded(MarginDiag::value(-5e-9)), Some("within")),
            (banded(MarginDiag::enclosure(2e-9, 5e-9)), Some("within")),
            (banded(MarginDiag::value(1e-6)), Some("within")),
            (
                MissReading::Definite(MarginDiag::value(3e-7)),
                Some("within"),
            ),
            (
                MissReading::Definite(MarginDiag::value(-1e-6)),
                Some("within"),
            ),
            // An enclosure across ε_in: it may lie within it.
            (
                MissReading::Definite(MarginDiag::enclosure(5e-7, 2e-6)),
                Some("may lie within"),
            ),
            // Within ε: no miss at this run's tolerance.
            (banded(MarginDiag::value(5e-10)), None),
            (banded(MarginDiag::enclosure(-2e-9, 5e-9)), None),
            (
                banded(MarginDiag::enclosure(5e-9, 2e-6)),
                Some("may lie within"),
            ),
            // Past ε_in: the file's data misses its own distance too.
            (banded(MarginDiag::value(2e-6)), None),
            (MissReading::Definite(MarginDiag::value(2e-6)), None),
            (
                MissReading::Definite(MarginDiag::enclosure(2e-6, 3e-6)),
                None,
            ),
            (banded(MarginDiag::INVALID), None),
            (MissReading::Definite(MarginDiag::INVALID), None),
        ] {
            let got_file = file.miss_recourse_in_file(miss, MissSource::File, "AT REST");
            let got_fit = file.miss_recourse_in_file(miss, MissSource::Fit, "AT REST");
            match lies {
                Some(lies) => {
                    let tail = if lies == "within" { "" } else { persists };
                    assert_eq!(got_file, file_words(lies, tail), "{miss:?}");
                    assert_eq!(got_fit, fit_words(lies), "{miss:?}");
                }
                None => {
                    assert_eq!(got_file, "AT REST", "{miss:?}");
                    assert_eq!(got_fit, "AT REST", "{miss:?}");
                }
            }
        }
    }

    /// The reading renders in the formatter's own number format, and the
    /// door hands back exactly the numbers the classifier saw.
    #[test]
    fn the_reading_renders_and_the_door_returns_it_exactly() {
        let e = MarginDiag::enclosure(-2e-9, 3e-9);
        assert_eq!(format!("{e:e}"), "[-2e-9, 3e-9]");
        assert_eq!(format!("{}", MarginDiag::value(0.5)), "0.5");
        assert_eq!(
            MarginDiag::enclosure(0.0, 2e-9).readable().to_string(),
            "[0, 2e-9]"
        );
        assert_eq!(MarginDiag::value(2.0).readable().to_string(), "2");
        assert_eq!(MarginDiag::value(-0.0).readable().to_string(), "0");
        assert_eq!(
            MarginDiag::enclosure(-3e-9, -2e-9)
                .readable_below_zero()
                .to_string(),
            "[2e-9, 3e-9]"
        );
        assert_eq!(
            MarginDiag::value(-0.5).readable_below_zero().to_string(),
            "0.5"
        );
        assert_eq!(
            MarginDiag::INVALID.to_string(),
            "invalid (NaN or a refused enclosure)"
        );
        assert_eq!(
            e.diagnostic_f64_for_error_text(),
            ErrorTextReading::Enclosure {
                lo: -2e-9,
                hi: 3e-9
            }
        );
        assert_eq!(e.kind(), MarginKind::Enclosure);
    }

    /// **The terminal sliver is the classifier's verdict**, recorded on
    /// the escalation it mints: an enclosure wholly inside one open
    /// sliver band, on either side, is terminal; touching a threshold or
    /// straddling zero is curable; a point margin and a poisoned one are
    /// never terminal.
    /// The reading nearer zero binds a shared offer, whichever side it
    /// lies on and whatever its kind; an unreadable one binds first.
    #[test]
    fn the_reading_nearer_zero_binds_a_shared_offer() {
        let v = MarginDiag::value;
        let e = MarginDiag::enclosure;
        let rows = [
            ("two points", v(3e-9), v(6e-9)),
            ("across the sign", v(-3e-9), v(6e-9)),
            (
                "enclosures by their nearer end",
                e(-4e-9, -3e-9),
                e(3.5e-9, 9e-9),
            ),
            ("an enclosure against a point", e(2e-9, 9e-9), v(2.5e-9)),
            ("an unreadable reading", MarginDiag::INVALID, v(1e-12)),
        ];
        for (what, near, far) in rows {
            assert!(near.binds_before(far), "{what}: the nearer binds");
            assert!(!far.binds_before(near), "{what}: the farther does not");
        }
    }

    #[test]
    fn the_classifier_records_whether_an_escalation_is_a_terminal_sliver() {
        use crate::Interval;
        let band = band_1e9();
        let at = |lo: f64, hi: f64| {
            Interval::hull(Interval::point(lo), Interval::point(hi))
                .sign_within(band)
                .unwrap_err()
                .terminal_sliver
        };
        let rows = [
            (2e-9, 5e-9, true),
            (-5e-9, -2e-9, true),
            (1e-9, 5e-9, false),
            (2e-9, 1e-8, false),
            (-2e-9, 5e-9, false),
        ];
        for (lo, hi, want) in rows {
            assert_eq!(at(lo, hi), want, "[{lo:e}, {hi:e}]");
        }
        assert!(
            !5e-9.sign_within(band).unwrap_err().terminal_sliver,
            "a point"
        );
        assert!(
            !f64::NAN.sign_within(band).unwrap_err().terminal_sliver,
            "poison"
        );
    }

    /// An undecided enclosure holds a zero where either end of the zero
    /// band is reached; a point and a poisoned margin never do.
    #[test]
    fn an_undecided_enclosure_says_whether_it_holds_a_zero() {
        use crate::Interval;
        let band = band_1e9();
        let rows = [
            (0.0, 5e-9, true),
            (1e-9, 5e-9, true),
            (-2e-9, 5e-9, true),
            (-5e-9, -1e-9, true),
            (2e-9, 5e-9, false),
            (2e-9, 5e-8, false),
            (-5e-8, -2e-9, false),
        ];
        for (lo, hi, want) in rows {
            let read = Interval::from_bounds(lo, hi)
                .sign_within(band)
                .unwrap_err()
                .named(PredicateAsked::SideOfPlane.erased());
            assert_eq!(read.encloses_a_zero(), want, "[{lo:e}, {hi:e}]");
        }
        for (what, x) in [("a point", 5e-9), ("poison", f64::NAN)] {
            let read = x
                .sign_within(band)
                .unwrap_err()
                .named(PredicateAsked::SideOfPlane.erased());
            assert!(!read.encloses_a_zero(), "{what}");
        }
    }

    #[test]
    fn sign_flip_is_an_involution_and_swaps_definites() {
        assert_eq!(Sign::Negative.flip(), Sign::Positive);
        assert_eq!(Sign::Positive.flip(), Sign::Negative);
        assert_eq!(Sign::Zero.flip(), Sign::Zero);
        for s in [Sign::Negative, Sign::Zero, Sign::Positive] {
            assert_eq!(s.flip().flip(), s);
        }
    }

    #[test]
    fn sign_projections_partition() {
        // Each sign satisfies exactly one projection.
        for s in [Sign::Negative, Sign::Zero, Sign::Positive] {
            let hits = [s.is_negative(), s.is_zero(), s.is_positive()];
            assert_eq!(hits.iter().filter(|&&b| b).count(), 1, "{s:?}");
        }
        assert!(Sign::Negative.is_negative());
        assert!(Sign::Zero.is_zero());
        assert!(Sign::Positive.is_positive());
    }

    #[test]
    fn sign_display() {
        assert_eq!(Sign::Negative.to_string(), "negative");
        assert_eq!(Sign::Zero.to_string(), "zero");
        assert_eq!(Sign::Positive.to_string(), "positive");
    }

    #[test]
    fn band_new_accepts_and_exposes_thresholds() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        assert_eq!(band.zero(), 1e-9);
        assert_eq!(band.escalate(), 1e-8);
        // Extremes of validity: subnormal zero, near-MAX escalate.
        assert!(Band::new(5e-324, 1e-300).is_ok());
        assert!(Band::new(1.0, f64::MAX).is_ok());
    }

    #[test]
    fn band_new_rejects_invalid_thresholds() {
        // Non-positive / non-finite `zero`.
        for zero in [0.0, -0.0, -1e-9, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Band::new(zero, 1e-8),
                Err(BandError::InvalidValue {
                    field: BandField::Zero,
                    value: zero,
                }),
                "zero = {zero:?}"
            );
        }
        // Non-positive / non-finite `escalate`.
        for escalate in [0.0, -1e-8, f64::INFINITY] {
            assert_eq!(
                Band::new(1e-9, escalate),
                Err(BandError::InvalidValue {
                    field: BandField::Escalate,
                    value: escalate,
                }),
                "escalate = {escalate:?}"
            );
        }
        // NaN separately (NaN != NaN defeats assert_eq on the error).
        let err = Band::new(f64::NAN, 1e-8).expect_err("NaN zero must be rejected");
        assert!(matches!(
            err,
            BandError::InvalidValue {
                field: BandField::Zero,
                value,
            } if value.is_nan()
        ));
        let err = Band::new(1e-9, f64::NAN).expect_err("NaN escalate must be rejected");
        assert!(matches!(
            err,
            BandError::InvalidValue {
                field: BandField::Escalate,
                value,
            } if value.is_nan()
        ));
        // A bad `zero` is reported first even when both are bad.
        assert_eq!(
            Band::new(-1.0, f64::INFINITY),
            Err(BandError::InvalidValue {
                field: BandField::Zero,
                value: -1.0,
            })
        );
    }

    #[test]
    fn band_new_rejects_empty_band() {
        // zero == escalate: the open band would be empty.
        assert_eq!(
            Band::new(1e-9, 1e-9),
            Err(BandError::Empty {
                zero: 1e-9,
                escalate: 1e-9,
            })
        );
        // zero > escalate: inverted.
        assert_eq!(
            Band::new(1e-8, 1e-9),
            Err(BandError::Empty {
                zero: 1e-8,
                escalate: 1e-9,
            })
        );
    }

    #[test]
    fn band_error_display() {
        assert_eq!(
            Band::new(-1e-9, 1e-8).unwrap_err().to_string(),
            "the band's zero threshold is -1e-9, and must be finite and positive. Recourse: \
             for a band derived from the tolerance, set a smaller tolerance or name a longer \
             lever arm, so that its thresholds stay finite; a band built directly wants \
             finite, positive ones"
        );
        assert_eq!(
            Band::new(1e-9, f64::INFINITY).unwrap_err().to_string(),
            "the band's escalate threshold is inf, and must be finite and positive. Recourse: \
             for a band derived from the tolerance, set a smaller tolerance or name a longer \
             lever arm, so that its thresholds stay finite; a band built directly wants \
             finite, positive ones"
        );
        assert_eq!(
            Band::new(1e-8, 1e-9).unwrap_err().to_string(),
            "the band's zero threshold 1e-8 is not below its escalate threshold 1e-9, so the \
             band is empty. Recourse: raise the escalate threshold above the zero threshold; \
             a band derived from the tolerance does, at every multiplier a run admits"
        );
        // The lever-arm variant (an invalid arm returns before the global
        // tolerance is read, so this stays pure).
        assert_eq!(
            Band::angular_at(Tol::witness(), f64::NEG_INFINITY)
                .unwrap_err()
                .to_string(),
            "the band's lever arm is -inf, and must be finite and positive. Recourse: name \
             the lever arm the decision turns on (a radius of curvature or an extent), or \
             classify a linear margin instead"
        );
    }

    /// **`BandError`'s half of the recourse claim, made enforceable.**
    /// Every arm states a condition; until this row, none of them said
    /// what to do about it, and the consumers that render a `BandError`
    /// whole — tier 3's `Band` arm is literally `"tier 3: {error}"` —
    /// contributed no recourse of their own, so the message a user read
    /// stopped at the condition.
    ///
    /// **This is a floor, not a proof**, on the same terms as
    /// `topo`'s `every_chart_region_arm_names_a_recourse`: a vocabulary
    /// check cannot tell a recourse from a sentence containing a verb,
    /// and a new arm whose recourse uses a word not on this list fails
    /// it honestly — extend the list in the same change. What it
    /// catches is the arm added with no second clause at all.
    #[test]
    fn every_band_error_arm_names_a_recourse() {
        const RECOURSE_VERBS: &[&str] = &["lower", "raise", "name", "classify", "wants"];
        let arms = [
            BandError::InvalidValue {
                field: BandField::Zero,
                value: -1e-9,
            },
            BandError::InvalidValue {
                field: BandField::Escalate,
                value: f64::INFINITY,
            },
            BandError::InvalidLeverArm { value: 0.0 },
            BandError::Empty {
                zero: 1e-8,
                escalate: 1e-9,
            },
        ];
        // Three variants; `InvalidValue` is rendered at both of its
        // fields, because the field name is interpolated into the message.
        assert_eq!(arms.len(), 4, "an arm was added without a row here");
        for arm in &arms {
            let msg = arm.to_string();
            // The text is the payload, then the recourse, each once.
            let payload = arm.payload().to_string();
            assert!(!payload.contains("Recourse"), "{payload}");
            assert_eq!(msg, format!("{payload}. {}", arm.recourse()));
            let lower = msg.to_lowercase();
            assert!(
                RECOURSE_VERBS.iter().any(|v| lower.contains(v)),
                "no recourse in: {msg}"
            );
        }
    }

    /// The pure scaling policy the three tolerance-coupled constructors
    /// share (the constructors themselves, and both reachable arms of
    /// their `# Errors`, are tested in `tests/band_tolerance.rs`).
    #[test]
    fn from_thresholds_scales_by_ambiguity_k() {
        let band = Band::from_thresholds(2.5e-7, DEFAULT_K).unwrap();
        assert_eq!(band.zero(), 2.5e-7);
        assert_eq!(band.escalate(), DEFAULT_K * 2.5e-7);

        // The documented failure residue: a threshold within a factor K
        // of f64::MAX overflows the escalate product to infinity and is
        // rejected as a typed error, not a silently invalid band.
        assert_eq!(
            Band::from_thresholds(f64::MAX, DEFAULT_K),
            Err(BandError::InvalidValue {
                field: BandField::Escalate,
                value: f64::INFINITY,
            })
        );
    }

    /// **The door and the spelling it replaces are the same band.**
    /// `Band::linear_at(tol, eps)` is `Band::new(eps, tol.k() * eps)`,
    /// bit for bit, at whatever K the run is configured at — which is
    /// what lets the suites that open-coded the product point here
    /// without moving a threshold.
    ///
    /// Reads the committed tolerance through `Tol::witness` and never
    /// initializes it: K is read off the run rather than written here,
    /// so the row holds at every point of the CI's `CAD_TOLERANCE_EPS`
    /// matrix, and `tests/ambiguity_k_env.rs` is what exercises a K
    /// other than the default at all — it re-execs at K = 25, and
    /// nothing in `.github/` or `scripts/` varies K.
    #[test]
    fn linear_at_agrees_with_the_inline_spelling() {
        let tol = Tol::witness();
        let k = tol.k();
        for eps in [1e-12, 1e-9, 1e-6, 1.0, 2.5e-7, tol.eps()] {
            assert_eq!(
                Band::linear_at(tol, eps),
                Band::new(eps, k * eps),
                "eps = {eps:e}"
            );
            let band = Band::linear_at(tol, eps).expect("a band at a sane eps and the run's K");
            assert_eq!(band.zero(), eps);
            assert_eq!(band.escalate(), k * eps);
        }
        // At the run's own ε it IS the run's linear band — the door
        // differs from `Band::linear` in where ε comes from, nothing
        // else.
        assert_eq!(Band::linear_at(tol, tol.eps()), Band::linear(tol));

        // The ε is the CALLER's, so unlike `Band::linear` this door can
        // be handed one no tolerance would have committed — refused on
        // `zero`, and refused identically by the spelling it replaces.
        for bad in [0.0, -1.0, f64::INFINITY] {
            assert_eq!(
                Band::linear_at(tol, bad),
                Err(BandError::InvalidValue {
                    field: BandField::Zero,
                    value: bad,
                }),
                "eps = {bad:?}"
            );
            assert_eq!(Band::linear_at(tol, bad), Band::new(bad, k * bad));
        }
    }

    /// `Band::angular_at` validates the lever arm *before* it reads the
    /// global tolerance (early return), so a rejected arm never touches the
    /// global `OnceLock` — these cases are pure and safe alongside the
    /// funnel discipline. The valid-arm paths (θ = ε/r, the κ-scaled case,
    /// and the escalate-overflow residue) are global-coupled and live in
    /// `tests/band_tolerance.rs`.
    #[test]
    fn angular_at_rejects_invalid_lever_arm() {
        for arm in [0.0, -0.0, -1.0, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Band::angular_at(Tol::witness(), arm),
                Err(BandError::InvalidLeverArm { value: arm }),
                "arm = {arm:?}"
            );
        }
        // NaN separately (NaN != NaN defeats assert_eq on the error).
        let err =
            Band::angular_at(Tol::witness(), f64::NAN).expect_err("NaN lever arm must be rejected");
        assert!(matches!(
            err,
            BandError::InvalidLeverArm { value } if value.is_nan()
        ));
    }

    /// The boundary table: every closure choice at f64, spelled out
    /// against the fixed band (zero = 1e-9, escalate = 1e-8).
    #[test]
    fn f64_boundary_table() {
        let band = band_1e9();
        // First representable values beyond each threshold.
        let above_zero = 1e-9f64.next_up();
        let below_escalate = 1e-8f64.next_down();

        let indeterminate = |m: f64| {
            Err(OpenSign {
                margin: MarginDiag::value(m),
                band,
                terminal_sliver: false,
            })
        };

        #[rustfmt::skip]
        let table: &[(f64, Result<Sign, OpenSign>, &str)] = &[
            // -- Coincidence region: CLOSED at |m| = zero (D4 defines
            //    coincidence as |m| <= eps, and the classifier's Zero
            //    region matches the definition exactly).
            (0.0,             Ok(Sign::Zero), "true zero"),
            (-0.0,            Ok(Sign::Zero), "negative zero — the sign of a fp zero is a representation artifact"),
            (1e-9,            Ok(Sign::Zero), "exactly +zero: boundary closed toward Zero"),
            (-1e-9,           Ok(Sign::Zero), "exactly -zero: boundary closed toward Zero"),
            (5e-324,          Ok(Sign::Zero), "minimum positive subnormal is deep inside the coincidence region"),
            (-5e-324,         Ok(Sign::Zero), "minimum negative subnormal likewise"),
            // -- Ambiguity band: the OPEN interval (zero, escalate).
            (above_zero,      indeterminate(above_zero), "first value above +zero: already indeterminate"),
            (-above_zero,     indeterminate(-above_zero), "first value below -zero: already indeterminate"),
            (5e-9,            indeterminate(5e-9), "mid-band"),
            (-5e-9,           indeterminate(-5e-9), "mid-band, negative"),
            (below_escalate,  indeterminate(below_escalate), "last value below +escalate: still indeterminate"),
            (-below_escalate, indeterminate(-below_escalate), "last value above -escalate: still indeterminate"),
            // -- Definite regions: CLOSED at |m| = escalate (a margin of
            //    exactly K*eps has the full designed clearance).
            (1e-8,            Ok(Sign::Positive), "exactly +escalate: boundary closed toward definite"),
            (-1e-8,           Ok(Sign::Negative), "exactly -escalate: boundary closed toward definite"),
            (1.0,             Ok(Sign::Positive), "far outside the band"),
            (-1.0,            Ok(Sign::Negative), "far outside the band, negative"),
            (f64::INFINITY,   Ok(Sign::Positive), "an infinite margin is maximally definite"),
            (f64::NEG_INFINITY, Ok(Sign::Negative), "likewise toward -inf"),
            // -- Poison: NaN never takes a branch.
            (f64::NAN,        Err(OpenSign { margin: MarginDiag::INVALID, band, terminal_sliver: false }), "NaN margin is Invalid, not a near-miss"),
        ];

        for (margin, expected, why) in table {
            assert_eq!(
                margin.sign_within(band).map(|d| d.sign),
                *expected,
                "margin {margin:e}: {why}"
            );
        }
    }

    #[test]
    fn naming_an_open_sign_keeps_its_reading() {
        let open = 5e-9f64
            .sign_within(band_1e9())
            .expect_err("mid-band margin must be left open");
        let named = open.named(PredicateAsked::SideOfPlane.erased());
        assert_eq!(named.predicate, PredicateAsked::SideOfPlane.erased());
        assert_eq!(
            (named.margin, named.band, named.terminal_sliver),
            (open.margin, open.band, open.terminal_sliver)
        );
    }

    /// Golden strings: the Display output is the D4 ¶3 actionable error a
    /// user sees, so its exact wording is under test.
    ///
    /// An escalation is a band-decided arm, so its ending carries the
    /// tolerance arm with THE VALUE ITS MARGIN GIVES (D4 ¶1 (i)) —
    /// `|m|/K`, which at `K = 10` is `5e-10` for both margins here. The
    /// levers are the constant's; the number is not, and cannot be.
    #[test]
    fn indeterminate_display_golden_strings() {
        let band = band_1e9();

        let above = 5e-9f64
            .sign_within(band)
            .expect_err("mid-band margin must be indeterminate")
            .named(PredicateAsked::SideOfPlane.erased());
        assert_eq!(
            above.to_string(),
            format!(
                "margin 5e-9 lies inside the ambiguity band (1e-9, 1e-8) — a \
                 near-coincidence; Recourse: {COINCIDENCE_RECOURSE}, or, if this size is \
                 intended, tighten the tolerance below 5e-10 m"
            )
        );

        let named = (-5e-9f64)
            .sign_within(band)
            .expect_err("mid-band margin must be indeterminate")
            .named(PredicateAsked::SideOfPlane.erased());
        assert_eq!(
            named.to_string(),
            format!(
                "margin -5e-9 lies inside the ambiguity band (1e-9, 1e-8) — a \
                 near-coincidence; Recourse: {COINCIDENCE_RECOURSE}, or, if this size is \
                 intended, tighten the tolerance below 5e-10 m"
            )
        );
        // The payload view is the same message minus the shared tail —
        // what a composing site embeds next to its own recourse.
        assert_eq!(
            named.payload().to_string(),
            "margin -5e-9 lies inside the ambiguity band (1e-9, 1e-8)"
        );

        let invalid = f64::NAN
            .sign_within(band)
            .expect_err("NaN margin must be indeterminate")
            .named(PredicateAsked::Transversality.erased());
        // An unreadable margin names no tolerance — no smaller one
        // reads it — and the input check it wants first joins the levers
        // under the one label.
        assert_eq!(
            invalid.to_string(),
            format!(
                "margin is invalid (NaN or a refused enclosure) against the ambiguity \
                 band (1e-9, 1e-8) — Recourse: check the operation's inputs upstream, then \
                 {COINCIDENCE_RECOURSE}; {UNREADABLE_MARGIN_NOTE}"
            )
        );

        // The interval variant's wording; it is constructed here
        // directly, because the interval scalar that produces it
        // organically has its own tests.
        let enclosure = Indeterminate {
            margin: MarginDiag::enclosure(-2e-9, 5e-9),
            band,
            predicate: PredicateAsked::SideOfPlane.erased(),
            terminal_sliver: false,
        };
        // An enclosure straddling zero names no tolerance either (no
        // smaller one decides BOTH ends onto the passing side), and
        // subdividing is the lever that joins the door's.
        assert_eq!(
            enclosure.to_string(),
            format!(
                "enclosure [-2e-9, 5e-9] cannot be classified against the ambiguity \
                 band (1e-9, 1e-8) — Recourse: subdivide the parameter box for a tighter \
                 enclosure, or {COINCIDENCE_RECOURSE}"
            )
        );

        // An enclosure wholly inside one sliver band is terminal: no
        // subdivision decides it, so none is offered, and the tolerance
        // that does is.
        let sliver = Indeterminate {
            terminal_sliver: true,
            ..Indeterminate {
                margin: MarginDiag::enclosure(2e-9, 5e-9),
                ..enclosure
            }
        };
        assert_eq!(
            sliver.to_string(),
            format!(
                "enclosure [2e-9, 5e-9] cannot be classified against the ambiguity \
                 band (1e-9, 1e-8) — Recourse: {COINCIDENCE_RECOURSE}, or, if this size is \
                 intended, tighten the tolerance below 2e-10 m"
            )
        );

        // A reader over stored geometry gives the poison its own note,
        // which speaks for it: no operation's inputs are named.
        assert_eq!(
            invalid.ending_noted(COINCIDENCE_RECOURSE, UNREADABLE_STORED_MARGIN_NOTE),
            format!("Recourse: {COINCIDENCE_RECOURSE}; {UNREADABLE_STORED_MARGIN_NOTE}")
        );

        // The reading's own lever is the ending's, so the undecided
        // shape keeps it.
        for (diag, lever) in [
            (&invalid, "check the operation's inputs upstream, then"),
            (
                &enclosure,
                "subdivide the parameter box for a tighter enclosure, or",
            ),
        ] {
            let ending = diag.ending(COINCIDENCE_RECOURSE);
            assert!(
                ending.starts_with(&format!("Recourse: {lever} {COINCIDENCE_RECOURSE}")),
                "{diag:?}: {ending}"
            );
            assert_eq!(
                diag.undecided("whether it holds", &ending).to_string(),
                format!(
                    "whether it holds is undecided: {}. {ending}",
                    diag.payload()
                ),
            );
        }
    }

    proptest! {
        /// Negation antisymmetry: classification commutes with negation.
        /// Definite outcomes flip; indeterminate stays indeterminate with
        /// the margin mirrored and the band unchanged. The band is
        /// randomized (zero over nine decades, ratio K' in [1.5, 100])
        /// and the margin is generated *relative to escalate* so all
        /// three regions are hit at every band scale.
        #[test]
        fn negation_antisymmetry(
            zero in 1.0e-12..1.0e-3f64,
            ratio in 1.5..100.0f64,
            t in -3.0..3.0f64,
        ) {
            let band = Band::new(zero, zero * ratio).unwrap();
            let m = t * band.escalate();
            match (m.sign_within(band).map(|d| d.sign), (-m).sign_within(band).map(|d| d.sign)) {
                (Ok(s), Ok(s_neg)) => prop_assert_eq!(s_neg, s.flip()),
                (Err(e), Err(e_neg)) => {
                    prop_assert_eq!(e.band, band);
                    prop_assert_eq!(e_neg.band, band);
                    prop_assert_eq!(e.margin, MarginDiag::value(m));
                    prop_assert_eq!(e_neg.margin, MarginDiag::value(-m));
                }
                (a, b) => prop_assert!(
                    false,
                    "definiteness must be symmetric under negation: \
                     sign_within({}) = {:?} but sign_within({}) = {:?}",
                    m, a, -m, b
                ),
            }
        }

        /// Monotonicity: under the classification order (`Sign`'s derived
        /// `Ord`, Negative < Zero < Positive) a larger margin never
        /// classifies strictly lower — so two definite-and-different
        /// outcomes can never invert. (Indeterminate outcomes carry no
        /// order and are skipped.)
        ///
        /// This is *implied* by `outcomes_respect_the_band`: that property
        /// pins each outcome to one of three ordered, disjoint margin
        /// regions (Negative below −escalate, Zero within ±zero, Positive
        /// above escalate), and three ordered disjoint regions cannot
        /// produce an inversion. It is kept as executable documentation of
        /// the ordering, not as independent coverage.
        #[test]
        fn classification_is_monotone(
            zero in 1.0e-12..1.0e-3f64,
            ratio in 1.5..100.0f64,
            t1 in -3.0..3.0f64,
            t2 in -3.0..3.0f64,
        ) {
            let band = Band::new(zero, zero * ratio).unwrap();
            let (lo, hi) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
            let (m_lo, m_hi) = (lo * band.escalate(), hi * band.escalate());
            if let (Ok(s_lo), Ok(s_hi)) = (m_lo.sign_within(band).map(|d| d.sign), m_hi.sign_within(band).map(|d| d.sign)) {
                prop_assert!(
                    s_lo <= s_hi,
                    "inversion: sign_within({}) = {:?} > sign_within({}) = {:?}",
                    m_lo, s_lo, m_hi, s_hi
                );
            }
        }

        /// The Zero region contains a symmetric neighborhood of 0: any
        /// |t| < 1 scaled by the zero threshold classifies as Zero from
        /// both sides. (|t| < 1 implies fl(|t|·zero) <= zero: the true
        /// product is < zero and rounding a value below zero cannot exceed
        /// zero, since zero itself is representable.) This proves one
        /// direction only — margins below the threshold are Zero. The
        /// converse (Zero *implies* |m| <= zero, so the region is no
        /// larger than the coincidence interval) is the Zero arm of
        /// `outcomes_respect_the_band`; this property does not characterize
        /// the region exactly on its own.
        #[test]
        fn zero_region_is_symmetric(
            zero in 1.0e-12..1.0e-3f64,
            ratio in 1.5..100.0f64,
            t in -1.0..1.0f64,
        ) {
            let band = Band::new(zero, zero * ratio).unwrap();
            let m = t * zero;
            prop_assert_eq!(m.sign_within(band).map(|d| d.sign), Ok(Sign::Zero));
            prop_assert_eq!((-m).sign_within(band).map(|d| d.sign), Ok(Sign::Zero));
        }

        /// Band-respecting: every outcome implies the margin's location.
        /// Definite outcomes only occur outside the open band; the
        /// indeterminate outcome only inside it, carrying the exact
        /// margin, the exact band, and no predicate name.
        #[test]
        fn outcomes_respect_the_band(
            zero in 1.0e-12..1.0e-3f64,
            ratio in 1.5..100.0f64,
            t in -3.0..3.0f64,
        ) {
            let band = Band::new(zero, zero * ratio).unwrap();
            let m = t * band.escalate();
            match m.sign_within(band).map(|d| d.sign) {
                Ok(Sign::Zero) => prop_assert!(m.abs() <= band.zero()),
                Ok(Sign::Positive) => prop_assert!(m >= band.escalate()),
                Ok(Sign::Negative) => prop_assert!(m <= -band.escalate()),
                Err(e) => {
                    prop_assert!(
                        m.abs() > band.zero() && m.abs() < band.escalate(),
                        "indeterminate for out-of-band margin {}", m
                    );
                    prop_assert_eq!(e.margin, MarginDiag::value(m));
                    prop_assert_eq!(e.band, band);
                }
            }
        }
    }

    /// **The undecided refusal's one shape**: the subject, " is
    /// undecided: ", the payload view (never the shared tail), ". ", and
    /// the ending as given — whatever Display each piece is.
    #[test]
    fn an_undecided_refusal_reads_subject_payload_and_ending() {
        let band = band_1e9();
        let named = (-5e-9f64)
            .sign_within(band)
            .expect_err("mid-band margin must be indeterminate")
            .named(PredicateAsked::SideOfPlane.erased());
        let text = named
            .undecided("whether S", format_args!("Recourse: {}", "R"))
            .to_string();
        assert_eq!(
            text,
            "whether S is undecided: margin -5e-9 lies inside the ambiguity band (1e-9, 1e-8). \
             Recourse: R"
        );
        let invalid = f64::NAN
            .sign_within(band)
            .expect_err("NaN margin must be indeterminate")
            .named(PredicateAsked::SideOfPlane.erased());
        assert_eq!(
            invalid.undecided(String::from("T"), "E").to_string(),
            format!("T is undecided: {}. E", invalid.payload()),
            "the payload view of a poisoned margin, with no shared tail"
        );
    }
}
