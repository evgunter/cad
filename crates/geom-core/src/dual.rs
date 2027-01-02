//! Forward-mode dual numbers — the derivative-carrying instantiation of
//! [`Real`].
//!
//! A [`Dual`] pairs a value with the derivatives of that value, one per
//! slot of its tangent, each with respect to the parameter its
//! evaluation seeded there: evaluating a recipe at `x` seeded in a slot
//! yields `f(x)` with `f'(x)` in that slot — exact forward-mode
//! differentiation, no finite differences, one pass.
//! The wrapper is generic over the base scalar: `Dual<f64>` ([`Dual64`])
//! gives fast sensitivities, `Dual<Interval>` ([`DualInterval`]) gives
//! *certified* derivative enclosures — the same chain-rule code serves
//! both, which is the point of writing the chain rules in
//! [`Real`]-surface operations.
//!
//! # In-house generic wrapper; num-dual is a test oracle
//!
//! num-dual routes its transcendentals through the base scalar's `Float`
//! implementation — **std** `sin`/`cos`, not the `libm` crate D9
//! mandates — so a `Real` written over `num_dual::Dual64` could not keep
//! its value part bit-identical to the plain-`f64` run of the same
//! recipe, and wrapping it to fix the value channel would reimplement
//! every chain rule anyway. So the dual is in-house, its chain rules in
//! our own trait ops, and num-dual is a **dev-dependency oracle**: the
//! test suite compares our `Dual<f64>` derivatives against num-dual's
//! within ulp bounds (the `num_dual_oracle` test module says why its
//! *value* channel legitimately differs from ours).
//!
//! # THE contract: the value channel *is* the plain-`T` computation
//!
//! For every operation, `Dual { value: x, .. }.op().value` is **bit-
//! identical** to `x.op()` at the base scalar. This holds by construction
//! — the value channel literally computes with `T`'s own operations, never
//! a rearranged variant — and it is what makes a dual replay trustworthy:
//! the value part of a `Dual<f64>` run *is* the `f64` run (poison
//! semantics included: `f64`'s NaN-at-`powi(_, 0)` guard, the interval
//! scalar's clamp-and-decorate behavior — all inherited verbatim), with
//! the derivative riding alongside. Under test across every operation.
//!
//! Derivative channels have no such cross-type identity — they are new
//! computations. Their association orders are fixed and documented per
//! method (D9 determinism), and [`Real::sin_cos`] is the primitive that
//! pays off here: one `sin_cos` of the value serves the value *and*
//! derivative channels of both trigonometric components.
//!
//! # Kink conventions (`abs`, `min`, `max`, `floor`, `copysign`)
//!
//! The non-smooth operations need sign/order decisions that [`Real`]
//! deliberately cannot express, so they live in a sealed crate-private
//! helper trait ([`KinkJacobian`]) implemented per base scalar. The
//! ratified conventions:
//!
//! - **`abs`**: derivative factor `sign(value)`. At `f64`: `+1` for
//!   `value ≥ 0` — *including both signed zeros* (the sign of a
//!   floating-point zero is a representation artifact; `+1` matches
//!   `abs'(0⁺)`, a fixed subgradient pick, ties-keep-self flavored) —
//!   `−1` for `value < 0`, NaN propagates. At `Interval`: `[1, 1]` for a
//!   value enclosure in `[0, ∞)`, `[−1, −1]` in `(−∞, 0]`, and the honest
//!   hull `[−1, 1]` for a zero-straddling enclosure — an *enclosure of the
//!   subgradient*, a value computation, never a decision (no
//!   `Indeterminate` here); empty/NaI propagates.
//! - **`min`/`max`**: the value channel is the base scalar's own
//!   `min`/`max` (f64: ties keep `self`, NaN propagates; interval: the
//!   envelope). The derivative follows the chosen argument at `f64` (ties
//!   keep `self`, so the derivative keeps `self`'s);
//!   at `Interval`, when neither argument is strictly separated from the
//!   other the derivative is the **hull of both tangents** (the lattice
//!   reading generalizes: a tie-region's derivative is the hull of both
//!   branches).
//! - **`floor`**: derivative factor 0 — floor is locally
//!   constant. At `f64` the factor is 0 *including at integers*
//!   (branch-consistency: the program as evaluated sits on a plateau;
//!   floor is right-continuous, so the plateau at an integer `k` is
//!   `[k, k+1)`'s), with NaN propagating. At `Interval`: `[0, 0]` when
//!   the value enclosure certainly spans no integer step, and the honest
//!   jump enclosure `[0, +∞]` when it may (floor is nondecreasing, so
//!   difference quotients are ≥ 0 but unbounded across a jump — the
//!   step-function analogue of `abs`'s straddle hull; `[0, 0]` there
//!   would falsify the mean-value enclosure).
//! - **`copysign`**: `d copysign(x, s) = σ(s)·abs′(x)·dx`,
//!   with σ the transferred sign and `abs′` the `abs` convention above;
//!   the `s` tangent is **discarded** (σ is locally constant in `s` — the
//!   same locally-the-chosen-branch discard as `min`'s unchosen
//!   argument). At `Interval` a `sign` enclosure straddling zero poisons
//!   the tangent to the entire line: the sign flip is a jump of `2|x|`
//!   over zero width, so no finite enclosure is honest.
//!
//! # Derivatives never branch (the Q1 residue, resolved)
//!
//! [`Decide`] for `Dual<T>` classifies the **value part only**; the
//! derivative never influences a branch. Rationale: derivatives are
//! *tangent-space* data — the linearization of the map at a point — while
//! topology is decided in the *base space*, on values. A huge or even
//! poisoned derivative at a cleanly-classifiable value means the
//! *sensitivity* is bad news (M6's stackup machinery will surface it),
//! not that the point is somewhere else. Delegation settles Q1's
//! "comparison/signum semantics of `Dual<Interval>`" with no new design:
//! `Dual<f64>` inherits `f64`'s total-with-escalation semantics and
//! `Dual<Interval>` inherits the enclosure semantics, an open sign ⇒
//! subdivision included. Consistently with [`Real`], there is no `signum`.
//!
//! # [`crate::Bounds`] yes, [`crate::CertifiedEnclosure`] no
//!
//! A dual **carries a bracket** and **never certifies** (DUAL-DESIGN DL1:
//! "A Dual never certifies — permanently"); the two are separable
//! because bracketing and certifying are two traits.
//! [`crate::Bounds`] is implemented and is the **value channel's** bracket
//! with the tangent discarded; [`crate::CertifiedEnclosure`] is not. **The
//! argument for both halves lives at the `impl Bounds for Dual` below, not
//! here** — one home, so there is one text to keep in step.
//!
//! Reading the derivative channel is still a **driver/harvest** activity
//! through the public fields, at the same restricted scope as
//! [`crate::Bounds`] itself (L7). `Bounds` offers no route to it: `lo()`
//! and `hi()` never see a tangent.
//!
//! The refusing half is pinned as a **compiler fact**, here rather than at
//! the impl because there is no impl to hang it on — it goes red the day
//! someone writes the certification impl, rather than the day something
//! certifies wrongly:
//!
//! ```
//! fn brackets<T: geom_core::Bounds>(_t: T) {}
//! brackets(geom_core::Dual64::constant(1.0));
//! brackets(geom_core::Dual::<f64, geom_core::Slots<f64, 4>>::still(1.0));
//! ```
//!
//! ```compile_fail,E0277
//! fn certifies<T: geom_core::CertifiedEnclosure>(_t: T) {}
//! certifies(geom_core::Dual64::constant(1.0));
//! ```
//!
//! At every compiled count of slots too:
//!
//! ```compile_fail,E0277
//! fn certifies<T: geom_core::CertifiedEnclosure>(_t: T) {}
//! certifies(geom_core::Dual::<f64, geom_core::Slots<f64, 4>>::still(1.0));
//! ```
//!
//! # Slots: one number carries a compiled count of derivatives
//!
//! The tangent is the type parameter `D` ([`Tangent`]): a number carries
//! one derivative per slot, each with respect to the parameter its
//! evaluation seeded in that slot, in a count fixed when the kernel is
//! compiled (DUAL-DESIGN DL1). The admitted tangents, one sentence each:
//!
//! - **`D = T`, one slot** — the default, so [`Dual64`] and
//!   [`DualInterval`] are `Dual<f64, f64>` and `Dual<Interval, Interval>`:
//!   the derivative is a `T`.
//! - **`D = Slots<T, K>`, K slots** — for each `K` in the compiled set
//!   ([`CompiledSlotCount`]): the derivatives are `K` numbers of the value's own
//!   scalar.
//!
//! Nothing else is a dual: a `Slots` of zero or one slot is not in the
//! compiled set (one slot is `D = T`), a tangent of another scalar
//! family than its value has no [`Tangent`] impl, and a dual over
//! anything but `f64` or [`Interval`] has no tangent at all (every
//! [`Tangent`] impl is over a [`KinkJacobian`] scalar, which only the
//! kernel's base scalars are). Each sentence, as the compiler holds
//! it:
//!
//! ```
//! use geom_core::{Dual, Interval, Slots};
//! fn real<T: geom_core::Real>() {}
//! real::<Dual<f64>>();
//! real::<Dual<Interval>>();
//! real::<Dual<f64, Slots<f64, 4>>>();
//! real::<Dual<Interval, Slots<Interval, 8>>>();
//! ```
//!
//! ```compile_fail,E0277
//! fn real<T: geom_core::Real>() {}
//! real::<geom_core::Dual<f64, geom_core::Slots<f64, 1>>>();
//! ```
//!
//! ```compile_fail,E0277
//! fn real<T: geom_core::Real>() {}
//! real::<geom_core::Dual<f64, geom_core::Slots<f64, 0>>>();
//! ```
//!
//! ```compile_fail,E0277
//! fn real<T: geom_core::Real>() {}
//! real::<geom_core::Dual<f64, geom_core::Slots<f64, 2>>>();
//! ```
//!
//! ```compile_fail,E0277
//! fn real<T: geom_core::Real>() {}
//! real::<geom_core::Dual<f64, geom_core::Interval>>();
//! ```
//!
//! ```compile_fail,E0277
//! fn real<T: geom_core::Real>() {}
//! real::<geom_core::Dual<geom_core::Dual64>>();
//! ```
//!
//! A dual over anything but a base scalar is not a dual at all: it has no
//! tangent, so no constructor and no arithmetic either.
//!
//! ```compile_fail,E0599
//! let _ = geom_core::Dual::<geom_core::Dual64>::still(geom_core::Dual64::constant(1.0));
//! ```
//!
//! ```compile_fail,E0599
//! use geom_core::{Dual, Real, Slots, Sym};
//! let _ = Dual::<Sym<f64>, Slots<Sym<f64>, 8>>::still(Sym::from_f64(1.0));
//! ```
//!
//! Every derivative formula below is written once, over [`Tangent`]:
//! value-side factors are computed once, and each slot runs the same
//! per-slot expression, so through every operation here slot `i` of a
//! K-slot evaluation is bit for bit the one-slot evaluation seeded on
//! slot `i`'s parameter. A kink **chooses once, on the value** ([`Kink`],
//! [`Scale`]) and every slot follows that choice. A caller that DECIDES
//! on a tangent breaks the claim for the build, and one site reads the
//! tangent into a selection: [`crate::spline::SpanLocate::plain_constant`]
//! here, whose readers pick a basis or a branch (`Weights::constant`,
//! `topo`'s `link` and `region`,
//! `geom-brep`'s `pcurve_cache`; NURBS's
//! `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent`).
//! The sweep for a second read every production read of a dual's tangent
//! (`.deriv`, `Tangent::each` and `slot`) and every method of a dual's
//! impls returning a `bool`, an option or a decision; the memo key is the
//! only other reader, and it is a key, not a selection. It cannot see a
//! tangent that reached a `T` through arithmetic and was then decided on:
//! that is a value, decided by value (DL5.3).

use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::predicate::{Against, Decide, OpenSign, SettledSign};
use crate::real::{Bounds, Real};
use crate::tolerance::Tol;

use crate::interval::Interval;

/// A forward-mode dual number over the base scalar `T`: a value and the
/// derivatives of that value, one per slot of the tangent `D` (the
/// [module docs](self) list the admitted tangents).
///
/// Implements [`Real`] for the kernel's base scalars (`f64` and
/// [`Interval`]), so any evaluation code generic over [`Real`]
/// differentiates itself when instantiated here. See the
/// [module docs](self) for the value-channel contract, the kink
/// conventions, and the decide-by-value rule.
///
/// The fields are **public**: every `(value, deriv)` pair is a valid dual
/// — there is no invariant for privacy to protect, and accessors would be
/// pure ceremony. Reading the channels is a **driver/harvest** activity
/// (seed parameters in slots with [`Dual::seeded`], evaluate, read each
/// slot out — an evaluation reads by parameter, through its seeding),
/// the same restricted scope as [`crate::real::Bounds`] under the L7 style
/// rule — generic evaluation code cannot name these fields anyway (it sees
/// an opaque `T: Real`), so public fields open no door in the
/// evaluation-code discipline.
#[derive(Debug, Clone, Copy)]
pub struct Dual<T, D = T> {
    /// The value channel — bit-identical to the plain-`T` computation of
    /// the same recipe (the module-level contract).
    pub value: T,
    /// The derivative channel — per slot, d(value)/d(the parameter the
    /// evaluation seeded in that slot).
    pub deriv: D,
}

impl<T: Real, D: Tangent<T>> Dual<T, D> {
    /// A dual from explicit channels (struct-literal shorthand).
    pub fn new(value: T, deriv: D) -> Self {
        Self { value, deriv }
    }

    /// `value` with derivative zero in every slot: an input no seeded
    /// parameter moves.
    pub fn still(value: T) -> Self {
        Self {
            value,
            deriv: D::splat(T::zero()),
        }
    }

    /// `value` seeded in `slot`: derivative one there and zero in every
    /// other slot, or `None` past the tangent's count.
    pub fn seeded(value: T, slot: TangentSlot) -> Option<Self> {
        Some(Self {
            value,
            deriv: D::unit(slot)?,
        })
    }

    /// The derivative in `slot`, or `None` past the tangent's count.
    pub fn slot(&self, slot: TangentSlot) -> Option<T> {
        self.deriv.slot(slot)
    }
}

/// One-slot spellings of [`Dual::still`] and [`Dual::seeded`]: a path
/// such as `Dual::still` cannot infer the tangent from `Dual`'s default,
/// so `.map(Dual64::constant)` and kin name the one slot here.
// The base scalars are crate-private by design (`KinkJacobian` seals
// them); the bound only names which `T` these one-slot spellings exist at.
#[allow(private_bounds)]
impl<T: KinkJacobian> Dual<T> {
    /// A one-slot constant: `value` with derivative zero (an input the
    /// derivative is *not* taken with respect to).
    pub fn constant(value: T) -> Self {
        Self::still(value)
    }

    /// The one-slot differentiation seed: `value` with derivative one.
    /// Evaluating `f` at `Dual::variable(x)` yields `f(x)` paired with
    /// `f'(x)`.
    pub fn variable(value: T) -> Self {
        Self {
            value,
            deriv: T::one(),
        }
    }
}

/// A slot of a dual's tangent: which of its derivatives. An evaluation
/// states the parameter each slot carries; a slot means nothing without
/// that statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TangentSlot(pub usize);

mod sealed {
    pub trait Sealed<T> {}
    pub trait SealedCount {}
}

/// **A dual's tangent: the derivatives one number carries** — sealed;
/// its impls are the admitted tangents (the [module docs](self)). A
/// formula is written once over it: [`Tangent::map`] and
/// [`Tangent::zip`] run the same per-slot expression on every slot, in
/// slot order.
pub trait Tangent<T>: sealed::Sealed<T> + Copy + core::fmt::Debug + Send + Sync + 'static {
    /// How many slots: fixed when the kernel is compiled.
    const SLOTS: usize;

    /// `x` in every slot.
    fn splat(x: T) -> Self;

    /// One in `slot` and zero in every other, or `None` past the count.
    fn unit(slot: TangentSlot) -> Option<Self>;

    /// The derivative in `slot`, or `None` past the count.
    fn slot(&self, slot: TangentSlot) -> Option<T>;

    /// `f` of every slot.
    fn map(self, f: impl FnMut(T) -> T) -> Self;

    /// `f` of every pair of like slots.
    fn zip(self, other: Self, f: impl FnMut(T, T) -> T) -> Self;

    /// Every slot, in slot order.
    fn each(&self, f: impl FnMut(&T));
}

impl<T: KinkJacobian> sealed::Sealed<T> for T {}

/// One slot: the derivative is a `T`.
impl<T: KinkJacobian> Tangent<T> for T {
    // work-bound: unspendable — no loop: how many tangents a number carries
    const SLOTS: usize = 1;

    fn splat(x: T) -> Self {
        x
    }

    fn unit(slot: TangentSlot) -> Option<Self> {
        (slot.0 == 0).then(T::one)
    }

    fn slot(&self, slot: TangentSlot) -> Option<T> {
        (slot.0 == 0).then_some(*self)
    }

    fn map(self, mut f: impl FnMut(T) -> T) -> Self {
        f(self)
    }

    fn zip(self, other: Self, mut f: impl FnMut(T, T) -> T) -> Self {
        f(self, other)
    }

    fn each(&self, mut f: impl FnMut(&T)) {
        f(self);
    }
}

/// `K` derivatives, slot `i` at index `i`.
#[derive(Debug, Clone, Copy)]
pub struct Slots<T, const K: usize>([T; K]);

/// A count of slots the kernel compiles: `SlotCount<K>: CompiledSlotCount` for each
/// `K` in the set, and for no other.
pub struct SlotCount<const K: usize>;

/// The compiled counts of a [`Slots`] tangent (sealed; one slot is
/// `D = T`, not a `Slots`).
pub trait CompiledSlotCount: sealed::SealedCount {}

// The counts are chosen by build time over the Band-4 corpus's
// documents with parameters: four slots cost about 1.3× and eight about
// 1.7× a one-slot build (two cost 1.16×, no saving over four). The figure
// is re-measured by `editor-core`'s ignored `dual_slots::timing`, run by
// hand when a count is reconsidered; nothing gates on it, as a timing is
// box-dependent.
impl sealed::SealedCount for SlotCount<4> {}
impl CompiledSlotCount for SlotCount<4> {}
impl sealed::SealedCount for SlotCount<8> {}
impl CompiledSlotCount for SlotCount<8> {}

impl<T: KinkJacobian, const K: usize> sealed::Sealed<T> for Slots<T, K> where
    SlotCount<K>: CompiledSlotCount
{
}

impl<T: KinkJacobian, const K: usize> Tangent<T> for Slots<T, K>
where
    SlotCount<K>: CompiledSlotCount,
{
    // work-bound: unspendable — no loop: how many tangents a number carries
    const SLOTS: usize = K;

    fn splat(x: T) -> Self {
        Self([x; K])
    }

    fn unit(slot: TangentSlot) -> Option<Self> {
        let mut s = [T::zero(); K];
        *s.get_mut(slot.0)? = T::one();
        Some(Self(s))
    }

    fn slot(&self, slot: TangentSlot) -> Option<T> {
        self.0.get(slot.0).copied()
    }

    fn map(self, f: impl FnMut(T) -> T) -> Self {
        Self(self.0.map(f))
    }

    fn zip(self, other: Self, mut f: impl FnMut(T, T) -> T) -> Self {
        Self(core::array::from_fn(|i| f(self.0[i], other.0[i])))
    }

    fn each(&self, f: impl FnMut(&T)) {
        self.0.iter().for_each(f);
    }
}

/// A two-argument kink's decision, made once on the value channel and
/// applied to every slot of the tangent ([`Kink::apply`]): which
/// argument's tangent the result keeps, each slot settled by the
/// decision's `T::Settle` (`Interval`'s decoration cap, nothing at
/// `f64`); the hull of both, where the scalar has a tie region
/// (`T::Tie`, uninhabited at `f64`, whose comparisons are total); or
/// one value in every slot (poison).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kink<T: KinkJacobian> {
    /// This value in every slot.
    Every(T),
    /// The first argument's tangent.
    First(T::Settle),
    /// The second argument's tangent.
    Second(T::Settle),
    /// The hull of both arguments' tangents, slot by slot.
    Hull(T::Tie),
}

impl<T: KinkJacobian> Kink<T> {
    /// The decision applied to every slot of `first` and `second`.
    pub(crate) fn apply<D: Tangent<T>>(self, first: D, second: D) -> D {
        match self {
            Self::Every(x) => D::splat(x),
            Self::First(s) => first.map(|a| a.settle(s)),
            Self::Second(s) => second.map(|b| b.settle(s)),
            Self::Hull(tie) => first.zip(second, |a, b| a.tangent_hull(b, tie)),
        }
    }
}

/// A one-argument kink's decision (`copysign`'s), made once on the
/// values and applied to every slot of the one tangent it reads
/// ([`Scale::apply`]): the tangent times `factor`, negated when
/// `negate`, each slot settled; or one value in every slot (poison; an
/// unbounded jump).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Scale<T: KinkJacobian> {
    /// This value in every slot.
    Every(T),
    /// The tangent times `factor`, negated when `negate`.
    By {
        factor: T,
        negate: bool,
        settle: T::Settle,
    },
}

impl<T: KinkJacobian> Scale<T> {
    /// The decision applied to every slot of `tangent`.
    pub(crate) fn apply<D: Tangent<T>>(self, tangent: D) -> D {
        match self {
            Self::Every(x) => D::splat(x),
            Self::By {
                factor,
                negate,
                settle,
            } => tangent.map(|a| {
                let t = factor * a;
                if negate { -t } else { t }.settle(settle)
            }),
        }
    }
}

/// The non-smooth selectors [`Dual`]'s chain rules need from their base
/// scalar — a **sealed, crate-private helper trait** (written with
/// [`Real`] as its supertrait) implemented for `f64` here and for
/// [`Interval`] in `crate::interval`. It answers each kink on the
/// VALUES alone: a factor (`abs`, `floor`, `powi(0)`) or a [`Kink`]
/// decision (`min`, `max`, `copysign`, the select), which the dual
/// applies to every slot of the tangent.
///
/// [`Real`] deliberately has no comparisons, and `d|x|/dx` or "whose
/// tangent does `min` keep" are order decisions *by nature* — not
/// expressible in [`Real`] ops, by design. Raw comparisons are allowed
/// *inside scalar implementations* (established at `f64`'s
/// [`Real::min`]); this trait is where that allowance lives for duals:
/// each base scalar answers the kink questions in its own honest way
/// (selection at `f64`, subgradient hulls at `Interval` — the module-doc
/// conventions), and the generic chain rules consume the answers without
/// ever branching themselves.
///
/// `pub(crate)` seals it: downstream code cannot implement it, so a dual
/// is a [`Real`] only over the kernel's own base scalars, never over a
/// dual.
pub(crate) trait KinkJacobian: crate::Decide<Value = Self> {
    /// The Jacobian factor of `abs` at `self`: the value the tangent gets
    /// multiplied by, `d|x|/dx` evaluated (or enclosed) at the value.
    /// Conventions per scalar are in the [module docs](self): `f64` gives
    /// `±1` (`+1` at both signed zeros) with NaN propagating; `Interval`
    /// gives `[1, 1]` / `[−1, −1]` / the straddle hull `[−1, 1]` with
    /// empty/NaI propagating.
    fn abs_sign_factor(self) -> Self;

    /// What a slot is settled by after a kink decision: the decision's
    /// trustworthiness, applied to each slot it touches ([`Kink`]).
    /// `Interval`: the decoration that caps it. `f64`: nothing.
    type Settle: Copy + core::fmt::Debug;

    /// `self`, a slot a kink decided, settled by `settle`.
    fn settle(self, settle: Self::Settle) -> Self;

    /// What a tie region's decision carries ([`Kink::Hull`]):
    /// `Interval`'s decoration cap; uninhabited at `f64`, which decides
    /// every comparison and so has no tie region to hull.
    type Tie: Copy + core::fmt::Debug;

    /// One slot's tie-region tangent: the hull of the two branches'
    /// tangents, settled by `tie`.
    fn tangent_hull(self, other: Self, tie: Self::Tie) -> Self;

    /// The decision for the tangent of `min(self, other)`, on the two
    /// values alone. `f64`: NaN in either value poisons (mirroring
    /// [`Real::min`]'s value channel); otherwise the tangent follows the
    /// chosen argument, ties keep `self` — the unchosen argument's tangent
    /// is discarded entirely (poison included: `min` is locally the chosen
    /// branch, and the loud channel for the unchosen branch's troubles is
    /// its own value). `Interval`: strict separation selects, anything
    /// else hulls both tangents; empty/NaI values poison.
    fn min_kink(self, other: Self) -> Kink<Self>;

    /// The decision for the tangent of `max(self, other)` —
    /// [`KinkJacobian::min_kink`] mirrored (ties still keep `self`).
    fn max_kink(self, other: Self) -> Kink<Self>;

    /// The Jacobian factor of `floor` at `self`: 0 on plateaus, per the
    /// module-doc conventions. `f64` gives 0 everywhere (including at
    /// integers — branch-consistency with the right-continuous plateau)
    /// with NaN propagating; `Interval` gives `[0, 0]` when the value
    /// enclosure certainly spans no integer step and the honest jump
    /// enclosure `[0, +∞]` when it may, with empty/NaI propagating.
    fn floor_jacobian_factor(self) -> Self;

    /// The tangent factor of `powi(·, 0)` at `self`: the **exactly
    /// zero** derivative of the constant-one function, *tainted by the
    /// value's poison* — `0` (or `[0, 0]`) for every describable value
    /// (±∞ included: the function is constant there too), with `f64`
    /// NaN propagating and `Interval` empty/NaI propagating and the
    /// zero's decoration capped by the value's. This is what keeps
    /// `powi(0)` from laundering a poisoned value channel into a
    /// fresh, cleanly-classifying zero tangent (#126, option (a)).
    fn powi_zero_deriv_factor(self) -> Self;

    /// The decision for the tangent of `copysign(self, sign)`:
    /// `σ(sign)·abs′(self)` times `self`'s tangent, per the module-doc
    /// conventions ([`Scale::By`]). The `sign` argument's own tangent
    /// is discarded — σ is locally constant in `sign` (the same discard
    /// rule as `min`'s unchosen branch). `f64`: either value NaN poisons;
    /// otherwise the signed `abs` factor scales. `Interval`: a `sign`
    /// enclosure straddling zero yields the entire line (the jump has
    /// unbounded slope); a sign-definite enclosure scales by
    /// `±abs_sign_factor(self)`, with the result's decoration capped by
    /// the deciding values'.
    fn copysign_kink(self, sign: Self) -> Scale<Self>;

    /// The decision for the tangent of `select_le_zero(self, ·, ·)`: the
    /// tangent of the arm the value channel reads ([`Kink::First`] is
    /// `when_le`). `self` is the DECISION value and its own tangent is
    /// discarded — the selection is locally constant in it (the same
    /// discard rule as `min`'s unchosen branch, and as `copysign`'s
    /// `sign`). `f64`: a NaN decision poisons; otherwise `self <= 0`
    /// picks `when_le`. `Interval`: a decided enclosure picks that arm
    /// with the decoration capped by the deciding value's; an undecided
    /// one hulls both tangents, decorated ≤ `Def` — the value channel
    /// hulls both branches there, so the tangent is the subgradient set
    /// of the same tie region ([`KinkJacobian::min_kink`]'s convention,
    /// not `copysign_kink`'s entire line: the jump the door carries is in
    /// the CANDIDATES, whose difference is enclosed, not in a factor of
    /// unbounded slope).
    fn select_le_zero_kink(self) -> Kink<Self>;

    /// `self`, a slot of a number that holds only while a gap stays zero,
    /// where the gap's own slot `gap` is exactly zero, and poison anywhere
    /// else ([`Decide::slope_resting_on`]). `f64`: either signed zero is
    /// still, and NaN is not. `Interval`: the point enclosure of zero is
    /// still, with its decoration trusted; one that merely holds zero is
    /// not.
    fn known_while_still(self, gap: Self) -> Self;

    /// This slot where it is known, and exactly zero where it is not
    /// ([`Decide::still_where_unknown`]). `f64`: a slope that is not finite
    /// is unknown. `Interval`: every slot as it is, since it encloses the
    /// rate.
    fn known_or_still(self) -> Self;

    /// Whether a slot of this scalar encloses its rate. One that does not
    /// carries a rule's own rate, which has no part for what the rule
    /// leaves out.
    const ENCLOSES: bool;

    /// What a remainder's rate takes, either way, from a number whose own
    /// slot is `moves` where the remainder's rate in it is `|slope|` at
    /// most, or is not bounded ([`crate::RestsOn`]). `f64`: nothing.
    /// `Interval`: `±slope·moves`, and the entire line for no bound, but
    /// exactly nothing for a number that stands still.
    fn swing(slope: Option<Self>, moves: Self) -> Self;
}

/// `f64` kink selectors: IEEE comparisons, exact and deterministic (D9).
/// Raw comparison is allowed inside scalar implementations (Q1) — this is
/// the duals' single home for it at `f64`.
impl KinkJacobian for f64 {
    /// `+1` for `self ≥ 0` — including both signed zeros: the sign of a
    /// floating-point zero is a representation artifact (`-0.0 >= 0.0` is
    /// true in IEEE 754, so both zeros take the `+1` arm), and `+1` is the
    /// fixed subgradient pick matching `abs'(0⁺)`. `−1` for `self < 0`;
    /// NaN propagates.
    fn abs_sign_factor(self) -> Self {
        if self.is_nan() {
            f64::NAN
        } else if self >= 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    fn known_while_still(self, gap: Self) -> Self {
        if gap == 0.0 { self } else { f64::NAN }
    }

    fn known_or_still(self) -> Self {
        if self.is_finite() { self } else { 0.0 }
    }

    const ENCLOSES: bool = false;

    fn swing(_: Option<Self>, _: Self) -> Self {
        0.0
    }

    type Settle = ();

    fn settle(self, (): ()) -> Self {
        self
    }

    type Tie = core::convert::Infallible;

    fn tangent_hull(self, _other: Self, tie: core::convert::Infallible) -> Self {
        match tie {}
    }

    /// Selection mirroring `f64`'s [`Real::min`] exactly: either value NaN
    /// ⇒ NaN; `self ≤ other` keeps `self`'s tangent (ties keep `self`),
    /// else `other`'s.
    fn min_kink(self, other: Self) -> Kink<Self> {
        if self.is_nan() || other.is_nan() {
            Kink::Every(f64::NAN)
        } else if self <= other {
            Kink::First(())
        } else {
            Kink::Second(())
        }
    }

    /// Selection mirroring `f64`'s [`Real::max`] exactly: either value NaN
    /// ⇒ NaN; `self ≥ other` keeps `self`'s tangent (ties keep `self`),
    /// else `other`'s.
    fn max_kink(self, other: Self) -> Kink<Self> {
        if self.is_nan() || other.is_nan() {
            Kink::Every(f64::NAN)
        } else if self >= other {
            Kink::First(())
        } else {
            Kink::Second(())
        }
    }

    /// 0 everywhere — floor is locally constant, and at an integer the
    /// program as evaluated sits on the right-continuous plateau
    /// (branch-consistency, module docs). NaN propagates.
    fn floor_jacobian_factor(self) -> Self {
        if self.is_nan() { f64::NAN } else { 0.0 }
    }

    /// 0 everywhere the value is describable (`x⁰` is the constant 1,
    /// ±∞ included); NaN propagates (trait docs — the #126 fix).
    fn powi_zero_deriv_factor(self) -> Self {
        if self.is_nan() { f64::NAN } else { 0.0 }
    }

    /// `σ(sign)·abs′(self)`, the factor of every slot, associations fixed
    /// as written: the transferred sign σ = `copysign(1, sign)` (a bit
    /// read — locally constant, including at `sign = ±0`), times the
    /// `abs` factor (the `+1`-at-zero convention); each slot is that
    /// factor times its tangent. Either value NaN ⇒ NaN; a NaN tangent
    /// rides through the multiplication.
    fn copysign_kink(self, sign: Self) -> Scale<Self> {
        if self.is_nan() || sign.is_nan() {
            Scale::Every(f64::NAN)
        } else {
            Scale::By {
                factor: f64::copysign(1.0, sign) * self.abs_sign_factor(),
                negate: false,
                settle: (),
            }
        }
    }

    /// Selection mirroring `f64`'s [`Real::select_le_zero`] exactly: a
    /// NaN decision ⇒ NaN; `self <= 0.0` keeps `when_le` (both signed
    /// zeros take that arm), else `when_gt`.
    fn select_le_zero_kink(self) -> Kink<Self> {
        if self.is_nan() {
            Kink::Every(f64::NAN)
        } else if self <= 0.0 {
            Kink::First(())
        } else {
            Kink::Second(())
        }
    }
}

impl<T: Real, D: Tangent<T>> Add for Dual<T, D> {
    type Output = Self;

    /// `(a + b, a' + b')`.
    fn add(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            deriv: self.deriv.zip(rhs.deriv, |a, b| a + b),
        }
    }
}

impl<T: Real, D: Tangent<T>> Sub for Dual<T, D> {
    type Output = Self;

    /// `(a − b, a' − b')`.
    fn sub(self, rhs: Self) -> Self {
        Self {
            value: self.value - rhs.value,
            deriv: self.deriv.zip(rhs.deriv, |a, b| a - b),
        }
    }
}

// The product/quotient rules necessarily mix operators inside `Mul`/`Div`
// bodies — the textbook dual-number false positive for this lint.
#[allow(clippy::suspicious_arithmetic_impl)]
impl<T: Real, D: Tangent<T>> Mul for Dual<T, D> {
    type Output = Self;

    /// Product rule, association fixed as `a'·b + a·b'` (left factor's
    /// tangent first; each product left-associated) — deterministic per
    /// D9.
    fn mul(self, rhs: Self) -> Self {
        Self {
            value: self.value * rhs.value,
            deriv: self
                .deriv
                .zip(rhs.deriv, |a, b| a * rhs.value + self.value * b),
        }
    }
}

#[allow(clippy::suspicious_arithmetic_impl)]
impl<T: Real, D: Tangent<T>> Div for Dual<T, D> {
    type Output = Self;

    /// Quotient rule, association fixed as `(a'·b − a·b') / b.powi(2)` —
    /// the classic form, numerator fully evaluated before the single
    /// division. The denominator square is `powi(2)`, not `b·b`: at `f64`
    /// the two are one product, while at `Dual<Interval>` it is the
    /// interval backend's tight integer power — squaring a
    /// zero-straddling denominator by dependent multiplication needlessly
    /// loses the `[0, ·]` lower bound (the dependency problem), so the
    /// tight square keeps the enclosure honest. `b = 0` poisons the
    /// derivative channel through the division (±∞/NaN at `f64`, empty at
    /// intervals) exactly as it does the value channel.
    fn div(self, rhs: Self) -> Self {
        let square = rhs.value.powi(2);
        Self {
            value: self.value / rhs.value,
            deriv: self
                .deriv
                .zip(rhs.deriv, |a, b| (a * rhs.value - self.value * b) / square),
        }
    }
}

impl<T: Real, D: Tangent<T>> Neg for Dual<T, D> {
    type Output = Self;

    /// `(−a, −a')`.
    fn neg(self) -> Self {
        Self {
            value: -self.value,
            deriv: self.deriv.map(|a| -a),
        }
    }
}

/// [`Real`] for duals over any sealed base scalar: value channel = the
/// plain-`T` computation (bit-identical, the module-level contract),
/// derivative channel = the chain rule in fixed, documented association
/// orders. Total like every `Real`: out-of-domain inputs poison the value
/// channel via `T`'s own totality policy, and the derivative channel
/// poisons alongside through its arithmetic (division by a poisoned or
/// zero denominator, multiplication by a poisoned factor).
impl<T: KinkJacobian, D: Tangent<T>> Real for Dual<T, D> {
    /// **`T`'s.** The dual's value channel is bit-identical to the
    /// plain-`T` computation of the same recipe (the module-level
    /// contract), so what a comparison here proves is exactly what one
    /// at `T` proves — the same reason [`Real::register_equal`] below
    /// is `T`'s verbatim. The derivative channel is not a witness of
    /// anything and is not consulted.
    const WITNESS: crate::real::Witness = T::WITNESS;

    const NAME: &'static str = "dual";

    /// The base scalar: the value part, bit-identical to the plain-`T`
    /// computation of the same recipe.
    type Value = T;

    fn without_tangent(self) -> T {
        self.value
    }

    /// Projected: a dual is the one scalar that is not its own value
    /// channel, so its view is a copy.
    fn view<F: crate::value_view::OverScalar>(
        x: &F::At<Self>,
    ) -> crate::value_view::ValueView<'_, F::At<T>> {
        crate::value_view::ValueView::Stripped(F::projected::<Self>(x))
    }

    /// **Nothing**: a dual never certifies (DL1), so a dual body
    /// carries no certificate (DL3).
    type Carries<C: Clone + core::fmt::Debug + Send + Sync + 'static> = crate::real::Uncertified;

    /// **Runs nothing** (DL5.3): the half's checks are the base
    /// evaluation's finding, and a dual pass does not make it again.
    /// This is a dual's side of every certify half.
    fn certified<H: crate::CertifyHalf<Self>>(
        _half: H,
    ) -> Result<crate::real::Uncertified, H::Finding> {
        Ok(crate::real::Uncertified)
    }

    /// **No values**: a proposal is admitted by its check, and a dual
    /// runs none.
    type Admits<C: Clone + core::fmt::Debug + Send + Sync + 'static> = crate::real::Unadmitted;

    fn admitted<C: Clone + core::fmt::Debug + Send + Sync + 'static>(
        held: &crate::real::Unadmitted,
    ) -> &C {
        match *held {}
    }

    type Expression = crate::real::NoExpression;

    fn expression(self) -> Option<crate::real::NoExpression> {
        None
    }

    /// A constant embed: `(T::from_f64(x), 0)`. Exact because `T`'s
    /// embedding is; the derivative of a constant is exactly zero.
    fn from_f64(x: f64) -> Self {
        // from_f64: scalar — the Real impl's own embed, forwarding to its value scalar's
        Self::still(T::from_f64(x))
    }

    /// `T`'s computed value, and no dual: nothing says how the number
    /// moves, so there is no tangent to give it.
    fn from_computed(x: f64) -> Self::Value {
        // from_computed: scalar — Dual's impl forwards to its base scalar's
        T::from_computed(x)
    }

    /// `T`'s place with a ZERO tangent: a place is one number for the
    /// whole run, so it moves with nothing.
    fn from_place(x: f64) -> Self {
        Self::still(T::from_place(x))
    }

    /// `T`'s bound with a ZERO tangent: a bound is no function of the
    /// inputs.
    fn from_bound(b: crate::predicate::HeldBound) -> Self {
        Self::still(T::from_bound(b))
    }

    /// The value channel's: a sentence tells no tangent.
    fn told_reading(&self) -> crate::told::Reading {
        self.value.told_reading()
    }

    /// The value channel's: the derivative takes no part (DUAL-DESIGN
    /// DL3).
    fn same_number(self, other: Self) -> bool {
        self.value.same_number(other.value)
    }

    /// `(0, 0)`.
    fn zero() -> Self {
        Self::still(T::zero())
    }

    /// **The witness is the VALUE channel's** — a registered identity
    /// is a claim about the two reals, and the dual's value channel is
    /// bit-identical to the plain-`T` computation of the same recipe
    /// (the module-level contract), so `T`'s own witness is the honest
    /// one. The derivative channel is deliberately not consulted:
    /// equal values with unequal derivatives would be a claim the door
    /// does not make, and refusing on it would refuse registrations
    /// that are true.
    ///
    /// Nothing is recorded — a `Dual` tracks no expression
    /// ([`Real::register_equal`]). Which refusal arm it can answer is
    /// `T`'s: over `f64` it is `Disputed` and never `Contradicted`,
    /// over `Interval` the reverse — which is [`Real::WITNESS`] above,
    /// forwarded from the same `T` for the same reason.
    fn register_equal(self, other: Self, tol: Tol) -> crate::sym::SymRegistration {
        self.value.register_equal(other.value, tol)
    }

    /// `(1, 0)`.
    fn one() -> Self {
        Self::still(T::one())
    }

    /// `(sin(τ/12), 0)`, `T`'s: a constant of the run.
    fn sin_of_a_twelfth() -> Self {
        Self::still(T::sin_of_a_twelfth())
    }

    /// `(π, 0)` — a constant of the run, not a function of the parameter.
    fn pi() -> Self {
        Self::still(T::pi())
    }

    /// `(τ, 0)`.
    fn tau() -> Self {
        Self::still(T::tau())
    }

    /// The value `T`'s ([`Real::difference_dot`]); the derivative the
    /// plain formula's chain rule.
    fn difference_dot(q: [Self; 3], o: [Self; 3], n: [Self; 3]) -> Self {
        let plain = crate::real::plain_difference_dot(q, o, n);
        Self {
            value: T::difference_dot(q.map(|x| x.value), o.map(|x| x.value), n.map(|x| x.value)),
            ..plain
        }
    }

    /// The value `T`'s ([`Real::nearest_rotation`]); the derivative
    /// `m`'s: `m` is a rotation at every value of its inputs, so its
    /// derivative is already tangent to the rotations, and the step owes it
    /// nothing.
    fn nearest_rotation(m: [[Self; 3]; 3]) -> [[Self; 3]; 3] {
        let value = T::nearest_rotation(m.map(|c| c.map(|x| x.value)));
        core::array::from_fn(|c| {
            core::array::from_fn(|r| Self {
                value: value[c][r],
                ..m[c][r]
            })
        })
    }

    /// The value `T`'s ([`Real::nearest_unit`]); the derivative `v`'s,
    /// which is square to a `v` unit at every value of its inputs.
    fn nearest_unit(v: [Self; 3]) -> [Self; 3] {
        let value = T::nearest_unit(v.map(|x| x.value));
        core::array::from_fn(|r| Self {
            value: value[r],
            ..v[r]
        })
    }

    /// The value `T`'s ([`Real::unit_along`]); the derivative the
    /// quotient's own.
    fn unit_along(v: [Self; 3]) -> [Self; 3] {
        let plain = crate::real::plain_unit_along(v);
        let value = T::unit_along(v.map(|x| x.value));
        core::array::from_fn(|r| Self {
            value: value[r],
            ..plain[r]
        })
    }

    /// The value `T`'s ([`Real::cross_of_units`]); the derivative the plain
    /// cross's own.
    fn cross_of_units(u: [Self; 3], v: [Self; 3]) -> [Self; 3] {
        let plain = crate::real::plain_cross(u, v);
        let value = T::cross_of_units(u.map(|x| x.value), v.map(|x| x.value));
        core::array::from_fn(|r| Self {
            value: value[r],
            ..plain[r]
        })
    }

    /// The value `T`'s ([`Real::meet_of_planes`]); the derivative Cramer's
    /// rule's own.
    fn meet_of_planes(normals: [[Self; 3]; 3], sides: [Self; 3]) -> [Self; 3] {
        let plain = crate::real::plain_meet_of_planes(normals, sides);
        let value = T::meet_of_planes(normals.map(|n| n.map(|x| x.value)), sides.map(|x| x.value));
        core::array::from_fn(|r| Self {
            value: value[r],
            ..plain[r]
        })
    }

    /// The value `T`'s ([`Real::axis_foot`]); the derivative the plain
    /// formulas' chain rule.
    fn axis_foot(
        at: [Self; 3],
        by: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        r: Self,
    ) -> crate::AxisFoot<Self> {
        let plain = crate::real::plain_axis_foot(at, by, o, k, r);
        let value = |p: [Self; 3]| p.map(|x| x.value);
        let posed = T::axis_foot(value(at), value(by), value(o), value(k), r.value);
        crate::AxisFoot {
            radial: core::array::from_fn(|i| Self {
                value: posed.radial[i],
                ..plain.radial[i]
            }),
            offset: Self {
                value: posed.offset,
                ..plain.offset
            },
        }
    }

    /// The value `T`'s ([`Real::cone_foot`]); the derivative the plain
    /// formulas' chain rule.
    fn cone_foot(
        at: [Self; 3],
        by: [Self; 3],
        apex: [Self; 3],
        k: [Self; 3],
        slope: Self,
    ) -> crate::ConeFoot<Self> {
        let plain = crate::real::plain_cone_foot(at, by, apex, k, slope);
        let value = |p: [Self; 3]| p.map(|x| x.value);
        let posed = T::cone_foot(value(at), value(by), value(apex), value(k), slope.value);
        let read = |value: T, plain: Self| Self { value, ..plain };
        crate::ConeFoot {
            radial: core::array::from_fn(|i| read(posed.radial[i], plain.radial[i])),
            height: read(posed.height, plain.height),
            offset: read(posed.offset, plain.offset),
        }
    }

    /// `(s, c)` of the value, `T`'s ([`Real::slope_sin_cos`]), with the
    /// angle's derivatives `c³·k'` and `−s·c²·k'`: products, where the
    /// plain formulas' chain rule differences two numbers near one on a
    /// flat cone and keeps no digit of `c³`.
    fn slope_sin_cos(self) -> (Self, Self) {
        let (sin, cos) = self.value.slope_sin_cos();
        let square = cos.powi(2);
        let (up, down) = (square * cos, T::zero() - sin * square);
        (
            Self {
                value: sin,
                deriv: self.deriv.map(|k| up * k),
            },
            Self {
                value: cos,
                deriv: self.deriv.map(|k| down * k),
            },
        )
    }

    /// The value `T`'s ([`Real::sphere_offset`]); the derivative the
    /// plain formula's chain rule.
    fn sphere_offset(at: [Self; 3], o: [Self; 3], r: Self) -> Self {
        let value = |p: [Self; 3]| p.map(|x| x.value);
        Self {
            value: T::sphere_offset(value(at), value(o), r.value),
            ..crate::real::plain_sphere_offset(at, o, r)
        }
    }

    /// The value `T`'s ([`Real::tube_stand`]); the derivative the plain
    /// formula's chain rule.
    fn tube_stand(
        rho: Self,
        at: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        major: Self,
        minor: Self,
    ) -> Self {
        let v = |p: [Self; 3]| p.map(|x| x.value);
        Self {
            value: T::tube_stand(rho.value, v(at), v(o), v(k), major.value, minor.value),
            ..crate::real::plain_tube_stand(rho, at, o, k, major, minor)
        }
    }

    /// The value `T`'s ([`Real::harmonic_belly`]); the derivative the
    /// plain formula's chain rule.
    fn harmonic_belly(curve: crate::StoredHarmonic<Self>, o: [Self; 3], n: [Self; 3]) -> Self {
        let plain = crate::real::plain_harmonic_belly(curve, o, n);
        let value = |p: [Self; 3]| p.map(|x| x.value);
        Self {
            value: T::harmonic_belly(curve.map(|x| x.value), value(o), value(n)),
            ..plain
        }
    }

    /// The value `T`'s ([`Real::quartic_sign_algebra`]); the derivative
    /// the plain formulas' chain rule.
    fn quartic_sign_algebra(p: Self, q_hat: Self, s: Self) -> [Self; 2] {
        let plain = crate::real::plain_quartic_sign_algebra(p, q_hat, s);
        let value = T::quartic_sign_algebra(p.value, q_hat.value, s.value);
        [0, 1].map(|i| Self {
            value: value[i],
            ..plain[i]
        })
    }

    /// The value `T`'s door ([`Real::square_frame`]); the tangent the
    /// plain squaring's derivative. `T`'s door encloses that same
    /// squaring (`linalg::squared_columns`), so the two channels are of
    /// one map. `None` where `T` answers `None`, and the frame is then
    /// squared by the plain formula on both channels.
    fn square_frame(w: [Self; 3], u: [Self; 3]) -> Option<[[Self; 3]; 3]> {
        let value = T::square_frame(w.map(|x| x.value), u.map(|x| x.value))?;
        let plain = crate::linalg::squared_columns(w, u);
        Some(core::array::from_fn(|c| {
            core::array::from_fn(|r| Self {
                value: value[c][r],
                ..plain[c][r]
            })
        }))
    }

    /// `(√a, a' / (r + r))` where `r = √a` — the value-channel root is
    /// computed once and reused; the doubling `r + r` is exact at `f64`
    /// and tight at intervals. At the kink `a = 0` the derivative channel
    /// poisons itself (±∞ or NaN at `f64` via division by zero, empty at
    /// intervals) — the domain-edge kink, consistent with totality; a
    /// negative value poisons both channels through `T::sqrt`'s own
    /// poison.
    fn sqrt(self) -> Self {
        let r = self.value.sqrt();
        let twice = r + r;
        Self {
            value: r,
            deriv: self.deriv.map(|a| a / twice),
        }
    }

    /// `(|a|, sign(a)·a')` with the sign factor from
    /// [`KinkJacobian::abs_sign_factor`] (the module-doc kink convention:
    /// `+1` at zero for `f64`, the hull `[−1, 1]` for a straddling
    /// interval). Association fixed as `factor · a'`.
    fn abs(self) -> Self {
        let factor = self.value.abs_sign_factor();
        Self {
            value: self.value.abs(),
            deriv: self.deriv.map(|a| factor * a),
        }
    }

    /// The VALUE channel decides (D8: tangents never decide anything —
    /// a poisoned derivative with a describable value is a poisoned
    /// *tangent*, not a poisoned number).
    fn is_poison(self) -> bool {
        self.value.is_poison()
    }

    /// The value channel, as for [`Real::is_poison`].
    fn is_bounded(self) -> bool {
        self.value.is_bounded()
    }

    /// `(⌊a⌋, floor′(a)·a′)` with the factor from
    /// [`KinkJacobian::floor_jacobian_factor`] (the module-doc step
    /// convention: 0 on plateaus at `f64`, the jump enclosure `[0, +∞]`
    /// over a step-spanning box at `Interval`). Association fixed as
    /// `factor · a′`. The value channel is `T::floor` verbatim.
    fn floor(self) -> Self {
        let factor = self.value.floor_jacobian_factor();
        Self {
            value: self.value.floor(),
            deriv: self.deriv.map(|a| factor * a),
        }
    }

    /// `(copysign(a, s), σ(s)·abs′(a)·a′)` via
    /// [`KinkJacobian::copysign_kink`] (the module-doc convention: the
    /// `s` tangent is discarded — σ is locally constant in `s`; an
    /// interval `s` straddling zero poisons the tangent to the entire
    /// line). The value channel is `T::copysign` verbatim, poison guard
    /// included.
    fn copysign(self, sign: Self) -> Self {
        Self {
            value: self.value.copysign(sign.value),
            deriv: self.value.copysign_kink(sign.value).apply(self.deriv),
        }
    }

    fn between(lo: Self, hi: Self) -> Self {
        Self {
            value: T::between(lo.value, hi.value),
            deriv: lo.deriv.zip(hi.deriv, T::between),
        }
    }

    /// `(meet_readings(a, b), a')`: the value channel is `T`'s meet, bit for
    /// bit the plain-`T` run's (DUAL-DESIGN's opening), and the tangent is
    /// `first`'s, poisoned where the met value is.
    ///
    /// **The two tangents are not met**, though `second`'s may be the
    /// tighter. At some callers (the cosine arm of `props::closure`'s
    /// `turn_arms`, the two belly readings) the readings are one real only
    /// for a unit axis or a rotation's frame, so off that constraint their
    /// derivatives need not agree. `first`'s is the derivative of what
    /// `first` computes.
    ///
    /// `second` is built only where `T` meets.
    fn meet_readings(first: Self, second: impl FnOnce() -> Self) -> Self {
        let value = T::meet_readings(first.value, || second().value);
        // The factor is zero, or poison where `value` is; subtracted, so a
        // tangent of `-0.0` keeps its sign.
        let taint = value.powi_zero_deriv_factor();
        Self {
            value,
            deriv: first.deriv.map(|a| a - taint),
        }
    }

    /// `(select_le_zero(d, a, b), select_le_zero_kink(d) applied to (a', b'))` —
    /// the value channel is `T::select_le_zero` verbatim, poison rule
    /// included, and the tangent is the read arm's via
    /// [`KinkJacobian::select_le_zero_kink`]. The DECISION's own
    /// tangent is discarded (it is locally constant in it), and where
    /// the value channel hulls both candidates the tangent hulls both
    /// tangents.
    fn select_le_zero(self, when_le: Self, when_gt: Self) -> Self {
        Self {
            value: self.value.select_le_zero(when_le.value, when_gt.value),
            deriv: self
                .value
                .select_le_zero_kink()
                .apply(when_le.deriv, when_gt.deriv),
        }
    }

    /// `(aⁿ, n·aⁿ⁻¹·a')` — the value channel is `T::powi` verbatim, so it
    /// inherits `T`'s poison contract *exactly*: `f64`'s NaN-at-`n = 0`
    /// guard and the interval scalar's tight, decoration-preserving power
    /// come along for free (the module-level value-channel contract).
    ///
    /// Derivative: `n = 0` yields the **exactly zero** tangent of the
    /// constant-one function, but *not* a fresh constant: the zero is
    /// `KinkJacobian::powi_zero_deriv_factor(a) · a'` — exactly 0
    /// whenever the value is describable (±∞ included; forcing `0·a⁻¹`
    /// instead would manufacture NaN at `a = 0`, where `a⁰ = 1` has
    /// honest derivative 0), while a poisoned VALUE channel poisons the
    /// tangent too (#126 option (a): poison-in-poison-out per channel
    /// pair — a fresh clean zero would launder a NaI/`Trv`/NaN input
    /// into a classifiable derivative) and a poisoned tangent rides
    /// through the multiplication as in `floor`. Otherwise
    /// `n·aⁿ⁻¹·a'`, association fixed as `(n · aⁿ⁻¹) · a'` with the power
    /// from `T::powi(n − 1)` — except at the one unrepresentable exponent
    /// `n = i32::MIN`, where `aⁿ⁻¹` is computed as `aⁿ / a` (reusing the
    /// value channel; documented association for that single edge, which
    /// no session-boxed model can reach with a finite result anyway).
    fn powi(self, n: i32) -> Self {
        let value = self.value.powi(n);
        let factor = if n == 0 {
            self.value.powi_zero_deriv_factor()
        } else {
            let power = if n == i32::MIN {
                value / self.value
            } else {
                self.value.powi(n - 1)
            };
            T::integer(n) * power
        };
        Self {
            value,
            deriv: self.deriv.map(|a| factor * a),
        }
    }

    /// The pair-primitive payoff: **one** `sin_cos` of the value serves
    /// all four channels — `sin` is `(s, c·a')` and `cos` is
    /// `(c, −(s·a'))`. Associations fixed as `c · a'` and the negation of
    /// `s · a'` (negation is exact at both base scalars, so the placement
    /// is a documented convention, not a rounding choice). The value pair
    /// is `T::sin_cos` verbatim; since [`Real`] requires any overridden
    /// `T::sin`/`T::cos` to be bit-identical to the pair's projections,
    /// the value-channel contract holds against those too.
    fn sin_cos(self) -> (Self, Self) {
        let (s, c) = self.value.sin_cos();
        (
            Self {
                value: s,
                deriv: self.deriv.map(|a| c * a),
            },
            Self {
                value: c,
                deriv: self.deriv.map(|a| -(s * a)),
            },
        )
    }

    /// The bound's value through `T`'s door, and in each slot every
    /// number's own tangent there times its slope, either way
    /// ([`KinkJacobian::swing`]): nothing where none of them moves.
    fn left_out(self, rests: impl FnOnce() -> crate::RestsOn<Self>) -> Self {
        let still = self.deriv.map(|_| T::zero());
        if !T::ENCLOSES {
            return Self {
                value: self.value.left_out(|| rests().map(|x| x.value)),
                deriv: still,
            };
        }
        let rests = rests();
        let deriv = rests.each().fold(still, |sum, (slope, x)| {
            let slope = slope.map(|s| s.value);
            sum.zip(x.deriv, |sum, moves| sum + T::swing(slope, moves))
        });
        Self {
            value: self.value.left_out(|| rests.map(|x| x.value)),
            deriv,
        }
    }

    /// `(a − sin a, 2·sin²(a/2)·a')`: the value is `T`'s door verbatim,
    /// and the derivative `1 − cos a` is read as the half-angle square,
    /// which cancels nowhere.
    fn less_sin(self) -> Self {
        let factor = self.value.scale_pow2(0.5).sin().powi(2).scale_pow2(2.0);
        Self {
            value: self.value.less_sin(),
            deriv: self.deriv.map(|a| factor * a),
        }
    }

    /// `(tan a, (1 + t.powi(2))·a')` where `t` is the value-channel
    /// tangent — the `1 + tan²` form of `sec²` reuses the already-computed
    /// value instead of spending a second transcendental on `cos²`.
    /// Association fixed as `(1 + t.powi(2)) · a'`. The square is `powi(2)`,
    /// not `t·t`: one product at `f64`, but the tight `pown` at
    /// `Dual<Interval>`, where a zero-straddling tangent enclosure would
    /// otherwise lose its `[0, ·]` floor under dependent multiplication
    /// (the dependency problem). Near a pole the derivative grows with
    /// `t²`, honestly.
    fn tan(self) -> Self {
        let t = self.value.tan();
        let factor = T::one() + t.powi(2);
        Self {
            value: t,
            deriv: self.deriv.map(|a| factor * a),
        }
    }

    /// `(asin a, a' / √(1 − a.powi(2)))`, association fixed as written. The
    /// square is `powi(2)`, not `a·a`: one product at `f64`, but the tight
    /// `pown` at `Dual<Interval>`, where a zero-straddling value enclosure
    /// squared by dependent multiplication would lose its `[0, ·]` floor
    /// (the dependency problem) and slacken `1 − a²` — and hence the whole
    /// derivative enclosure — for no reason. At the domain edges `a = ±1`
    /// the denominator is zero — derivative channel poison (the kink at the
    /// domain edge); beyond them `T::asin` and the square root both poison,
    /// so both channels carry it.
    fn asin(self) -> Self {
        let denom = (T::one() - self.value.powi(2)).sqrt();
        Self {
            value: self.value.asin(),
            deriv: self.deriv.map(|a| a / denom),
        }
    }

    /// `(acos a, −(a' / √(1 − a.powi(2))))` — [`Real::asin`]'s derivative
    /// negated (negation exact, placement documented). Same tight-square
    /// reasoning as [`Real::asin`]: `powi(2)` is bit-identical to `a·a` at
    /// `f64` but keeps `1 − a²` tight for a zero-straddling enclosure at
    /// `Dual<Interval>`.
    fn acos(self) -> Self {
        let denom = (T::one() - self.value.powi(2)).sqrt();
        Self {
            value: self.value.acos(),
            deriv: self.deriv.map(|a| -(a / denom)),
        }
    }

    /// `(atan a, a' / (1 + a.powi(2)))`, association fixed as written.
    /// Total on all of ℝ like the value channel. The square is `powi(2)`,
    /// not `a·a`: one product at `f64`, but the tight `pown` at
    /// `Dual<Interval>` — this is the load-bearing case for the stackup
    /// loop this type exists for. Over a value enclosure straddling zero,
    /// dependent `a·a` returns a lower bound below `0` (the dependency
    /// problem), so `1 + a²` can straddle zero, the division blows the
    /// derivative enclosure to `[−∞, ∞]`; the tight `pown` keeps `a² ≥ 0`,
    /// hence `1 + a² ≥ 1`, and the enclosure stays bounded.
    fn atan(self) -> Self {
        let denom = T::one() + self.value.powi(2);
        Self {
            value: self.value.atan(),
            deriv: self.deriv.map(|a| a / denom),
        }
    }

    /// `(atan2(y, x), (x·y' − y·x') / (x.powi(2) + y.powi(2)))` with
    /// `self` = y, association fixed as written (numerator fully evaluated,
    /// then one division). The denominator squares are `powi(2)`, not
    /// `x·x`/`y·y`: one product at `f64`, but the tight `pown` at
    /// `Dual<Interval>`. This is load-bearing for the stackup loop: with
    /// dependent multiplication, `x·x` and `y·y` each dip below zero over a
    /// zero-straddling enclosure (the dependency problem), so their sum
    /// `x² + y²` can straddle zero and blow the derivative enclosure to
    /// `[−∞, ∞]`; the tight `pown` keeps each square `≥ 0`, so the sum
    /// stays `≥ 0` and (away from the origin) bounded away from it. At the
    /// origin the denominator is zero — derivative poison, matching the
    /// value channel's own origin behavior (`f64` returns the IEEE
    /// conventional angle but the derivative is honestly undefined;
    /// intervals degrade their decoration).
    fn atan2(self, x: Self) -> Self {
        let denom = x.value.powi(2) + self.value.powi(2);
        Self {
            value: self.value.atan2(x.value),
            deriv: self
                .deriv
                .zip(x.deriv, |dy, dx| (x.value * dy - self.value * dx) / denom),
        }
    }

    /// The value `T`'s, the derivative `atan2`'s.
    fn direction_angle(self, x: Self) -> Self {
        Self {
            value: self.value.direction_angle(x.value),
            ..self.atan2(x)
        }
    }

    /// Value channel: `T::min` verbatim (f64 ties keep `self` and NaN
    /// propagates; intervals take the envelope). Derivative channel:
    /// [`KinkJacobian::min_kink`] — follows the chosen argument at `f64`,
    /// hulls both tangents in an interval tie region (module-doc kink
    /// conventions).
    fn min(self, other: Self) -> Self {
        Self {
            value: self.value.min(other.value),
            deriv: self
                .value
                .min_kink(other.value)
                .apply(self.deriv, other.deriv),
        }
    }

    /// Value channel: `T::max` verbatim; derivative channel:
    /// [`KinkJacobian::max_kink`]. Same contract as [`Real::min`],
    /// mirrored.
    fn max(self, other: Self) -> Self {
        Self {
            value: self.value.max(other.value),
            deriv: self
                .value
                .max_kink(other.value)
                .apply(self.deriv, other.deriv),
        }
    }
}

/// A dual's doors construct and never check (DL1, DL3): what it holds in
/// a certifying door's record's place is [`crate::Uncertified`].
impl<T: KinkJacobian, D: Tangent<T>> crate::real::TangentTransport for Dual<T, D> {}

/// Span selection by **value channel**, verbatim — the ratified kink
/// convention applied to the knot lattice (see
/// [`crate::spline::locate`]'s module docs): at a knot, `Dual` selects
/// the span the base scalar's tie-break selects and differentiates the
/// program as evaluated (the same branch-consistency rule as `floor`'s
/// plateau derivative and `copysign`'s locally-constant σ). Multi-span
/// enclosure combination hulls the two channels **independently** —
/// each channel's hull is that channel's honest enclosure; a `min`/
/// `max`-style selection would follow one branch's tangent and drop the
/// other's.
impl<T, D> crate::spline::SpanLocate for Dual<T, D>
where
    T: crate::spline::SpanLocate + KinkJacobian,
    D: Tangent<T>,
{
    fn locate_spans<'a>(
        self,
        knots: &'a crate::spline::KnotVector,
    ) -> Option<crate::spline::SpanSet<'a>> {
        self.value.locate_spans(knots)
    }

    fn enclosure_hull(self, other: Self) -> Self {
        Self {
            value: self.value.enclosure_hull(other.value),
            deriv: self.deriv.zip(other.deriv, T::enclosure_hull),
        }
    }

    /// The value narrowed; the tangent `self`'s, which is the tangent of
    /// every member the narrowed value is read for.
    fn clip_to(self, lo: f64, hi: f64) -> Self {
        Self {
            value: self.value.clip_to(lo, hi),
            deriv: self.deriv,
        }
    }

    fn point_value(self) -> Option<f64> {
        self.value.point_value()
    }

    /// The value and the derivative in every slot.
    fn same_in_every_channel(self, other: Self) -> bool {
        let mut same = self.value.same_in_every_channel(other.value);
        self.deriv.zip(other.deriv, |a, b| {
            same &= a.same_in_every_channel(b);
            a
        });
        same
    }

    fn structure_positive(self) -> bool {
        self.value.structure_positive()
    }

    fn unasked_ends(self) -> Option<(f64, f64)> {
        #[expect(
            clippy::disallowed_methods,
            reason = "home: the value part's own answer"
        )]
        let ends = self.value.unasked_ends();
        ends
    }

    fn structure_ends(self) -> Option<crate::Ends> {
        self.value.structure_ends()
    }

    /// A constant only with a derivative of exactly zero in every slot:
    /// a value that moves with a parameter is no constant, whatever its
    /// value.
    fn plain_constant(self) -> Option<f64> {
        let mut still = true;
        self.deriv
            .each(|d| still &= d.plain_constant().is_some_and(|d| d == 0.0));
        if !still {
            return None;
        }
        self.value.plain_constant()
    }

    fn read_exactly<const N: usize>(
        exact: [Self; N],
        read: impl FnOnce() -> [Self; N],
    ) -> [Self; N] {
        let read = read();
        core::array::from_fn(|i| Self {
            value: exact[i].value,
            deriv: read[i].deriv,
        })
    }

    /// The tangents are chosen slot by slot, and never by what another
    /// slot does.
    fn moving_as<const N: usize>(
        exact: [Self; N],
        by: &[Self],
        read: impl FnOnce() -> [Self; N],
    ) -> [Self; N] {
        let mut moves = vec![false; D::SLOTS];
        for x in by {
            let mut slot = moves.iter_mut();
            x.deriv.each(|d| {
                if let Some(m) = slot.next() {
                    *m |= d.plain_constant() != Some(0.0);
                }
            });
        }
        if !moves.contains(&true) {
            return exact;
        }
        let read = read();
        core::array::from_fn(|i| {
            let mut slot = moves.iter();
            Self {
                value: exact[i].value,
                deriv: exact[i].deriv.zip(read[i].deriv, |own, theirs| {
                    if slot.next() == Some(&true) {
                        theirs
                    } else {
                        own
                    }
                }),
            }
        })
    }

    fn split_projective<A: crate::spline::ProjectiveSplit<Self>>(arm: A) -> A::Out {
        T::split_projective(crate::spline::projective::DualArm(
            arm,
            core::marker::PhantomData,
        ))
    }
}

/// Decide-by-value: classification delegates to the **value part only**;
/// the derivative never influences a branch (the module-doc rationale:
/// derivatives are tangent-space data, topology is decided in the base
/// space). This is the resolution of Q1's residue item on
/// `Dual<Interval>` comparison semantics — `Dual<f64>` inherits `f64`'s
/// total-with-escalation classification, `Dual<Interval>` inherits the
/// certified enclosure classification (decoration poison, straddle ⇒
/// [`OpenSign`] ⇒ subdivision), with no dual-specific decision
/// design at all. A poisoned or astronomically large derivative on a
/// cleanly classifiable value classifies cleanly (under test): bad
/// sensitivity is M6's stackup machinery's news to report, not a
/// topology question.
impl<T, D> Decide for Dual<T, D>
where
    T: Decide + KinkJacobian,
    D: Tangent<T>,
{
    /// The value channel's: how far a candidate lies has no tangent.
    fn reach_over(self) -> crate::solved::Reach {
        self.value.reach_over()
    }

    fn sign_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        self.value.sign_within(against)
    }

    /// The value channel's: the sign is decided on it.
    fn enclosure_probe(self) -> Option<(f64, f64)> {
        self.value.enclosure_probe()
    }

    /// Each slot of the tangent kept where `gap`'s is exactly zero, and
    /// unknown ([`KinkJacobian::known_while_still`]) where it is not.
    fn slope_resting_on(self, gap: Self) -> Self {
        Self {
            value: self.value,
            deriv: (self.deriv).zip(gap.deriv, KinkJacobian::known_while_still),
        }
    }

    /// A poisoned value keeps its slope: it stands nowhere to be held.
    fn still_where_unknown(self) -> Self {
        if !self.value.is_bounded() {
            return self;
        }
        Self {
            value: self.value,
            deriv: self.deriv.map(KinkJacobian::known_or_still),
        }
    }
}

/// **A dual's value part is not asked** by the read door
/// (`crate::sym::LaneBox`): a decision of `Sym<Dual<_>>` reads its value
/// and the identity test. So `Sym<Dual<Interval>>` over a box decides a
/// margin its value leaves undecided without the door, where
/// `Sym<Interval>` would read the margin's expression.
impl<T: Copy, D: Copy> crate::sym::LaneBox for Dual<T, D> {
    fn over_a_box(self) -> Option<crate::Interval> {
        None
    }
}

/// **The bracket is the value channel; the tangent is not in it.**
///
/// A dual has [`Bounds`] and never certifies (DUAL-DESIGN DL1: "A Dual
/// never certifies — permanently"). The two halves are separable because
/// they are two traits; this takes the first and leaves the second
/// alone.
///
/// # The definition is read off an existing contract
///
/// Since #643, [`Bounds`] asks one question: *what bracket does this
/// value carry?* The module contract above already answers it — the value
/// channel of a `Dual<T>` build **is** the plain-`T` build, bit-identically
/// (D9's dual contract) — so whatever brackets the plain run brackets the
/// dual run's value, with nothing to re-establish per operation. Hence
/// **delegation** rather than a restated bracket: the degenerate
/// `lo = hi = value` at `T = f64`, the value enclosure's own endpoints at
/// `T = Interval`, and poison surfacing as NaN from both accessors because
/// the base scalar's accessors do.
///
/// # Why the tangent is excluded — an EXTENSION of E9, not a reading of it
///
/// Labelled an extension deliberately. `docs/ERROR-DESIGN.md` **E9**
/// (*tangent poison never refuses*) is scoped to **leaf refusal** —
/// "refusal is decided solely by value-channel predicates and
/// W-certificates" — and says nothing about [`Bounds::ends`],
/// which did not exist for a dual when it was written. Calling that a
/// ratification would be reading a settled decision into a text that
/// never addressed the question.
///
/// The extension: E9's principle is that the derivative channel must never
/// make the value channel's verdict worse. Hulling the tangent into
/// `[lo, hi]` does precisely that — a NaN or unbounded tangent, which E4
/// expects at a kink and `copysign`'s straddle rule mints deliberately,
/// would poison a bracket the value channel is entitled to, and every
/// `Decide + Bounds` seam that refuses on a bracket would then refuse a
/// dual run its `f64` run passes. Same failure mode, different accessor,
/// so the same answer is the consistent one. [`Decide`] for `Dual` settled
/// the identical question by value-part delegation (Q1 residue, PR
/// #9/#10) and `is_poison` is value-only; a tangent-reading `Bounds` would
/// be the one accessor of three that disagrees. The derivative stays where
/// it is read: the public fields, under the same L7 scope as [`Bounds`].
///
/// **The cost, said out loud because E4 would otherwise rediscover it.**
/// E9 pairs "never refuses" with a **forfeiture** half (`per_param`/`rss`
/// entries report `UnavailableBecause`, E5). `Bounds` carries **no signal**
/// that the tangent is degraded — `lo()`/`hi()` are the value channel's
/// whether the tangent is `1.0` or NaN. Intended, but it means E4 must
/// read the tangent through the public fields; degradation cannot be
/// recovered from a bracket after the fact.
///
/// # This grants no certification right
///
/// [`crate::CertifiedEnclosure`] is deliberately unimplemented for `Dual`
/// and this impl does not change that: every C9 certification door is bounded by it
/// and stays uninstantiable at a dual. What opens is the bracket half —
/// boxes, pruning, the `f64` margin payloads a typed refusal reports,
/// and picks among constructions (DL5.1, the crate README). A bracket's
/// `f64` that comes back as a `T` is the case with a condition on it
/// (DL5.2). `geom::projection_policy::mid` would fail it at a dual (issue
/// **#874**), and its doors are bounded [`crate::CertifiedBounds`], which
/// no dual meets.
/// One `Decide + Bounds` door *grants* without that guard
/// (`topo::separation`, sound at a dual by delegation); the scope rule in
/// `real.rs` is the home for that, and its DL5 delegation rule is the
/// standing criterion the fillet seam's audit discharged into.
///
/// # On the spelling
///
/// `Self: SpanLocate` (the supertrait, which for a dual means
/// `T: KinkJacobian`) plus a **sole** `Bounds` on the base scalar, rather
/// than the file's usual `T: X + KinkJacobian`. It says the obligation
/// directly: a dual brackets iff it is a kernel scalar over a bracket-carrying
/// scalar.
///
/// It is **not** thereby "satisfied by construction": in the equivalent
/// spelling `T: Bounds + KinkJacobian` this fires
/// `scripts/gates/bounds-allowlist.sh` as an unmarked site. It is satisfied by the RULE, not by the grep. That is written up
/// once, in the gate's header (KNOWN GAP 2), which declares this the
/// sanctioned spelling of this one impl and pins the evasion with a
/// self-test case.
// sole-bounds: impl — the D1 impl itself, written with a where-clause so the obligation reads
// directly; the gate's KNOWN GAP 2 sanctions this exact spelling
impl<T, D> Bounds for Dual<T, D>
where
    Self: crate::spline::SpanLocate<Value = T>,
    T: Bounds,
{
    fn ends(self) -> Option<crate::Ends> {
        self.value.ends()
    }

    fn on_value<H: crate::BracketHalf<Self::Value>>(half: H) -> H::Out {
        half.run()
    }
}

/// Forward-mode dual over the default scalar: fast, uncertified
/// sensitivities.
pub type Dual64 = Dual<f64>;

/// [`Dual64`] at four slots: four sensitivities per number.
pub type Dual64x4 = Dual<f64, Slots<f64, 4>>;

/// Forward-mode dual over the certified interval scalar: derivative
/// *enclosures* riding on enclosure values (the instantiation that never
/// existed off the shelf — see the module-doc deviation note).
pub type DualInterval = Dual<Interval>;

/// **The derivatives of [`RigidMotion::squared`](crate::RigidMotion::squared)'s
/// columns over a box**, one per input entry: `x` is `[w, u]` flattened,
/// and entry `k` of the answer encloses `∂S/∂xₖ` at every point of the
/// box, each column's entries, by forward-mode duals at
/// [`Interval`] (each evaluation's tangent the `k`th
/// unit vector). The centered form of the squaring
/// ([`Real::square_frame`]) reads them.
pub(crate) fn squared_columns_derivatives(x: [Interval; 6]) -> [[[Interval; 3]; 3]; 6] {
    core::array::from_fn(|k| {
        let d: [Dual<Interval>; 6] = core::array::from_fn(|i| {
            let tangent = if i == k {
                Interval::one()
            } else {
                Interval::zero()
            };
            Dual::new(x[i], tangent)
        });
        let cols = crate::linalg::squared_columns([d[0], d[1], d[2]], [d[3], d[4], d[5]]);
        core::array::from_fn(|c| core::array::from_fn(|r| cols[c][r].deriv))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// **A dual's `clip_to` narrows the value and keeps the tangent (C6
    /// S5c).** At `Dual<Interval>` the value is the intersection and the
    /// derivative is the input's own: no tangent of the bounds is hulled
    /// in, as a `max`/`min` envelope would.
    #[test]
    fn a_duals_clip_narrows_the_value_and_keeps_the_tangent() {
        use crate::Interval;
        use crate::spline::SpanLocate;
        let t = Dual {
            value: Interval::from_bounds(0.2, 0.8),
            deriv: Interval::from_bounds(1.0, 1.0),
        };
        let c = t.clip_to(0.5, 1.0);
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(c.value),
                crate::test_support::RawEnds::hi(c.value)
            ),
            (0.5, 0.8)
        );
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(c.deriv),
                crate::test_support::RawEnds::hi(c.deriv)
            ),
            (1.0, 1.0)
        );
    }
    /// **A place at a dual moves with nothing**: `from_place`'s tangent is
    /// zero in every slot and its value is the number, at a dual over
    /// `f64` and over `Interval` (`pcurve_cache::spline_incidence`'s cut
    /// point is stepped under `T: Decide`, which a dual meets). Red where
    /// a place is seeded or carries any tangent.
    #[test]
    fn a_place_at_a_dual_has_a_zero_tangent() {
        use crate::Interval;
        let p = <Dual<f64, f64> as Real>::from_place(0.5);
        assert_eq!((p.value, p.deriv), (0.5, 0.0));
        let p = <Dual<Interval, Interval> as Real>::from_place(0.5);
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(p.value),
                crate::test_support::RawEnds::hi(p.value)
            ),
            (0.5, 0.5)
        );
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(p.deriv),
                crate::test_support::RawEnds::hi(p.deriv)
            ),
            (0.0, 0.0)
        );
    }
    use crate::predicate::{Band, MarginDiag, Sign};

    // Global-state discipline (see `crate::tolerance`'s test module): all
    // bands here are built purely via `Band::new`, never via the
    // tolerance-coupled constructors, so nothing in this module touches
    // the global `Tolerance`.

    /// The fixed pure band (zero = 1e-9, escalate = 1e-8) used by the
    /// Decide-delegation tests — identical to `predicate.rs`'s.
    fn band_1e9() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// Distance in ulps between two finite f64s (same monotone integer
    /// mapping as `real.rs`'s test helper; +0.0 and -0.0 both map to 0).
    fn ulp_dist(a: f64, b: f64) -> u64 {
        fn ord(x: f64) -> i64 {
            let i = x.to_bits() as i64;
            if i < 0 { i64::MIN.wrapping_sub(i) } else { i }
        }
        u64::try_from((i128::from(ord(a)) - i128::from(ord(b))).unsigned_abs())
            .expect("ulp distance exceeds u64 — inputs were not comparable finite values")
    }

    /// The same generic consumer `real.rs` and `interval.rs` use —
    /// evaluation code written against `Real` alone, here instantiated at
    /// dual types.
    fn hypotenuse<T: Real>(a: T, b: T) -> T {
        (a * a + b * b).sqrt()
    }

    /// The composition-smoke pipeline: distance from the point at angle
    /// `theta` on the circle of radius `r` (centered at the origin) to the
    /// fixed point `(cx, cy)` — a small but real evaluation recipe
    /// (sin_cos, mul, sub, sqrt) generic over `Real`.
    fn circle_distance<T: Real>(theta: T, r: T, cx: T, cy: T) -> T {
        let (s, c) = theta.sin_cos();
        let dx = r * c - cx;
        let dy = r * s - cy;
        (dx * dx + dy * dy).sqrt()
    }

    /// The analytic d/dθ of [`circle_distance`], written generically so
    /// the f64 test compares against the libm-backed scalar computation
    /// and the interval test gets an independent enclosure of the truth:
    /// D' = ((r·c − cx)·(−r·s) + (r·s − cy)·(r·c)) / D.
    fn circle_distance_dtheta<T: Real>(theta: T, r: T, cx: T, cy: T) -> T {
        let (s, c) = theta.sin_cos();
        let dx = r * c - cx;
        let dy = r * s - cy;
        let d = (dx * dx + dy * dy).sqrt();
        (dx * (-(r * s)) + dy * (r * c)) / d
    }

    /// Central difference (f(x+h) − f(x−h)) / 2h with h scaled to x.
    ///
    /// Error model (the justification for the loose bounds below):
    /// truncation is h²·|f‴|/6 and rounding is ~ε·|f|/h; with h = 1e-5
    /// times the argument scale both terms sit near 1e-10–1e-11 for the
    /// O(1)-conditioned functions and domains these tests use, so a
    /// tolerance of 1e-6·(1 + |expected|) is ~4 orders of magnitude of
    /// headroom while still catching any wrong chain rule (which is off
    /// by O(1) or by a factor).
    fn central_diff(f: impl Fn(f64) -> f64, x: f64) -> f64 {
        let h = 1e-5 * x.abs().max(1.0);
        (f(x + h) - f(x - h)) / (2.0 * h)
    }

    /// Loose agreement bound for central-difference checks (see
    /// [`central_diff`]'s error model).
    fn close_to_cd(dual: f64, cd: f64) -> bool {
        (dual - cd).abs() <= 1e-6 * (1.0 + cd.abs())
    }

    // ------------------------------------------------------------------
    // THE contract: value-channel bit-identity with plain f64
    // ------------------------------------------------------------------

    /// Named unary ops as (f64 computation, dual computation) pairs. Every
    /// unary `Real` operation appears; `sin_cos` is handled separately
    /// (tuple result) and `powi` separately (extra parameter).
    type UnaryPair = (&'static str, fn(f64) -> f64, fn(Dual64) -> Dual64);

    fn unary_ops() -> Vec<UnaryPair> {
        vec![
            ("neg", |x| -x, |x| -x),
            ("sqrt", Real::sqrt, Real::sqrt),
            ("abs", Real::abs, Real::abs),
            ("sin", Real::sin, Real::sin),
            ("cos", Real::cos, Real::cos),
            ("tan", Real::tan, Real::tan),
            ("asin", Real::asin, Real::asin),
            ("acos", Real::acos, Real::acos),
            ("atan", Real::atan, Real::atan),
            ("floor", Real::floor, Real::floor),
        ]
    }

    /// Named binary ops, same shape.
    type BinaryPair = (
        &'static str,
        fn(f64, f64) -> f64,
        fn(Dual64, Dual64) -> Dual64,
    );

    /// A central-difference case: name, f64 computation, dual computation,
    /// sample point.
    type CdCase = (&'static str, fn(f64) -> f64, fn(Dual64) -> Dual64, f64);

    fn binary_ops() -> Vec<BinaryPair> {
        vec![
            ("add", |x, y| x + y, |x, y| x + y),
            ("sub", |x, y| x - y, |x, y| x - y),
            ("mul", |x, y| x * y, |x, y| x * y),
            ("div", |x, y| x / y, |x, y| x / y),
            ("atan2", Real::atan2, Real::atan2),
            ("min", Real::min, Real::min),
            ("max", Real::max, Real::max),
            ("copysign", Real::copysign, Real::copysign),
            (
                "reduce_periodic",
                Real::reduce_periodic,
                Real::reduce_periodic,
            ),
        ]
    }

    /// Bit-identity across poison and special values: NaN, ±0, ±∞ through
    /// every unary op. NaN payload comparison via `to_bits` is sound here
    /// because both sides make the *same* underlying call on the same
    /// input — that is the point of the contract.
    #[test]
    fn value_channel_bit_identity_special_values() {
        let specials = [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
        for &x in &specials {
            for (name, f, fd) in unary_ops() {
                assert_eq!(
                    fd(Dual::variable(x)).value.to_bits(),
                    f(x).to_bits(),
                    "{name}({x:?})"
                );
            }
            let (s, c) = Real::sin_cos(x);
            let (ds, dc) = Dual::variable(x).sin_cos();
            assert_eq!(ds.value.to_bits(), s.to_bits(), "sin_cos.0({x:?})");
            assert_eq!(dc.value.to_bits(), c.to_bits(), "sin_cos.1({x:?})");
            for n in [-3, -1, 0, 1, 2, 7] {
                assert_eq!(
                    Dual::variable(x).powi(n).value.to_bits(),
                    <f64 as Real>::powi(x, n).to_bits(),
                    "powi({x:?}, {n})"
                );
            }
            for &y in &specials {
                for (name, f, fd) in binary_ops() {
                    assert_eq!(
                        fd(Dual::variable(x), Dual::variable(y)).value.to_bits(),
                        f(x, y).to_bits(),
                        "{name}({x:?}, {y:?})"
                    );
                }
            }
        }
    }

    proptest! {
        /// THE contract, property-tested: for every operation the dual's
        /// value part is bit-identical to the plain-f64 computation,
        /// regardless of what rides in the derivative slot.
        #[test]
        fn value_channel_bit_identity(
            x in -1.0e3..1.0e3f64,
            y in -1.0e3..1.0e3f64,
            dx in -10.0..10.0f64,
            dy in -10.0..10.0f64,
            n in -8..=8i32,
        ) {
            let a = Dual::new(x, dx);
            let b = Dual::new(y, dy);
            for (name, f, fd) in unary_ops() {
                prop_assert_eq!(fd(a).value.to_bits(), f(x).to_bits(), "{}", name);
            }
            let (s, c) = Real::sin_cos(x);
            let (ds, dc) = a.sin_cos();
            prop_assert_eq!(ds.value.to_bits(), s.to_bits());
            prop_assert_eq!(dc.value.to_bits(), c.to_bits());
            prop_assert_eq!(
                a.powi(n).value.to_bits(),
                <f64 as Real>::powi(x, n).to_bits()
            );
            for (name, f, fd) in binary_ops() {
                prop_assert_eq!(fd(a, b).value.to_bits(), f(x, y).to_bits(), "{}", name);
            }
        }

        /// The trait's projection contract at `Dual64`: `sin`/`cos` (the
        /// inherited defaults) are bit-identical to the components of
        /// `sin_cos`, in both channels.
        #[test]
        fn sin_cos_projections_bit_identical(
            x in -1.0e3..1.0e3f64,
            d in -10.0..10.0f64,
        ) {
            let a = Dual::new(x, d);
            let (s, c) = a.sin_cos();
            prop_assert_eq!(Real::sin(a).value.to_bits(), s.value.to_bits());
            prop_assert_eq!(Real::sin(a).deriv.to_bits(), s.deriv.to_bits());
            prop_assert_eq!(Real::cos(a).value.to_bits(), c.value.to_bits());
            prop_assert_eq!(Real::cos(a).deriv.to_bits(), c.deriv.to_bits());
        }
    }

    // ------------------------------------------------------------------
    // Derivative correctness against central differences (loose bounds)
    // ------------------------------------------------------------------

    proptest! {
        /// Smooth unary chain rules vs central differences, on domains
        /// where each function is well-conditioned (see [`central_diff`]
        /// for the error model behind the bound). `tan` stays inside
        /// (−1.4, 1.4) — away from the ±π/2 poles where f‴ explodes —
        /// and `asin`/`acos` inside (−0.9, 0.9) for the same reason.
        ///
        /// The seed `d` is a random nonzero tangent (not the unit seed):
        /// the chain rule multiplies the slope by `d`, so the check is
        /// `deriv ≈ d·slope`. This is what catches a mutant that drops the
        /// `·a'` seed factor from an op — a unit seed makes `d·slope` and
        /// `slope` identical and hides it.
        #[test]
        fn unary_derivatives_match_central_differences(
            x_trig in -1.35..1.35f64,
            x_pos in 0.1..100.0f64,
            x_wide in -50.0..50.0f64,
            d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
        ) {
            let cases: &[CdCase] = &[
                ("sin", Real::sin, Real::sin, x_wide),
                ("cos", Real::cos, Real::cos, x_wide),
                ("tan", Real::tan, Real::tan, x_trig),
                ("asin", Real::asin, Real::asin, 0.6 * x_trig),
                ("acos", Real::acos, Real::acos, 0.6 * x_trig),
                ("atan", Real::atan, Real::atan, x_wide),
                ("sqrt", Real::sqrt, Real::sqrt, x_pos),
                ("abs", Real::abs, Real::abs, x_pos + 1.0),
            ];
            for &(name, f, fd, x) in cases {
                let dual = fd(Dual::new(x, d)).deriv;
                let cd = central_diff(f, x);
                prop_assert!(
                    close_to_cd(dual, d * cd),
                    "{}'({}) with seed {} = {} but d·(central difference) = {}",
                    name, x, d, dual, d * cd
                );
            }
        }

        /// powi's `n·xⁿ⁻¹` rule vs central differences, positive and
        /// negative exponents, base away from zero (negative exponents
        /// are ill-conditioned there). The random nonzero seed `d` makes
        /// the check `deriv ≈ d·slope`, catching a mutant that drops the
        /// `·a'` seed factor (a unit seed would hide it).
        #[test]
        fn powi_derivative_matches_central_differences(
            x in 0.2..3.0f64,
            neg in any::<bool>(),
            n in -6..=6i32,
            d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
        ) {
            let x = if neg { -x } else { x };
            let dual = Dual::new(x, d).powi(n).deriv;
            let cd = central_diff(|t| <f64 as Real>::powi(t, n), x);
            // close_to_cd's relative-to-|expected| bound already scales
            // with magnitude: |x|⁻⁷ at x = 0.2 reaches ~8e4, and the
            // 1e-6·(1 + |d·cd|) floor grows with the seeded expected value
            // — the same headroom as everywhere else, so reuse the helper.
            prop_assert!(
                close_to_cd(dual, d * cd),
                "d/dx x^{} at {} with seed {} = {} but d·(central difference) = {}",
                n, x, d, dual, d * cd
            );
        }

        /// Both partial derivatives of atan2 vs central differences
        /// (seeding y then x as the variable), quadrant-independent.
        #[test]
        fn atan2_partials_match_central_differences(
            y in 0.1..10.0f64,
            x in 0.1..10.0f64,
            sy in any::<bool>(),
            sx in any::<bool>(),
        ) {
            let y = if sy { -y } else { y };
            let x = if sx { -x } else { x };
            let d_dy = Real::atan2(Dual::variable(y), Dual::constant(x)).deriv;
            let cd_y = central_diff(|t| Real::atan2(t, x), y);
            prop_assert!(close_to_cd(d_dy, cd_y), "∂/∂y atan2({y}, {x})");
            let d_dx = Real::atan2(Dual::constant(y), Dual::variable(x)).deriv;
            let cd_x = central_diff(|t| Real::atan2(y, t), x);
            prop_assert!(close_to_cd(d_dx, cd_x), "∂/∂x atan2({y}, {x})");
        }

        /// Product, quotient, and composite rules through a nontrivial
        /// rational-trig pipeline vs central differences. The random
        /// nonzero seed `d` rides the whole chain (`deriv ≈ d·slope`), so
        /// a mutant dropping the `·a'` seed factor from the `sin_cos`
        /// inside is caught (a unit seed would hide it).
        #[test]
        fn composite_derivative_matches_central_differences(
            x in -3.0..3.0f64,
            d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
        ) {
            fn pipeline<T: Real>(x: T) -> T {
                let (s, _) = x.sin_cos();
                (x * x + T::one()) / (x * s + T::from_f64(2.5))
            }
            // Keep the denominator away from zero (it is ≥ 2.5 − |x·sin x|
            // and can vanish near |x| ≈ 2.97): condition on margin.
            prop_assume!((x * Real::sin(x) + 2.5).abs() > 0.5);
            let dual = pipeline(Dual::new(x, d)).deriv;
            let cd = central_diff(pipeline::<f64>, x);
            prop_assert!(
                close_to_cd(dual, d * cd),
                "pipeline'({}) with seed {} = {} vs d·cd {}",
                x, d, dual, d * cd
            );
        }
    }

    // ------------------------------------------------------------------
    // Kink semantics at f64
    // ------------------------------------------------------------------

    /// abs at and around zero: the ratified subgradient convention —
    /// factor +1 at both signed zeros (representation artifact), ±1 by
    /// sign elsewhere, NaN propagating through the tangent.
    #[test]
    fn abs_kink_convention_at_f64() {
        // Both signed zeros take the +1 arm; value is +0.0 bitwise (abs
        // clears the sign bit).
        for z in [0.0f64, -0.0] {
            let d = Dual::new(z, 3.0).abs();
            assert_eq!(d.value.to_bits(), 0.0f64.to_bits(), "abs({z:?}) value");
            assert_eq!(d.deriv, 3.0, "abs'({z:?}) keeps the +1 factor");
        }
        assert_eq!(Dual::new(2.0, 3.0).abs().deriv, 3.0);
        assert_eq!(Dual::new(-2.0, 3.0).abs().deriv, -3.0);
        // NaN value poisons both channels.
        let poisoned = Dual::new(f64::NAN, 3.0).abs();
        assert!(poisoned.value.is_nan());
        assert!(poisoned.deriv.is_nan());
        // A NaN tangent stays NaN through the factor multiply.
        assert!(Dual::new(2.0, f64::NAN).abs().deriv.is_nan());
    }

    /// min/max ties keep `self` in BOTH channels
    /// ("ties keep self; the derivative follows the chosen argument").
    #[test]
    fn min_max_ties_keep_self_and_derivative_follows() {
        let a = Dual::new(1.0, 7.0);
        let b = Dual::new(1.0, -7.0);
        // Ties keep self: value a.value, tangent a.deriv — for BOTH ops.
        assert_eq!(Real::min(a, b).deriv, 7.0);
        assert_eq!(Real::max(a, b).deriv, 7.0);
        // Strict order: the winning argument's tangent, either position.
        let lo = Dual::new(1.0, 10.0);
        let hi = Dual::new(2.0, 20.0);
        assert_eq!(Real::min(lo, hi).deriv, 10.0);
        assert_eq!(Real::min(hi, lo).deriv, 10.0);
        assert_eq!(Real::max(lo, hi).deriv, 20.0);
        assert_eq!(Real::max(hi, lo).deriv, 20.0);
        // Signed-zero ties are position-decided (value channel keeps
        // self's zero bitwise) and the tangent follows the same choice.
        let pz = Dual::new(0.0, 1.0);
        let nz = Dual::new(-0.0, 2.0);
        assert_eq!(Real::min(pz, nz).value.to_bits(), 0.0f64.to_bits());
        assert_eq!(Real::min(pz, nz).deriv, 1.0);
        assert_eq!(Real::min(nz, pz).value.to_bits(), (-0.0f64).to_bits());
        assert_eq!(Real::min(nz, pz).deriv, 2.0);
    }

    /// NaN semantics of min/max: a NaN *value* poisons both channels; a
    /// NaN tangent on the UNCHOSEN argument is discarded (min is locally
    /// the chosen branch — the loud channel for the unchosen branch's
    /// troubles is its own value), while a NaN tangent on the chosen
    /// argument rides through.
    #[test]
    fn min_max_nan_semantics() {
        let clean = Dual::new(1.0, 5.0);
        let nan_value = Dual::new(f64::NAN, 0.0);
        for (name, result) in [
            ("min", Real::min(clean, nan_value)),
            ("min-flipped", Real::min(nan_value, clean)),
            ("max", Real::max(clean, nan_value)),
            ("max-flipped", Real::max(nan_value, clean)),
        ] {
            assert!(result.value.is_nan(), "{name}: value");
            assert!(result.deriv.is_nan(), "{name}: deriv");
        }
        // Unchosen NaN tangent discarded: min picks the clean branch.
        let nan_tangent = Dual::new(2.0, f64::NAN);
        let picked = Real::min(clean, nan_tangent);
        assert_eq!(picked.value, 1.0);
        assert_eq!(picked.deriv, 5.0);
        // Chosen NaN tangent rides through.
        let picked = Real::max(clean, nan_tangent);
        assert_eq!(picked.value, 2.0);
        assert!(picked.deriv.is_nan());
    }

    /// floor's step convention at f64: derivative exactly 0 on plateaus
    /// AND at integers (branch-consistency — the program as evaluated
    /// sits on the right-continuous plateau), NaN propagating.
    #[test]
    fn floor_step_convention_at_f64() {
        // Plateau interior: value floors, tangent is an exact zero
        // whatever the seed.
        let d = Dual::new(2.7, 5.0).floor();
        assert_eq!(d.value, 2.0);
        assert_eq!(d.deriv.to_bits(), 0.0f64.to_bits());
        // AT an integer: still the plateau's 0 (the ratified pick).
        let at_int = Dual::new(3.0, 5.0).floor();
        assert_eq!(at_int.value, 3.0);
        assert_eq!(at_int.deriv.to_bits(), 0.0f64.to_bits());
        // Negative side: floor(-2.3) = -3, tangent 0.
        let neg = Dual::new(-2.3, 5.0).floor();
        assert_eq!(neg.value, -3.0);
        assert_eq!(neg.deriv.to_bits(), 0.0f64.to_bits());
        // NaN value poisons both channels.
        let poisoned = Dual::new(f64::NAN, 5.0).floor();
        assert!(poisoned.value.is_nan());
        assert!(poisoned.deriv.is_nan());
        // A NaN tangent stays NaN through the 0-factor multiply (0·NaN).
        assert!(Dual::new(2.5, f64::NAN).floor().deriv.is_nan());
    }

    /// copysign's kink conventions at f64: σ(s)·abs′(x) selects the
    /// tangent factor; the sign argument's tangent is discarded (σ is
    /// locally constant); NaN in either VALUE poisons both channels.
    #[test]
    fn copysign_kink_convention_at_f64() {
        // Positive x, negative s: factor σ·abs′ = (−1)(+1) = −1.
        let d = Real::copysign(Dual::new(3.0, 7.0), Dual::new(-2.0, 100.0));
        assert_eq!(d.value, -3.0);
        assert_eq!(d.deriv, -7.0);
        // Negative x, negative s: (−1)(−1) = +1 — no flip.
        let d = Real::copysign(Dual::new(-3.0, 7.0), Dual::new(-2.0, 0.0));
        assert_eq!(d.value, -3.0);
        assert_eq!(d.deriv, 7.0);
        // Sign tangent discarded even when poisoned: σ is locally
        // constant (the min-unchosen-branch discard rule).
        let d = Real::copysign(Dual::new(3.0, 7.0), Dual::new(2.0, f64::NAN));
        assert_eq!(d.value, 3.0);
        assert_eq!(d.deriv, 7.0);
        // x = 0 takes abs's +1-at-zero pick: factor σ·(+1).
        let d = Real::copysign(Dual::new(0.0, 7.0), Dual::new(-1.0, 0.0));
        assert_eq!(d.value.to_bits(), (-0.0f64).to_bits());
        assert_eq!(d.deriv, -7.0);
        // s = −0.0 transfers its sign BIT (documented) and σ = −1.
        let d = Real::copysign(Dual::new(3.0, 7.0), Dual::new(-0.0, 0.0));
        assert_eq!(d.value, -3.0);
        assert_eq!(d.deriv, -7.0);
        // NaN sign VALUE poisons both channels (the trait's both-argument
        // poison guard, inherited verbatim in the value channel).
        let d = Real::copysign(Dual::new(3.0, 7.0), Dual::new(f64::NAN, 0.0));
        assert!(d.value.is_nan());
        assert!(d.deriv.is_nan());
        let d = Real::copysign(Dual::new(f64::NAN, 0.0), Dual::new(1.0, 0.0));
        assert!(d.value.is_nan());
        assert!(d.deriv.is_nan());
    }

    /// The decision door at `Dual<f64>`: the value channel is `f64`'s
    /// verbatim and the tangent is the read arm's. The decision's own
    /// tangent is discarded (it is locally constant in it), and an
    /// unread candidate's tangent — poisoned or not — never appears.
    #[test]
    fn select_le_zero_tangent_follows_the_read_arm_at_f64() {
        let (a, b) = (Dual::new(2.0, 7.0), Dual::new(-9.0, -1.0));
        let le = Real::select_le_zero(Dual::new(-2.0, 100.0), a, b);
        assert_eq!((le.value, le.deriv), (2.0, 7.0));
        let gt = Real::select_le_zero(Dual::new(2.0, 100.0), a, b);
        assert_eq!((gt.value, gt.deriv), (-9.0, -1.0));
        // Both zeros are the same tie, on the `when_le` side.
        for tie in [0.0f64, -0.0] {
            let t = Real::select_le_zero(Dual::new(tie, f64::NAN), a, b);
            assert_eq!((t.value, t.deriv), (2.0, 7.0));
        }
        // An unread candidate's poison stays unread, in both channels.
        let unread = Real::select_le_zero(Dual::new(-2.0, 0.0), a, Dual::new(f64::NAN, f64::NAN));
        assert_eq!((unread.value, unread.deriv), (2.0, 7.0));
        // A poisoned DECISION poisons both channels.
        let dead = Real::select_le_zero(Dual::new(f64::NAN, 0.0), a, b);
        assert!(dead.value.is_nan() && dead.deriv.is_nan());
    }

    /// reduce_periodic differentiates through its compositional body:
    /// away from period boundaries the derivative w.r.t. the input is
    /// exactly the seed (slope 1 — floor contributes 0), and the
    /// derivative w.r.t. the period is −floor(x/p) (the plateau index).
    #[test]
    fn reduce_periodic_derivatives() {
        use core::f64::consts::TAU;
        // d/dθ: slope 1 scaled by the seed.
        let d = Real::reduce_periodic(Dual::new(1.5 + TAU, 3.0), Dual::constant(TAU));
        assert!((d.value - 1.5).abs() <= 1e-15);
        assert_eq!(d.deriv, 3.0);
        // d/dp of (x mod p) = −⌊x/p⌋ away from kinks: x = 7, p = 2 ⇒ −3.
        let d = Real::reduce_periodic(Dual::constant(7.0), Dual::variable(2.0));
        assert_eq!(d.value, 1.0);
        assert_eq!(d.deriv, -3.0);
    }

    /// sqrt's domain-edge kink: value 0 keeps the exact zero while the
    /// tangent poisons itself to +∞ (division by zero); negative values
    /// poison both channels.
    #[test]
    fn sqrt_kink_at_zero() {
        let at_zero = Dual::variable(0.0).sqrt();
        assert_eq!(at_zero.value.to_bits(), 0.0f64.to_bits());
        assert_eq!(at_zero.deriv, f64::INFINITY);
        let negative = Dual::variable(-1.0).sqrt();
        assert!(negative.value.is_nan());
        assert!(negative.deriv.is_nan());
    }

    /// asin/acos at exactly the domain edges ±1: both channels pinned. The
    /// value channel lands on ±π/2 / {0, π} (within a couple ulps of the
    /// libm result), while the derivative channel poisons to an *infinite*
    /// tangent — the denominator √(1 − a²) is an EXACT zero (`a.powi(2)` is
    /// exactly 1 at a = ±1, 1 − 1 = 0, √0 = +0), so a'/0 = ±∞. This is the
    /// totality policy at a domain-edge kink: the vertical tangent is an
    /// honest infinity, not an error (asin rises to a vertical slope at
    /// both ends ⇒ +∞; acos falls to one ⇒ −∞), exactly as sqrt's edge
    /// kink poisons its own tangent rather than trapping.
    #[test]
    fn asin_acos_at_unit_edges() {
        use core::f64::consts::{FRAC_PI_2, PI};
        // asin: value ≈ ±π/2, derivative +∞ at both edges (increasing,
        // vertical tangent). deriv seed +1 divided by exact +0.
        let hi = Dual::variable(1.0).asin();
        assert!(ulp_dist(hi.value, FRAC_PI_2) <= 1, "asin(1) value ≈ π/2");
        assert_eq!(hi.deriv, f64::INFINITY, "asin'(1) = +∞");
        let lo = Dual::variable(-1.0).asin();
        assert!(ulp_dist(lo.value, -FRAC_PI_2) <= 1, "asin(-1) value ≈ -π/2");
        assert_eq!(lo.deriv, f64::INFINITY, "asin'(-1) = +∞");
        // acos: value ≈ 0 / π, derivative −∞ at both edges (decreasing) —
        // asin's tangent negated.
        let hi = Dual::variable(1.0).acos();
        assert!(ulp_dist(hi.value, 0.0) <= 1, "acos(1) value ≈ 0");
        assert_eq!(hi.deriv, f64::NEG_INFINITY, "acos'(1) = -∞");
        let lo = Dual::variable(-1.0).acos();
        assert!(ulp_dist(lo.value, PI) <= 1, "acos(-1) value ≈ π");
        assert_eq!(lo.deriv, f64::NEG_INFINITY, "acos'(-1) = -∞");
    }

    // ------------------------------------------------------------------
    // powi: the n = 0 cases and the i32::MIN edge
    // ------------------------------------------------------------------

    /// The n = 0 clauses together: the tangent is an EXACT zero (the
    /// derivative of the constant-one function) for every describable
    /// value, while poison in EITHER channel is conserved — the value
    /// channel keeps f64's poison guard (NaN⁰ is NaN, not 1) and the
    /// tangent is the value-tainted zero of `powi_zero_deriv_factor`
    /// times the input tangent (#126 option (a)).
    #[test]
    fn powi_zero_exponent_channels() {
        // Healthy input: (x⁰, 0·) — value exactly 1, tangent exactly +0.
        let healthy = Dual::new(2.5, 7.0).powi(0);
        assert_eq!(healthy.value.to_bits(), 1.0f64.to_bits());
        assert_eq!(healthy.deriv.to_bits(), 0.0f64.to_bits());
        // x = 0: value 0⁰ = 1 (not poison), tangent exactly zero — the
        // naive 0·x⁻¹ would have manufactured NaN here.
        let at_zero = Dual::variable(0.0).powi(0);
        assert_eq!(at_zero.value, 1.0);
        assert_eq!(at_zero.deriv.to_bits(), 0.0f64.to_bits());
        // ±∞: value (±∞)⁰ = 1 (not f64 poison), tangent exactly zero —
        // the factor is 0 for every describable value.
        let at_inf = Dual::variable(f64::INFINITY).powi(0);
        assert_eq!(at_inf.value, 1.0);
        assert_eq!(at_inf.deriv.to_bits(), 0.0f64.to_bits());
        // Poisoned input: BOTH channels propagate NaN (#126 option (a),
        // fixed at M5 PR 4 — the zero tangent is tainted by the value's
        // poison through `powi_zero_deriv_factor`, never a fresh
        // constant that would launder a poisoned value into a
        // classifiable derivative).
        let poisoned = Dual::variable(f64::NAN).powi(0);
        assert!(poisoned.value.is_nan());
        assert!(poisoned.deriv.is_nan());
        // A poisoned TANGENT with a clean value also stays poisoned
        // (0·NaN — same conservation as `floor`'s factor product).
        let bad_tan = Dual::new(2.0, f64::NAN).powi(0);
        assert_eq!(bad_tan.value, 1.0);
        assert!(bad_tan.deriv.is_nan());
    }

    /// The one unrepresentable exponent-minus-one: n = i32::MIN must not
    /// panic (D9 totality) and uses the documented `xⁿ / x` association.
    #[test]
    fn powi_i32_min_is_total() {
        // |x| > 1: x^MIN underflows to 0, tangent n·(0/x)·1 = ±0.
        let d = Dual::variable(2.0).powi(i32::MIN);
        assert_eq!(d.value, 0.0);
        assert_eq!(d.deriv, 0.0);
        // |x| < 1: x^MIN overflows to +∞, tangent −∞ scaled — infinite,
        // not NaN, and above all: no panic.
        let d = Dual::variable(0.5).powi(i32::MIN);
        assert_eq!(d.value, f64::INFINITY);
        assert!(d.deriv.is_infinite());
    }

    // ------------------------------------------------------------------
    // Decide delegation (the Q1 residue at f64)
    // ------------------------------------------------------------------

    /// Classification is the value part's — the derivative never
    /// influences it, adversarial channels included.
    #[test]
    fn decide_classifies_value_only() {
        let band = band_1e9();
        // Clean definite value with adversarial tangents: still definite.
        for adversarial in [f64::NAN, f64::INFINITY, 1e308, -1e308] {
            assert_eq!(
                Dual::new(1.0, adversarial)
                    .sign_within(band)
                    .map(|d| d.sign),
                Ok(Sign::Positive),
                "deriv = {adversarial:?}"
            );
            assert_eq!(
                Dual::new(-1.0, adversarial)
                    .sign_within(band)
                    .map(|d| d.sign),
                Ok(Sign::Negative),
                "deriv = {adversarial:?}"
            );
            assert_eq!(
                Dual::new(0.0, adversarial)
                    .sign_within(band)
                    .map(|d| d.sign),
                Ok(Sign::Zero),
                "deriv = {adversarial:?}"
            );
        }
        // In-band value: an open sign carrying the VALUE part as the
        // margin diagnostic, whatever the tangent.
        let err = Dual::new(5e-9, f64::NAN)
            .sign_within(band)
            .expect_err("sliver-band value must be indeterminate");
        assert_eq!(err.margin, MarginDiag::value(5e-9));
        // Poisoned value: Invalid, even with a perfectly clean tangent.
        let err = Dual::new(f64::NAN, 1.0)
            .sign_within(band)
            .expect_err("NaN value must be indeterminate");
        assert_eq!(err.margin, MarginDiag::INVALID);
    }

    // ------------------------------------------------------------------
    // Constructors, generic consumption, composition smoke
    // ------------------------------------------------------------------

    #[test]
    fn constructors_seed_the_channels() {
        let v = Dual::variable(3.0f64);
        assert_eq!((v.value, v.deriv), (3.0, 1.0));
        let c = Dual::constant(3.0f64);
        assert_eq!((c.value, c.deriv), (3.0, 0.0));
        let e = <Dual64 as Real>::from_f64(3.0);
        assert_eq!((e.value, e.deriv), (3.0, 0.0));
        // Constants of the trait: value = T's constant, tangent = 0.
        assert_eq!(<Dual64 as Real>::pi().value, core::f64::consts::PI);
        assert_eq!(<Dual64 as Real>::pi().deriv, 0.0);
        assert_eq!(<Dual64 as Real>::tau().value, core::f64::consts::TAU);
        assert_eq!(<Dual64 as Real>::one().value, 1.0);
        assert_eq!(<Dual64 as Real>::zero().value, 0.0);
    }

    /// The existing generic consumer at `Dual64`: 3-4-5 is exact in both
    /// channels (9 + 16 = 25 exactly, √25 = 5 exactly, and the tangent
    /// 2·3·1 / (2·5) = 0.6 rounds exactly).
    #[test]
    fn generic_hypotenuse_at_dual64() {
        let h = hypotenuse(Dual::variable(3.0), Dual::constant(4.0));
        assert_eq!(h.value, 5.0);
        assert_eq!(h.deriv, 0.6);
    }

    proptest! {
        /// Composition smoke at f64: the dual derivative of the
        /// circle-point → distance pipeline matches the analytic d/dθ.
        /// Both sides are libm-backed computations of algebraically
        /// equal expressions differing only in rounding order, so the
        /// agreement bound is tight-ish (1e-10 relative) rather than
        /// central-difference loose.
        #[test]
        fn circle_distance_derivative_matches_analytic(
            theta in -3.0..3.0f64,
            r in 0.5..3.0f64,
            cx in -2.0..2.0f64,
            cy in -2.0..2.0f64,
            d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
        ) {
            // Keep the distance (the quotient's denominator) away from 0,
            // where D is nondifferentiable and the quotient ill-conditioned.
            prop_assume!(circle_distance(theta, r, cx, cy) > 0.1);
            // Seed θ with a random nonzero tangent d (not the unit seed):
            // the chain rule scales the analytic dD/dθ by d, so a mutant
            // dropping a `·a'` seed factor anywhere on the θ path is caught.
            let dual = circle_distance(
                Dual::new(theta, d),
                Dual::constant(r),
                Dual::constant(cx),
                Dual::constant(cy),
            );
            let analytic = d * circle_distance_dtheta(theta, r, cx, cy);
            prop_assert_eq!(dual.value.to_bits(),
                circle_distance(theta, r, cx, cy).to_bits());
            prop_assert!(
                (dual.deriv - analytic).abs() <= 1e-10 * (1.0 + analytic.abs()),
                "dD/dθ dual = {} vs d·analytic = {}",
                dual.deriv, analytic
            );
        }
    }

    // ------------------------------------------------------------------
    // num-dual oracle (dev-dependency, Dual<f64> derivatives only)
    // ------------------------------------------------------------------

    /// Cross-checks our chain rules against the independent `num-dual`
    /// implementation — the oracle role the crate was demoted to (module
    /// docs).
    ///
    /// **Why the value channels legitimately differ:** num-dual routes
    /// transcendentals through std's `Float` (the platform libm), ours
    /// through the `libm` crate (D9). The census in `real.rs`
    /// (`libm_vs_std_divergence_census`) measures their divergence at
    /// ≤ 4 ulps over 20k samples and *asserts* that bound rather than
    /// only reporting it — but its scope is `sin`/`cos` over −1000..1000
    /// only. The other transcendentals compared here (`tan`, `asin`,
    /// `acos`, `atan`, `atan2`, `powi`) are unmeasured, and neither side
    /// promises a bound on any of them — so transcendental *value*
    /// comparisons here are
    /// tolerance-based (generous ulp allowances) and correctly-rounded
    /// operations (`sqrt`, `+`, `−`, `·`) are asserted bit-identical.
    ///
    /// **Derivative bounds:** a chain rule multiplies the seed by factors
    /// built from those same transcendental values (sin/cos/tan of the
    /// argument), so the two implementations' derivatives differ by the
    /// few-ulp value divergence amplified by a handful of arithmetic
    /// roundings on each side — comfortably inside 64 ulps (~1e-14
    /// relative), which is still ~8 orders of magnitude tighter than the
    /// central-difference checks. Ops with structurally different
    /// derivative *routes* get wider documented allowances: num-dual
    /// computes atan2 as `atan(y/x)` with the value patched (division
    /// noise ⇒ 128 ulps) and tan as the dual quotient `sin/cos` (two
    /// std calls + a division ⇒ 128 ulps for the value too). `abs`,
    /// `min`, and `max` are deliberately absent: the kink conventions are
    /// ours (module docs), not something to outsource to an oracle with
    /// different tie/zero choices.
    mod num_dual_oracle {
        use num_dual::DualNum;

        use super::*;

        type Nd = num_dual::Dual64;

        /// Assert `ours` and `theirs` agree within `bound` ulps, treating
        /// NaN-vs-NaN as agreement (both poisoned the same input).
        fn assert_ulps(
            name: &str,
            ours: f64,
            theirs: f64,
            bound: u64,
        ) -> Result<(), TestCaseError> {
            if ours.is_nan() && theirs.is_nan() {
                return Ok(());
            }
            prop_assert!(
                !ours.is_nan() && !theirs.is_nan(),
                "{}: ours = {}, num-dual = {} (one-sided NaN)",
                name,
                ours,
                theirs
            );
            let d = ulp_dist(ours, theirs);
            prop_assert!(
                d <= bound,
                "{}: ours = {}, num-dual = {} — {} ulps apart (allowed {})",
                name,
                ours,
                theirs,
                d,
                bound
            );
            Ok(())
        }

        proptest! {
            /// Correctly-rounded ops: value channels bit-identical (both
            /// sides use the same IEEE-exact operations), derivatives
            /// within a few ulps (num-dual's quotient rule divides by a
            /// reciprocal-multiplication, ours by a single division).
            #[test]
            fn exact_ops_agree(
                x in -100.0..100.0f64,
                y in -100.0..100.0f64,
                dx in -10.0..10.0f64,
                dy in -10.0..10.0f64,
            ) {
                let (a, b) = (Dual::new(x, dx), Dual::new(y, dy));
                let (na, nb) = (Nd::new(x, dx), Nd::new(y, dy));
                let cases: &[(&str, Dual64, Nd)] = &[
                    ("add", a + b, na + nb),
                    ("sub", a - b, na - nb),
                    ("mul", a * b, na * nb),
                ];
                for (name, ours, theirs) in cases {
                    prop_assert_eq!(ours.value.to_bits(), theirs.re.to_bits(), "{} value", name);
                    // add/sub tangents are the same expressions; mul's
                    // differ only by operand order (exact in IEEE).
                    prop_assert_eq!(ours.deriv.to_bits(), theirs.eps.to_bits(), "{} deriv", name);
                }
                prop_assume!(y.abs() > 1e-3);
                let (ours, theirs) = (a / b, na / nb);
                // num-dual divides via recip-and-multiply (two roundings)
                // — bit-identity is not expected in either channel.
                assert_ulps("div value", ours.value, theirs.re, 2)?;
                assert_ulps("div deriv", ours.deriv, theirs.eps, 8)?;
                prop_assume!(x > 1e-3);
                let (ours, theirs) = (Real::sqrt(Dual::new(x, dx)), Nd::new(x, dx).sqrt());
                prop_assert_eq!(ours.value.to_bits(), theirs.re.to_bits(), "sqrt value");
                // num-dual: √x·(1/x)·0.5 (three roundings); ours: d/(r+r).
                assert_ulps("sqrt deriv", ours.deriv, theirs.eps, 8)?;
            }

            /// Transcendentals: tolerance-based value comparison (std vs
            /// libm), tight-but-nonzero derivative bounds — see the
            /// module docs for the per-op rationale. Both duals carry the
            /// same random nonzero seed `d` (not the unit seed), so the
            /// derivatives compared are `d·slope` on each side — a mutant
            /// dropping the `·a'` seed factor would break the agreement.
            #[test]
            fn transcendental_derivatives_agree(
                x in -20.0..20.0f64,
                d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
            ) {
                let a = Dual::new(x, d);
                let na = Nd::new(x, d);
                let cases: &[(&str, Dual64, Nd, u64, u64)] = &[
                    ("sin", Real::sin(a), na.sin(), 16, 64),
                    ("cos", Real::cos(a), na.cos(), 16, 64),
                    ("tan", Real::tan(a), na.tan(), 128, 128),
                    ("atan", Real::atan(a), na.atan(), 16, 64),
                ];
                for (name, ours, theirs, value_bound, deriv_bound) in cases {
                    assert_ulps(&format!("{name} value"), ours.value, theirs.re, *value_bound)?;
                    assert_ulps(&format!("{name} deriv"), ours.deriv, theirs.eps, *deriv_bound)?;
                }
            }

            /// asin/acos on a domain bounded away from ±1 (both sides'
            /// derivative denominators √(1−x²) are ill-conditioned at the
            /// edges, in different ways). The shared random nonzero seed
            /// `d` makes the compared derivatives `d·slope` on each side,
            /// so a mutant dropping the `·a'` seed factor is caught.
            #[test]
            fn inverse_trig_derivatives_agree(
                x in -0.95..0.95f64,
                d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
            ) {
                let a = Dual::new(x, d);
                let na = Nd::new(x, d);
                assert_ulps("asin value", Real::asin(a).value, na.asin().re, 16)?;
                assert_ulps("asin deriv", Real::asin(a).deriv, na.asin().eps, 64)?;
                assert_ulps("acos value", Real::acos(a).value, na.acos().re, 16)?;
                assert_ulps("acos deriv", Real::acos(a).deriv, na.acos().eps, 64)?;
            }

            /// atan2 in all four quadrants; num-dual's derivative routes
            /// through atan(y/x), hence the wider allowance.
            #[test]
            fn atan2_derivatives_agree(
                y in 0.1..10.0f64,
                x in 0.1..10.0f64,
                sy in any::<bool>(),
                sx in any::<bool>(),
            ) {
                let y = if sy { -y } else { y };
                let x = if sx { -x } else { x };
                let ours = Real::atan2(Dual::variable(y), Dual::constant(x));
                let theirs = Nd::new(y, 1.0).atan2(Nd::new(x, 0.0));
                assert_ulps("atan2 value", ours.value, theirs.re, 16)?;
                assert_ulps("atan2 deriv", ours.deriv, theirs.eps, 128)?;
            }

            /// powi across positive and negative exponents; both sides
            /// use exponentiation-by-squaring shapes with different
            /// associations (ours pure squaring, num-dual `x^(n−3)·x·x·x`
            /// over std's powi), so ulp allowances not bit-identity. The
            /// shared random nonzero seed `d` makes the compared
            /// derivatives `d·n·xⁿ⁻¹` on each side, so a mutant dropping
            /// the `·a'` seed factor is caught.
            #[test]
            fn powi_derivatives_agree(
                x in 0.2..3.0f64,
                neg in any::<bool>(),
                n in -8..=8i32,
                d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
            ) {
                let x = if neg { -x } else { x };
                let ours = Dual::new(x, d).powi(n);
                let theirs = Nd::new(x, d).powi(n);
                assert_ulps("powi value", ours.value, theirs.re, 32)?;
                assert_ulps("powi deriv", ours.deriv, theirs.eps, 64)?;
            }

            /// The composition-smoke pipeline against num-dual end to
            /// end: many chained ops, so the divergences accumulate —
            /// relative bound rather than ulps.
            #[test]
            fn circle_distance_agrees_with_num_dual(
                theta in -3.0..3.0f64,
                r in 0.5..3.0f64,
                cx in -2.0..2.0f64,
                cy in -2.0..2.0f64,
                d in prop_oneof![-1000.0..-0.001f64, 0.001..1000.0f64],
            ) {
                prop_assume!(circle_distance(theta, r, cx, cy) > 0.1);
                // Both sides seed θ with the same random nonzero d (not
                // the unit seed): a mutant dropping a `·a'` seed factor on
                // the θ path breaks the end-to-end agreement.
                let ours = circle_distance(
                    Dual::new(theta, d),
                    Dual::constant(r),
                    Dual::constant(cx),
                    Dual::constant(cy),
                );
                let (s, c) = Nd::new(theta, d).sin_cos();
                let (nr, ncx, ncy) = (Nd::from_re(r), Nd::from_re(cx), Nd::from_re(cy));
                let (dx, dy) = (nr * c - ncx, nr * s - ncy);
                let theirs = (dx * dx + dy * dy).sqrt();
                prop_assert!(
                    (ours.deriv - theirs.eps).abs() <= 1e-12 * (1.0 + theirs.eps.abs()),
                    "dD/dθ ours = {} vs num-dual = {}",
                    ours.deriv, theirs.eps
                );
            }
        }
    }

    // ------------------------------------------------------------------
    // Dual<Interval>
    // ------------------------------------------------------------------

    /// `Dual<Interval>` through the public API only ([`crate::real::Bounds`]
    /// on the channels); the decoration-level pins for the interval kink
    /// selectors live in `crate::interval`'s test module, which can see
    /// the wrapped `DecInterval`.
    mod interval_duals {
        use super::*;
        use crate::interval::Interval;
        use crate::test_support::RawEnds as _;

        /// Shorthand: a dual with enclosure channels `[vlo, vhi]` and
        /// `[dlo, dhi]`.
        fn di(vlo: f64, vhi: f64, dlo: f64, dhi: f64) -> DualInterval {
            Dual::new(
                Interval::from_bounds(vlo, vhi),
                Interval::from_bounds(dlo, dhi),
            )
        }

        fn bounds_of(x: Interval) -> (f64, f64) {
            (x.lo(), x.hi())
        }

        /// The straddle convention: a value enclosure containing zero
        /// gets the subgradient hull [−1, 1] as its abs tangent factor.
        #[test]
        fn abs_straddle_takes_the_hull_derivative() {
            let straddling = di(-1.0, 2.0, 1.0, 1.0).abs();
            assert_eq!(bounds_of(straddling.value), (0.0, 2.0));
            assert_eq!(bounds_of(straddling.deriv), (-1.0, 1.0));
            // One-signed enclosures select ±1 exactly.
            let positive = di(1.0, 2.0, 3.0, 3.0).abs();
            assert_eq!(bounds_of(positive.deriv), (3.0, 3.0));
            let negative = di(-2.0, -1.0, 3.0, 3.0).abs();
            assert_eq!(bounds_of(negative.deriv), (-3.0, -3.0));
            // The point zero takes the +1 arm (matching f64's convention).
            let at_zero = di(0.0, 0.0, 5.0, 5.0).abs();
            assert_eq!(bounds_of(at_zero.deriv), (5.0, 5.0));
            // The hull factor scales an interval tangent outward
            // honestly: [−1, 1] · [2, 3] = [−3, 3].
            let scaled = di(-1.0, 1.0, 2.0, 3.0).abs();
            assert_eq!(bounds_of(scaled.deriv), (-3.0, 3.0));
        }

        /// min/max tangents: strict separation selects, overlap hulls —
        /// including the equal-points tie, where the hull of both
        /// branches is the honest subgradient enclosure.
        #[test]
        fn min_max_select_or_hull_tangents() {
            // Strictly separated: the winning side's tangent, verbatim.
            let a = di(1.0, 2.0, 5.0, 5.0);
            let b = di(3.0, 4.0, 7.0, 7.0);
            assert_eq!(bounds_of(Real::min(a, b).deriv), (5.0, 5.0));
            assert_eq!(bounds_of(Real::min(b, a).deriv), (5.0, 5.0));
            assert_eq!(bounds_of(Real::max(a, b).deriv), (7.0, 7.0));
            assert_eq!(bounds_of(Real::max(b, a).deriv), (7.0, 7.0));
            // Overlapping values: envelope value, hulled tangents.
            let a = di(1.0, 3.0, 1.0, 1.0);
            let b = di(2.0, 4.0, 9.0, 9.0);
            let m = Real::min(a, b);
            assert_eq!(bounds_of(m.value), (1.0, 3.0));
            assert_eq!(bounds_of(m.deriv), (1.0, 9.0));
            // Equal point values with different tangents — the tie kink:
            // the hull, not a pick (there is no "self" preference at
            // interval type; ties are a point notion).
            let a = di(2.0, 2.0, 1.0, 1.0);
            let b = di(2.0, 2.0, 5.0, 5.0);
            assert_eq!(bounds_of(Real::min(a, b).deriv), (1.0, 5.0));
            assert_eq!(bounds_of(Real::max(a, b).deriv), (1.0, 5.0));
            // Touching enclosures (shared endpoint) also hull — only
            // STRICT separation certifies a single branch.
            let a = di(1.0, 2.0, 1.0, 1.0);
            let b = di(2.0, 3.0, 9.0, 9.0);
            assert_eq!(bounds_of(Real::min(a, b).deriv), (1.0, 9.0));
        }

        /// floor at `Dual<Interval>`: `[0, 0]` tangents on plateaus
        /// (including a point exactly at an integer), the honest jump
        /// enclosure `[0, +∞]` scaled by the tangent over step-spanning
        /// boxes.
        #[test]
        fn floor_tangent_plateau_vs_jump() {
            // Plateau interior: exact-zero tangent.
            let plateau = di(2.2, 2.8, 5.0, 5.0).floor();
            assert_eq!(bounds_of(plateau.value), (2.0, 2.0));
            assert_eq!(bounds_of(plateau.deriv), (0.0, 0.0));
            // Point at an integer: still the plateau (f64-consistent).
            let at_int = di(3.0, 3.0, 5.0, 5.0).floor();
            assert_eq!(bounds_of(at_int.value), (3.0, 3.0));
            assert_eq!(bounds_of(at_int.deriv), (0.0, 0.0));
            // Step-spanning box: value hulls the two plateaus, tangent is
            // the jump enclosure [0, +∞]·[5, 5] = [0, +∞].
            let jump = di(2.5, 3.5, 5.0, 5.0).floor();
            assert_eq!(bounds_of(jump.value), (2.0, 3.0));
            assert_eq!(bounds_of(jump.deriv), (0.0, f64::INFINITY));
            // A negative tangent flips the jump enclosure to [−∞, 0].
            let jump_neg = di(2.5, 3.5, -5.0, -5.0).floor();
            assert_eq!(bounds_of(jump_neg.deriv), (f64::NEG_INFINITY, 0.0));
        }

        /// copysign at `Dual<Interval>`: sign-definite enclosures select
        /// `±abs′·x′`; a zero-containing sign hulls the value to
        /// `[−sup|x|, sup|x|]` and poisons the tangent to the entire
        /// line (the sign flip has unbounded slope).
        #[test]
        fn copysign_tangent_definite_vs_straddle() {
            // Certainly negative sign: value −|x|, tangent −(+1)·x′.
            let s_neg = Real::copysign(di(2.0, 3.0, 7.0, 7.0), di(-2.0, -1.0, 0.0, 0.0));
            assert_eq!(bounds_of(s_neg.value), (-3.0, -2.0));
            assert_eq!(bounds_of(s_neg.deriv), (-7.0, -7.0));
            // Certainly positive sign, negative x: |x|, (+1)(−1)·x′.
            let x_neg = Real::copysign(di(-3.0, -2.0, 7.0, 7.0), di(1.0, 2.0, 0.0, 0.0));
            assert_eq!(bounds_of(x_neg.value), (2.0, 3.0));
            assert_eq!(bounds_of(x_neg.deriv), (-7.0, -7.0));
            // Zero-containing sign (including the exact point [0, 0]):
            // two-sided value hull, entire-line tangent.
            let straddle = Real::copysign(di(2.0, 3.0, 7.0, 7.0), di(-1.0, 1.0, 0.0, 0.0));
            assert_eq!(bounds_of(straddle.value), (-3.0, 3.0));
            assert_eq!(
                bounds_of(straddle.deriv),
                (f64::NEG_INFINITY, f64::INFINITY)
            );
            let at_zero = Real::copysign(di(2.0, 3.0, 7.0, 7.0), di(0.0, 0.0, 0.0, 0.0));
            assert_eq!(bounds_of(at_zero.value), (-3.0, 3.0));
            // Straddling x with definite sign: abs′ hulls to [−1, 1].
            let x_straddle = Real::copysign(di(-1.0, 2.0, 7.0, 7.0), di(1.0, 1.0, 0.0, 0.0));
            assert_eq!(bounds_of(x_straddle.value), (0.0, 2.0));
            assert_eq!(bounds_of(x_straddle.deriv), (-7.0, 7.0));
        }

        /// The decision door's tangent at `Dual<Interval>`: the read
        /// arm's tangent when the decision is decided, the HULL of both
        /// when it is not — the tie-region subgradient convention, not
        /// `copysign_kink`'s entire line.
        #[test]
        fn select_le_zero_tangent_decides_or_hulls() {
            let (a, b) = (di(2.0, 3.0, 7.0, 7.0), di(-9.0, -8.0, -1.0, -1.0));
            let le = Real::select_le_zero(di(-2.0, -1.0, 0.0, 0.0), a, b);
            assert_eq!(bounds_of(le.value), (2.0, 3.0));
            assert_eq!(bounds_of(le.deriv), (7.0, 7.0));
            let gt = Real::select_le_zero(di(1.0, 2.0, 0.0, 0.0), a, b);
            assert_eq!(bounds_of(gt.value), (-9.0, -8.0));
            assert_eq!(bounds_of(gt.deriv), (-1.0, -1.0));
            // The point tie decides, on the `when_le` side.
            let tie = Real::select_le_zero(di(0.0, 0.0, 0.0, 0.0), a, b);
            assert_eq!(bounds_of(tie.value), (2.0, 3.0));
            assert_eq!(bounds_of(tie.deriv), (7.0, 7.0));
            // Undecided: both channels hull, and the tangent stays
            // FINITE — the door's jump is in its candidates, whose
            // difference is enclosed, not in a factor of unbounded
            // slope the way `copysign`'s sign flip is.
            let hull = Real::select_le_zero(di(-1.0, 1.0, 0.0, 0.0), a, b);
            assert_eq!(bounds_of(hull.value), (-9.0, 3.0));
            assert_eq!(bounds_of(hull.deriv), (-1.0, 7.0));
            // The DECISION's own tangent is discarded, poisoned or not.
            let noisy = Real::select_le_zero(di(-2.0, -1.0, f64::NAN, f64::NAN), a, b);
            assert_eq!(bounds_of(noisy.deriv), (7.0, 7.0));
        }

        /// Poison propagates through BOTH channels: a fully-out-of-domain
        /// sqrt empties value and tangent alike; a NaI input stays NaI
        /// through any chain rule.
        #[test]
        fn empty_and_nai_propagate_through_both_channels() {
            // sqrt of a certainly-negative enclosure: value empty, and
            // the tangent d/(r+r) is empty through the division.
            let empty = Dual::variable(Interval::from_f64(-1.0)).sqrt();
            assert!(empty.value.lo().is_nan(), "value lo must be NaN bracket");
            assert!(empty.value.hi().is_nan());
            assert!(empty.deriv.lo().is_nan(), "deriv lo must be NaN bracket");
            assert!(empty.deriv.hi().is_nan());
            // NaI from construction: every op keeps both channels NaI.
            let nai = Dual::variable(Interval::from_f64(f64::NAN));
            let (s, c) = nai.sin_cos();
            for (name, d) in [("sin", s), ("cos", c), ("tan", nai.tan())] {
                assert!(d.value.lo().is_nan(), "{name} value");
                assert!(d.deriv.lo().is_nan(), "{name} deriv");
            }
            // The kink ops too: an empty value poisons min's both
            // channels, and abs of NaI stays NaI in both.
            let clean = di(1.0, 2.0, 1.0, 1.0);
            let poisoned = Real::min(clean, empty);
            assert!(poisoned.value.lo().is_nan());
            assert!(poisoned.deriv.lo().is_nan());
            let poisoned = nai.abs();
            assert!(poisoned.value.lo().is_nan());
            assert!(poisoned.deriv.lo().is_nan());
        }

        /// powi at interval: the value channel is the tight,
        /// poison-preserving pown verbatim ([−1, 2]² = [0, 4], not
        /// repeated multiplication's [−2, 4]) and the n = 0 tangent is
        /// the exact zero point for describable values while poison in
        /// the value channel now poisons BOTH channels (#126 option
        /// (a): the zero is tainted through `powi_zero_deriv_factor`,
        /// never a fresh clean constant).
        #[test]
        fn powi_value_channel_is_interval_pown() {
            let x = di(-1.0, 2.0, 1.0, 1.0);
            let sq = x.powi(2);
            assert_eq!(bounds_of(sq.value), (0.0, 4.0));
            // Tangent: 2·[−1, 2]·[1, 1] = [−2, 4].
            assert_eq!(bounds_of(sq.deriv), (-2.0, 4.0));
            // n = 0: exact zero tangent for a describable value.
            let zero_exp = x.powi(0);
            assert_eq!(bounds_of(zero_exp.value), (1.0, 1.0));
            assert_eq!(bounds_of(zero_exp.deriv), (0.0, 0.0));
            // A poisoned value channel poisons the tangent too (the
            // #126 fix; the pre-fix laundering pinned a clean [0, 0]
            // here — see review_m5_pr1_launder.rs for the flipped pin).
            let empty = Dual::variable(Interval::from_f64(-1.0)).sqrt();
            let poisoned = empty.powi(0);
            assert!(poisoned.value.lo().is_nan(), "empty value survives n = 0");
            assert!(
                poisoned.deriv.lo().is_nan(),
                "empty value must taint the n = 0 tangent"
            );
        }

        /// Decide delegation at `Dual<Interval>`: enclosure semantics on
        /// the value part — sliver-band points stay indeterminate,
        /// decoration poison refuses (even reached through dual
        /// arithmetic), and adversarial tangents (huge, even NaI) never
        /// affect a cleanly classifiable value.
        #[test]
        fn decide_delegates_to_the_value_enclosure() {
            let band = band_1e9();
            // Definite value, adversarial tangents.
            let nai_tangent = Dual::new(
                Interval::from_bounds(1.0, 2.0),
                Interval::from_f64(f64::NAN),
            );
            assert_eq!(
                nai_tangent.sign_within(band).map(|d| d.sign),
                Ok(Sign::Positive)
            );
            let huge_tangent = di(1.0, 2.0, -1e300, 1e300);
            assert_eq!(
                huge_tangent.sign_within(band).map(|d| d.sign),
                Ok(Sign::Positive)
            );
            // A sliver-band point value is indeterminate whatever rides
            // along, carrying the ENCLOSURE diagnostic of the value part.
            let sliver = di(5e-9, 5e-9, 1e300, 1e300);
            let err = sliver
                .sign_within(band)
                .expect_err("sliver point must stay indeterminate");
            assert_eq!(err.margin, MarginDiag::enclosure(5e-9, 5e-9));
            // A straddling value is indeterminate (subdivision's cue).
            let straddle = di(-1.0, 1.0, 0.0, 0.0);
            assert!(straddle.sign_within(band).is_err());
            // Decoration poison in the VALUE channel refuses to branch,
            // even after flowing through dual arithmetic to a decisively
            // positive enclosure — the decoration channel works through
            // the wrapper.
            let clamped = Dual::variable(Interval::from_bounds(-1.0, 4.0)).sqrt()
                + Dual::constant(Interval::one());
            assert_eq!(bounds_of(clamped.value), (1.0, 3.0));
            let err = clamped
                .sign_within(band)
                .expect_err("Trv-decorated value must refuse to classify");
            assert_eq!(err.margin, MarginDiag::INVALID);
        }

        /// THE contract at interval type: the dual's value channel is
        /// bit-identical (as an enclosure) to the plain-Interval run of
        /// the same pipeline.
        #[test]
        fn value_channel_bit_identical_to_plain_interval() {
            fn pipeline<T: Real>(x: T) -> T {
                let (s, c) = (x * T::pi() + T::one()).sin_cos();
                let h = (s * s + c * c).sqrt();
                Real::atan2(h, x.abs() + T::from_f64(0.5)).powi(3) / T::from_f64(7.0)
            }
            for seed in [0.0, 1.5e-9, -3.25, 1234.5] {
                let plain = pipeline(Interval::from_f64(seed));
                let dual = pipeline(Dual::variable(Interval::from_f64(seed)));
                assert_eq!(
                    (dual.value.lo().to_bits(), dual.value.hi().to_bits()),
                    (plain.lo().to_bits(), plain.hi().to_bits()),
                    "pipeline({seed})"
                );
            }
        }

        /// Composition smoke at `Dual<Interval>`: the derivative
        /// enclosure and an independently-computed analytic-derivative
        /// enclosure both bracket the true d/dθ, so they must intersect
        /// (a wrong chain rule shifts the dual enclosure by O(1) and
        /// breaks this); the centered case has exactly-zero true
        /// derivative, which the enclosure must contain.
        #[test]
        fn circle_distance_derivative_enclosure() {
            for theta in [0.3, 1.2, -2.5] {
                let t = Interval::from_f64(theta);
                let (r, cx, cy) = (
                    Interval::from_f64(2.0),
                    Interval::from_f64(0.5),
                    Interval::from_f64(-0.3),
                );
                let dual = circle_distance(
                    Dual::variable(t),
                    Dual::constant(r),
                    Dual::constant(cx),
                    Dual::constant(cy),
                );
                let analytic = circle_distance_dtheta(t, r, cx, cy);
                let (dlo, dhi) = bounds_of(dual.deriv);
                let (alo, ahi) = bounds_of(analytic);
                assert!(
                    dlo <= ahi && alo <= dhi,
                    "θ = {theta}: dual deriv [{dlo}, {dhi}] and analytic \
                     [{alo}, {ahi}] must both bracket the true derivative"
                );
                assert!(dhi - dlo < 1e-9, "θ = {theta}: enclosure too wide");
            }
            // Distance from the circle's own center is constantly r:
            // the true derivative is exactly 0 and must be enclosed.
            let dual = circle_distance(
                Dual::variable(Interval::from_f64(0.7)),
                Dual::constant(Interval::from_f64(2.0)),
                Dual::constant(Interval::zero()),
                Dual::constant(Interval::zero()),
            );
            let (dlo, dhi) = bounds_of(dual.deriv);
            assert!(
                dlo <= 0.0 && 0.0 <= dhi,
                "constant-distance derivative enclosure [{dlo}, {dhi}] must contain 0"
            );
            assert!(dhi - dlo < 1e-12);
        }

        /// Regression (review: the dependency problem this whole type
        /// exists to survive). Over a value enclosure that straddles zero,
        /// atan's derivative denominator `1 + a²` must be squared *tightly*
        /// (`powi(2)`, the backend's dedicated integer power), not by
        /// dependent multiplication:
        /// `a·a` over `[−1, 1.1]` returns `[−1.1, 1.21]`, so `1 + a·a`
        /// straddles zero and the division blows the derivative enclosure
        /// to `[−∞, ∞]`. With the tight square `a² = [0, 1.21] ≥ 0`, hence
        /// `1 + a² ≥ 1`, so d/da atan over the box `[−1, 1.1]` with unit
        /// tangent is a bounded enclosure ⊂ `[0.4, 1.1]` (true range
        /// `[1/2.21, 1] ≈ [0.4525, 1]`). atan2's `x² + y²` shares the fix;
        /// this pins the representative case.
        #[test]
        fn atan_derivative_enclosure_bounded_over_straddling_box() {
            let a = Dual::new(Interval::from_bounds(-1.0, 1.1), Interval::one());
            let (dlo, dhi) = bounds_of(a.atan().deriv);
            assert!(
                dlo.is_finite() && dhi.is_finite(),
                "atan' enclosure [{dlo}, {dhi}] must be finite \
                 (dependent a·a would give [−∞, ∞])"
            );
            assert!(
                0.4 <= dlo && dhi <= 1.1,
                "atan' enclosure [{dlo}, {dhi}] must lie within [0.4, 1.1]"
            );
        }

        /// The generic consumer at `DualInterval`: 3-4-5 exact in the
        /// value channel, tangent 0.6 enclosed tightly.
        #[test]
        fn generic_hypotenuse_at_dual_interval() {
            let h = hypotenuse(
                Dual::variable(Interval::from_f64(3.0)),
                Dual::constant(Interval::from_f64(4.0)),
            );
            assert_eq!(bounds_of(h.value), (5.0, 5.0));
            let (dlo, dhi) = bounds_of(h.deriv);
            assert!(
                dlo <= 0.6 && 0.6 <= dhi,
                "tangent [{dlo}, {dhi}] must enclose 0.6"
            );
            assert!(dhi - dlo < 1e-15);
        }
    }

    /// **What the 2026-08-19 ruling actually returns.** Every row here pins
    /// the *value* of the bracket, not its existence: each one fails if
    /// [`Bounds`] for [`Dual`] is ever widened to see the tangent, or
    /// narrowed away from the base scalar's own bracket.
    mod bracket {
        use super::*;

        /// Tangents chosen to be maximally hostile to any implementation
        /// that reads them: poison, both infinities, both zeros, and a
        /// value that would dominate any hull.
        const HOSTILE_TANGENTS: [f64; 7] = [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            -0.0,
            1e308,
            -1e308,
        ];

        /// The bracket IS the value channel, bit for bit, whatever the
        /// tangent is. Red under any tangent-reading definition: a hull
        /// of the two channels returns NaN for the `f64::NAN` tangent and
        /// ±∞ for the infinite ones, none of which is the value.
        #[test]
        fn bracket_is_the_value_channel_bitwise_and_ignores_the_tangent() {
            for value in [0.0, -0.0, 1.0, -2.5, f64::MIN_POSITIVE, 1e308] {
                for deriv in HOSTILE_TANGENTS {
                    let d = Dual64::new(value, deriv);
                    assert_eq!(
                        crate::test_support::RawEnds::lo(d).to_bits(),
                        value.to_bits(),
                        "lo() must be the value channel bit for bit \
                         (value {value}, tangent {deriv})"
                    );
                    assert_eq!(
                        crate::test_support::RawEnds::hi(d).to_bits(),
                        value.to_bits(),
                        "hi() must be the value channel bit for bit \
                         (value {value}, tangent {deriv})"
                    );
                }
            }
        }

        /// A poisoned value channel surfaces as NaN from BOTH accessors —
        /// the [`Bounds`] poison convention, inherited from `f64` rather
        /// than re-implemented. A clean tangent does not launder it.
        #[test]
        fn poisoned_value_surfaces_as_nan_from_both_accessors() {
            let d = Dual64::new(f64::NAN, 1.0);
            assert!(
                crate::test_support::RawEnds::lo(d).is_nan(),
                "lo() must surface value poison"
            );
            assert!(
                crate::test_support::RawEnds::hi(d).is_nan(),
                "hi() must surface value poison"
            );
        }

        /// At `Dual<f64>` the bracket is DEGENERATE: `lo == hi`. Red if
        /// the impl ever widens the dual's bracket by any amount.
        #[test]
        fn dual64_bracket_is_a_point() {
            for value in [0.0, 1.0, -3.75, 1e-300, 1e300] {
                for deriv in HOSTILE_TANGENTS {
                    let d = Dual64::new(value, deriv);
                    assert_eq!(
                        crate::test_support::RawEnds::lo(d).to_bits(),
                        crate::test_support::RawEnds::hi(d).to_bits(),
                        "the dual bracket must be a point (value {value}, \
                         tangent {deriv})"
                    );
                }
            }
        }

        /// The justification, executed: after a real `Real`-generic
        /// computation, the dual run's bracket is bit-identical to the
        /// `f64` run's — which is the ONLY reason this impl is allowed to
        /// exist (D9's value-channel contract). Red if the impl stops
        /// delegating to the base scalar, and red if the value channel
        /// ever stops being the plain-`f64` computation.
        #[test]
        fn bracket_after_a_computation_is_the_f64_runs_bracket() {
            let plain = hypotenuse(3.0_f64, 4.0_f64);
            let dual = hypotenuse(Dual64::variable(3.0), Dual64::constant(4.0));
            assert_eq!(
                crate::test_support::RawEnds::lo(dual).to_bits(),
                crate::test_support::RawEnds::lo(plain).to_bits(),
                "the dual run's bracket must be the f64 run's, bit for bit"
            );
            assert_eq!(
                crate::test_support::RawEnds::hi(dual).to_bits(),
                crate::test_support::RawEnds::hi(plain).to_bits()
            );
            assert!(
                (dual.deriv - 0.6).abs() < 1e-15,
                "and the tangent is still there to be read off the field"
            );
        }

        /// At `Dual<Interval>` the bracket is the VALUE ENCLOSURE's own
        /// endpoints — not a point, and not touched by an unbounded
        /// tangent (E9: tangent poison never refuses). Red if the impl
        /// hulls the channels together: `[−∞, ∞]` would swallow `[−1, 2]`.
        #[test]
        fn dual_interval_bracket_is_the_value_enclosure() {
            use crate::interval::Interval;
            let d = Dual::new(
                Interval::from_bounds(-1.0, 2.0),
                Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY),
            );
            assert_eq!(
                (
                    crate::test_support::RawEnds::lo(d),
                    crate::test_support::RawEnds::hi(d)
                ),
                (-1.0, 2.0),
                "the bracket must be the value enclosure, tangent ignored"
            );
        }
    }

    /// **Slots** (module docs, "Slots"): slot `i` of a K-slot dual is the
    /// one-slot dual carrying slot `i`'s tangents, value and tangent bit
    /// for bit, through every formula and ON every kink.
    mod slots {
        use super::super::{CompiledSlotCount, SlotCount, Slots, Tangent, TangentSlot};
        use super::*;

        /// Every operation as a function of three duals (unused
        /// arguments ignored), at one tangent type: the same list at one
        /// slot and at K, so the two are compared op for op.
        type Op<T, D> = (
            &'static str,
            fn(Dual<T, D>, Dual<T, D>, Dual<T, D>) -> Dual<T, D>,
        );

        fn ops<T: KinkJacobian, D: Tangent<T>>() -> Vec<Op<T, D>> {
            vec![
                ("add", |a, b, _| a + b),
                ("sub", |a, b, _| a - b),
                ("mul", |a, b, _| a * b),
                ("div", |a, b, _| a / b),
                ("neg", |a, _, _| -a),
                ("sqrt", |a, _, _| a.sqrt()),
                ("abs", |a, _, _| a.abs()),
                ("floor", |a, _, _| a.floor()),
                ("copysign", |a, b, _| a.copysign(b)),
                ("select_le_zero", |a, b, c| a.select_le_zero(b, c)),
                // `a + b − b` holds `a`'s value, so the two never part.
                ("meet_readings", |a, b, _| {
                    Real::meet_readings(a, || a + b - b)
                }),
                ("powi(0)", |a, _, _| a.powi(0)),
                ("powi(3)", |a, _, _| a.powi(3)),
                ("powi(-2)", |a, _, _| a.powi(-2)),
                ("powi(MIN)", |a, _, _| a.powi(i32::MIN)),
                ("sin", |a, _, _| a.sin()),
                ("cos", |a, _, _| a.cos()),
                ("less_sin", |a, _, _| a.less_sin()),
                ("tan", |a, _, _| a.tan()),
                ("asin", |a, _, _| a.asin()),
                ("acos", |a, _, _| a.acos()),
                ("atan", |a, _, _| a.atan()),
                ("atan2", |a, b, _| a.atan2(b)),
                ("min", |a, b, _| a.min(b)),
                ("max", |a, b, _| a.max(b)),
                ("difference_dot", |a, b, c| {
                    Real::difference_dot([a, b, c], [b, c, a], [c, a, b])
                }),
                ("quartic_sign_algebra", |a, b, c| {
                    Real::quartic_sign_algebra(a, b, c)[1]
                }),
            ]
        }

        /// The K-slot duals `(a, b, c)` with slot `i`'s tangents
        /// `ta[i]`, `tb[i]`, `tc[i]`, against each slot's one-slot
        /// triple: every op, every slot, by `bits`.
        fn agree<T: KinkJacobian, const K: usize, B: PartialEq + core::fmt::Debug>(
            values: [T; 3],
            tangents: [[T; K]; 3],
            bits: impl Fn(T) -> B,
            at: &str,
        ) where
            SlotCount<K>: CompiledSlotCount,
        {
            agree_over(ops(), ops(), values, tangents, bits, at);
        }

        /// [`agree`] over a given list of operations, at one slot and at K.
        fn agree_over<T: KinkJacobian, const K: usize, B: PartialEq + core::fmt::Debug>(
            one_slot: Vec<Op<T, T>>,
            k_slots: Vec<Op<T, Slots<T, K>>>,
            values: [T; 3],
            tangents: [[T; K]; 3],
            bits: impl Fn(T) -> B,
            at: &str,
        ) where
            SlotCount<K>: CompiledSlotCount,
        {
            let many = |j: usize| Dual::new(values[j], Slots(tangents[j]));
            for ((name, f1), (_, fk)) in one_slot.into_iter().zip(k_slots) {
                let got = fk(many(0), many(1), many(2));
                for slot in (0..K).map(TangentSlot) {
                    let one = |j: usize| Dual::new(values[j], tangents[j][slot.0]);
                    let want = f1(one(0), one(1), one(2));
                    assert_eq!(
                        (bits(got.value), bits(got.slot(slot).unwrap())),
                        (bits(want.value), bits(want.deriv)),
                        "{name} at {at}, slot {} of {K}",
                        slot.0
                    );
                }
            }
        }

        /// An enclosure as the words two runs are compared by: its bounds'
        /// bits and its decoration.
        fn interval_words(x: Interval) -> (u64, u64, String) {
            (
                crate::test_support::RawEnds::lo(x).to_bits(),
                crate::test_support::RawEnds::hi(x).to_bits(),
                format!("{:?}", x.decoration()),
            )
        }

        /// Three tangents per argument, distinct in every slot, NaN and
        /// infinities among them: a slot that read another's would show.
        fn f64_tangents<const K: usize>() -> [[f64; K]; 3] {
            let pool = [1.0, -2.5, 0.375, 7.0, -0.0, f64::NAN, 3e300, -1e-300];
            core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 3 * j) % pool.len()]))
        }

        /// **ON every kink, at `f64`**: `abs` and `sqrt` and `floor` and
        /// `powi(0)` at their kinks; `min`/`max` at a tie; the select at
        /// both zeros; `copysign` at both signed zeros; `atan2` at its
        /// cut and at the origin; a NaN value. A kink that chose per
        /// slot, or read a tangent to choose, would part slot `i` from
        /// the one-slot run here.
        #[test]
        fn every_slot_is_its_one_slot_run_on_every_kink_at_f64() {
            let points: [(&str, [f64; 3]); 12] = [
                ("abs/sqrt/select at +0", [0.0, 2.0, -3.0]),
                ("abs/sqrt/select at -0", [-0.0, 2.0, -3.0]),
                ("min/max tie", [1.5, 1.5, 0.25]),
                ("min/max tie at zero", [0.0, -0.0, 4.0]),
                ("floor at an integer", [3.0, 0.5, 2.0]),
                ("copysign at +0 sign", [-2.0, 0.0, 1.0]),
                ("copysign at -0 sign", [2.0, -0.0, 1.0]),
                ("atan2 on its cut, y = +0", [0.0, -1.0, 1.0]),
                ("atan2 on its cut, y = -0", [-0.0, -1.0, 1.0]),
                ("atan2 at the origin", [0.0, 0.0, 1.0]),
                ("a NaN value", [f64::NAN, 1.0, 2.0]),
                ("off every kink", [0.3, -0.7, 2.5]),
            ];
            let bits = f64::to_bits;
            for (at, v) in points {
                agree::<f64, 4, _>(v, f64_tangents(), bits, at);
                agree::<f64, 8, _>(v, f64_tangents(), bits, at);
            }
        }

        /// **ON every kink, at `Interval`**: point zeros, a straddle (the
        /// hull arms), touching and overlapping ties, a sign enclosure
        /// containing zero (`copysign`'s entire line), a decided and an
        /// undecided select, a `Trv`-decorated value (the decoration cap
        /// every slot is settled by), empty. Compared by the bounds' bits
        /// and the decoration.
        #[test]
        fn every_slot_is_its_one_slot_run_on_every_kink_at_interval() {
            let iv = Interval::from_bounds;
            let trv = iv(-1.0, 4.0).sqrt();
            let points: [(&str, [Interval; 3]); 9] = [
                ("point zero", [iv(0.0, 0.0), iv(2.0, 2.0), iv(-3.0, -3.0)]),
                ("a straddle", [iv(-1.0, 1.0), iv(-2.0, 0.5), iv(0.5, 1.0)]),
                ("a touching tie", [iv(1.0, 2.0), iv(2.0, 3.0), iv(1.0, 1.0)]),
                ("an equal tie", [iv(1.0, 2.0), iv(1.0, 2.0), iv(0.0, 1.0)]),
                ("separated", [iv(1.0, 2.0), iv(3.0, 4.0), iv(-2.0, -1.0)]),
                (
                    "negative sign",
                    [iv(2.0, 3.0), iv(-2.0, -1.0), iv(1.0, 2.0)],
                ),
                ("integer step", [iv(0.5, 1.5), iv(1.0, 1.0), iv(0.0, 0.0)]),
                ("a Trv value", [trv, iv(1.0, 2.0), iv(-1.0, 1.0)]),
                (
                    "empty",
                    [Interval::from_f64(f64::NAN), iv(1.0, 2.0), iv(0.5, 0.75)],
                ),
            ];
            let pool = [
                iv(1.0, 1.0),
                iv(-2.0, 3.0),
                iv(0.25, 0.5),
                iv(-7.0, -6.0),
                iv(0.0, 0.0),
                trv,
                iv(-1e300, 1e300),
                iv(2.0, 2.0),
            ];
            fn ts<const K: usize>(pool: &[Interval; 8]) -> [[Interval; K]; 3] {
                core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 3 * j) % 8]))
            }
            let bits = interval_words;
            for (at, v) in points {
                agree::<Interval, 4, _>(v, ts(&pool), bits, at);
                agree::<Interval, 8, _>(v, ts(&pool), bits, at);
            }
        }

        proptest! {
            /// Off the kinks too, at `f64`: every op, every slot of four,
            /// against its one-slot run (a counterexample search).
            #[test]
            fn every_slot_is_its_one_slot_run_at_random_points(
                v in proptest::array::uniform3(-1.0e3..1.0e3f64),
                t in proptest::array::uniform3(proptest::array::uniform4(-10.0..10.0f64)),
            ) {
                agree::<f64, 4, _>(v, t, f64::to_bits, "a random point");
            }
        }

        /// **The span locator at K slots**: the hull of two duals hulls
        /// slot `i` of one with slot `i` of the other, as the one-slot
        /// hull of those two tangents does; a clip keeps every slot; and
        /// a dual is a plain constant only with every slot exactly zero,
        /// whichever slot moves. Red under a hull that reads the other
        /// operand's slot 0 in every slot, and under a constant test
        /// that reads the first slot alone.
        #[test]
        fn the_span_hull_and_the_plain_constant_read_every_slot() {
            use crate::spline::SpanLocate;
            let iv = Interval::from_bounds;
            let bits = |x: Interval| {
                (
                    crate::test_support::RawEnds::lo(x).to_bits(),
                    crate::test_support::RawEnds::hi(x).to_bits(),
                )
            };
            let ta = [iv(1.0, 2.0), iv(-3.0, -2.0), iv(0.0, 0.0), iv(5.0, 7.0)];
            let tb = [iv(4.0, 5.0), iv(0.5, 1.0), iv(-1.0, -1.0), iv(6.0, 6.5)];
            let (va, vb) = (iv(0.0, 1.0), iv(2.0, 3.0));
            let hull = Dual::new(va, Slots(ta)).enclosure_hull(Dual::new(vb, Slots(tb)));
            let clip = Dual::new(va, Slots(ta)).clip_to(0.25, 0.5);
            for (i, (a, b)) in ta.into_iter().zip(tb).enumerate() {
                let one = Dual::new(va, a).enclosure_hull(Dual::new(vb, b));
                assert_eq!(
                    (bits(hull.value), bits(hull.slot(TangentSlot(i)).unwrap())),
                    (bits(one.value), bits(one.deriv)),
                    "hull, slot {i}"
                );
                assert_eq!(
                    bits(clip.slot(TangentSlot(i)).unwrap()),
                    bits(a),
                    "clip, slot {i}"
                );
            }
            assert_eq!(
                Dual::<f64, Slots<f64, 4>>::still(2.5).plain_constant(),
                Some(2.5)
            );
            assert_eq!(
                Dual::<Interval, Slots<Interval, 8>>::still(iv(2.5, 2.5)).plain_constant(),
                Some(2.5)
            );
            for i in 0..4 {
                let moved = Dual::<f64, Slots<f64, 4>>::seeded(2.5, TangentSlot(i)).unwrap();
                assert_eq!(moved.plain_constant(), None, "f64, slot {i} moves");
            }
            for i in 0..8 {
                let moved =
                    Dual::<Interval, Slots<Interval, 8>>::seeded(iv(2.5, 2.5), TangentSlot(i))
                        .unwrap();
                assert_eq!(moved.plain_constant(), None, "interval, slot {i} moves");
            }
        }

        /// **A tangent is admitted only at the compiled counts, over its
        /// value's own scalar** (module docs, "Slots"): a unit lands in
        /// its slot and nowhere else, a slot past the count is none, and
        /// one slot is `D = T`.
        #[test]
        fn a_seed_lands_in_its_slot_and_a_slot_past_the_count_is_none() {
            let d = Dual::<f64, Slots<f64, 4>>::seeded(2.0, TangentSlot(2)).unwrap();
            let read: Vec<Option<f64>> = (0..5).map(|i| d.slot(TangentSlot(i))).collect();
            assert_eq!(read, [Some(0.0), Some(0.0), Some(1.0), Some(0.0), None]);
            assert!(Dual::<f64, Slots<f64, 4>>::seeded(2.0, TangentSlot(4)).is_none());
            let one = Dual::<f64>::seeded(2.0, TangentSlot(0)).unwrap();
            assert_eq!((one.value, one.deriv), (2.0, 1.0));
            assert!(Dual::<f64>::seeded(2.0, TangentSlot(1)).is_none());
            assert_eq!(<f64 as Tangent<f64>>::SLOTS, 1);
            assert_eq!(<Slots<f64, 8> as Tangent<f64>>::SLOTS, 8);
        }

        /// The formula sites [`ops`] leaves out, but for the harmonic
        /// composite: the span door's hull and clip, and `scale_pow2`,
        /// which a dual takes from the trait's default.
        fn more_ops<T, D>() -> Vec<Op<T, D>>
        where
            T: KinkJacobian + crate::spline::SpanLocate,
            D: Tangent<T>,
        {
            use crate::spline::SpanLocate;
            vec![
                ("enclosure_hull", |a, b, _| a.enclosure_hull(b)),
                ("clip_to", |a, _, _| a.clip_to(-0.5, 0.5)),
                ("scale_pow2", |a, _, _| a.scale_pow2(0.25)),
            ]
        }

        /// The harmonic composite ([`Real::harmonic_belly`]), whose value
        /// is the base scalar's exact form: the costly one of the list.
        fn harmonic<T: KinkJacobian, D: Tangent<T>>() -> Vec<Op<T, D>> {
            vec![("harmonic_belly", |a, b, c| {
                let (zero, one) = (Dual::still(T::zero()), Dual::still(T::one()));
                Real::harmonic_belly(
                    crate::StoredHarmonic {
                        at: [a, b, c],
                        axis: [zero, zero, one],
                        u_ref: [one, zero, zero],
                        semi: (c, b),
                        phase: (a, zero),
                    },
                    [b, c, a],
                    [c, a, b],
                )
            })]
        }

        /// **The sites beside the operation list, slot for slot**: red
        /// under a span hull that hulls slot 0 into every slot, and under
        /// a composite whose tangent is taken from one slot.
        #[test]
        fn the_span_door_and_the_harmonic_composite_agree_slot_for_slot() {
            let bits = f64::to_bits;
            let (off, nan) = ([0.3, -0.7, 2.5], [f64::NAN, 1.0, 2.0]);
            agree_over::<f64, 4, _>(more_ops(), more_ops(), off, f64_tangents(), bits, "f64");
            agree_over::<f64, 8, _>(more_ops(), more_ops(), nan, f64_tangents(), bits, "NaN");
            agree_over::<f64, 4, _>(harmonic(), harmonic(), off, f64_tangents(), bits, "f64");
            let iv = Interval::from_bounds;
            let pool = [
                iv(1.0, 1.0),
                iv(-2.0, 3.0),
                iv(0.25, 0.5),
                iv(-7.0, -6.0),
                iv(0.0, 0.0),
                iv(-1.0, 4.0).sqrt(),
                iv(-1e300, 1e300),
                iv(2.0, 2.0),
            ];
            let bits = interval_words;
            let t4: [[Interval; 4]; 3] =
                core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 3 * j) % 8]));
            let t8: [[Interval; 8]; 3] =
                core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 3 * j) % 8]));
            let apart = [iv(0.25, 0.375), iv(-0.75, -0.5), iv(2.0, 2.5)];
            let straddle = [iv(-1.0, 1.0), iv(-2.0, 0.5), iv(0.5, 1.0)];
            agree_over::<Interval, 4, _>(more_ops(), more_ops(), apart, t4, bits, "apart");
            agree_over::<Interval, 8, _>(more_ops(), more_ops(), straddle, t8, bits, "a straddle");
        }

        /// **A poisoned tangent stays in its slot, at `Interval`**: an
        /// empty and a NaI tangent among clean ones, through every
        /// operation on and off the kinks. Red under a hull or a settle
        /// that reads another slot.
        #[test]
        fn an_empty_or_nai_tangent_stays_in_its_own_slot_at_interval() {
            let iv = Interval::from_bounds;
            let empty = iv(-4.0, -1.0).sqrt();
            let nai = Interval::from_f64(f64::NAN);
            assert!(
                crate::test_support::RawEnds::lo(empty).is_nan()
                    && crate::test_support::RawEnds::lo(nai).is_nan()
            );
            let pool = [
                iv(1.0, 1.0),
                empty,
                iv(0.25, 0.5),
                nai,
                iv(0.0, 0.0),
                iv(-7.0, -6.0),
                iv(f64::NEG_INFINITY, f64::INFINITY),
                iv(2.0, 2.0),
            ];
            let bits = interval_words;
            for (at, v) in [
                ("a straddle", [iv(-1.0, 1.0), iv(-2.0, 0.5), iv(0.5, 1.0)]),
                ("separated", [iv(1.0, 2.0), iv(3.0, 4.0), iv(-2.0, -1.0)]),
                ("point zero", [iv(0.0, 0.0), iv(2.0, 2.0), iv(-3.0, -3.0)]),
            ] {
                let t4: [[Interval; 4]; 3] =
                    core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 3 * j) % 8]));
                let t8: [[Interval; 8]; 3] =
                    core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 5 * j) % 8]));
                agree::<Interval, 4, _>(v, t4, bits, at);
                agree::<Interval, 8, _>(v, t8, bits, at);
                agree_over::<Interval, 8, _>(more_ops(), more_ops(), v, t8, bits, at);
            }
        }

        /// **A kink's decoration cap settles every slot**: a decided kink
        /// whose deciding value is `Trv` (a sign-definite `Trv` sign under
        /// `copysign`, a `Trv` decision above and below zero under the
        /// select, a `Trv` winner under `min`/`max`) over tangents that
        /// are all `Com`, so the cap is the only thing that lowers a slot.
        /// Red under a settle applied to slot 0 alone.
        #[test]
        fn a_trv_deciding_value_caps_every_slot_of_a_decided_kink() {
            let iv = Interval::from_bounds;
            let trv = iv(-1.0, 4.0).sqrt() + iv(1.0, 1.0);
            assert_eq!(format!("{:?}", trv.decoration()), "Trv");
            assert!(
                crate::test_support::RawEnds::lo(trv) >= 1.0,
                "sign-definite"
            );
            let pool = [
                iv(1.0, 1.0),
                iv(-2.0, 3.0),
                iv(0.25, 0.5),
                iv(-7.0, -6.0),
                iv(0.0, 0.0),
                iv(4.0, 5.0),
                iv(-1.0, 1.0),
                iv(2.0, 2.0),
            ];
            let bits = interval_words;
            for (at, v) in [
                ("a definite Trv sign", [iv(2.0, 3.0), trv, iv(1.0, 2.0)]),
                (
                    "a Trv decision above zero",
                    [trv, iv(5.0, 6.0), iv(-2.0, -1.0)],
                ),
                (
                    "a Trv decision below zero",
                    [-trv, iv(-6.0, -5.0), iv(1.0, 2.0)],
                ),
            ] {
                let t4: [[Interval; 4]; 3] =
                    core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 3 * j) % 8]));
                let t8: [[Interval; 8]; 3] =
                    core::array::from_fn(|j| core::array::from_fn(|i| pool[(i + 3 * j) % 8]));
                agree::<Interval, 4, _>(v, t4, bits, at);
                agree::<Interval, 8, _>(v, t8, bits, at);
            }
        }

        /// **A site that selects by the tangent**: a spline's
        /// weights are "one plain constant" (`Weights::constant`, which
        /// picks the polynomial basis over the rational one) only where
        /// no weight moves in any slot. A four-slot build with a weight
        /// moving in slot 1 alone answers `None`; the one-slot build
        /// seeded on slot 0's parameter, where that weight is still,
        /// answers the constant. So through `SpanLocate::plain_constant`'s
        /// readers slot `i` of a K-slot build need not be the one-slot
        /// build seeded on parameter `i`. It pins PRESENT behaviour; red under a
        /// `plain_constant` that decides on the value alone.
        #[test]
        fn a_weight_moving_in_another_slot_changes_the_basis_a_k_slot_build_takes() {
            use crate::spline::Weights;
            let one = Weights::new(vec![Dual64::constant(1.0); 3]).unwrap();
            let mut moving = vec![crate::Dual64x4::still(1.0); 3];
            moving[1] = crate::Dual64x4::seeded(1.0, TangentSlot(1)).unwrap();
            let many = Weights::new(moving).unwrap();
            assert_eq!(one.constant(), Some(1.0));
            assert_eq!(many.constant(), None);
        }

        /// **A value held while its tangent is read elsewhere**: the
        /// value is `exact`'s, and `read` gives the tangent in each slot
        /// that a member of `by` moves in, a NaN one among them, and in no
        /// other. `read` is not run where nothing moves, nor at `f64`. A
        /// symbol over a dual is `read` whole where something moves.
        #[test]
        fn a_value_moves_as_read_only_in_the_slots_that_move_it() {
            use crate::spline::SpanLocate;
            use crate::{Dual64x4, Sym};
            let of = |v: f64, d: [f64; 4]| Dual::<f64, _>::new(v, Slots(d));
            let exact = of(1.0, [1.0, 2.0, 3.0, 4.0]);
            let read = of(9.0, [10.0, 20.0, 30.0, 40.0]);
            let by = [
                of(5.0, [0.0, 1.0, -0.0, 0.0]),
                of(5.0, [0.0, 0.0, 0.0, f64::NAN]),
            ];
            let [got] = Dual64x4::moving_as([exact], &by, || [read]);
            assert_eq!((got.value, got.deriv.0), (1.0, [1.0, 20.0, 3.0, 40.0]));
            let [got] = Dual64x4::read_exactly([exact], || [read]);
            assert_eq!((got.value, got.deriv.0), (1.0, read.deriv.0));
            let unread = || -> [Dual64x4; 1] { panic!("nothing moves") };
            let [got] = Dual64x4::moving_as([exact], &[Dual64x4::still(5.0)], unread);
            assert_eq!(got.deriv.0, exact.deriv.0);
            assert_eq!(
                f64::moving_as([1.0], &[5.0], || panic!("no tangent")),
                [1.0]
            );
            use crate::test_support::RawEnds as _;
            let one = Interval::one();
            let moving_as = Interval::moving_as([one], &[one], || panic!("no tangent"));
            let read_exactly = Interval::read_exactly([one], || panic!("no tangent"));
            for [x] in [moving_as, read_exactly] {
                assert_eq!((x.lo(), x.hi()), (1.0, 1.0));
            }

            let sym = |x: Dual64| Sym::opaque(x);
            let (a, b) = (sym(Dual64::constant(1.0)), sym(Dual64::new(1.0, 3.0)));
            let rate = |by: Dual64| Sym::moving_as([a], &[sym(by)], || [b])[0].value().deriv;
            assert_eq!(
                [rate(Dual64::constant(5.0)), rate(Dual64::variable(5.0))],
                [0.0, 3.0]
            );
            assert_eq!(Sym::read_exactly([a], || [b])[0].value().deriv, 3.0);
        }

        /// **A value is a plain constant only with every slot exactly
        /// zero**: one moving slot, wherever it is, is no constant. Red
        /// under a read of slot 0 alone.
        #[test]
        fn a_dual_moving_in_any_one_slot_is_no_plain_constant() {
            use crate::spline::SpanLocate;
            let still = Dual::<f64, Slots<f64, 4>>::still(2.5);
            assert_eq!(still.plain_constant(), Some(2.5));
            for slot in (0..4).map(TangentSlot) {
                let moving = Dual::<f64, Slots<f64, 4>>::seeded(2.5, slot).unwrap();
                assert_eq!(moving.plain_constant(), None, "slot {}", slot.0);
                let nan = moving * Dual::still(f64::NAN);
                assert_eq!(nan.plain_constant(), None, "a NaN slot {}", slot.0);
            }
            let last =
                Dual::<Interval, Slots<Interval, 8>>::seeded(Interval::one(), TangentSlot(7));
            assert_eq!(last.unwrap().plain_constant(), None);
        }
    }

    /// **A dual over an enclosure squares a frame through its base**: at `Dual<Interval>`, over a box with a live tangent, each
    /// entry's value is `Interval::square_frame`'s bit for bit (the
    /// centered form, which differs from the plain squaring's value
    /// somewhere on this box), and its tangent is the plain squaring's
    /// dual tangent bit for bit, which a central difference of the `f64`
    /// squaring at the box's midpoint agrees with. Red with the plain
    /// value kept, or a zero tangent.
    ///
    /// The box is narrow on purpose: the centred form and the plain
    /// evaluation part on every entry at a half-width of `1e-12`, on
    /// one entry of nine at `0.05` and on none from `0.2` up, so a wider
    /// box would leave the value assertion nothing to tell apart.
    #[test]
    fn a_dual_over_an_enclosure_squares_a_frame_through_its_base() {
        let w0 = [0.3, -0.4, 0.86];
        let u0 = [0.9, 0.2, 0.1];
        let (dw, du) = ([0.7, 0.1, -0.2], [-0.3, 0.5, 0.4]);
        let r = 1e-7;
        let boxed = |x: f64| Interval::from_bounds(x - r, x + r);
        let at = |p: [f64; 3], d: [f64; 3]| {
            core::array::from_fn::<_, 3, _>(|i| Dual::new(boxed(p[i]), Interval::from_f64(d[i])))
        };
        let (w, u) = (at(w0, dw), at(u0, du));
        let dual = <Dual<Interval> as Real>::square_frame(w, u).expect("an enclosure answers");
        let base = Interval::square_frame(w0.map(boxed), u0.map(boxed)).expect("the base answers");
        let plain = crate::linalg::squared_columns(w, u);
        let bits = |x: Interval| {
            (
                crate::test_support::RawEnds::lo(x).to_bits(),
                crate::test_support::RawEnds::hi(x).to_bits(),
            )
        };
        let step = 1e-6;
        let shifted = |s: f64| {
            let m = |p: [f64; 3], d: [f64; 3]| core::array::from_fn(|i| p[i] + s * d[i]);
            crate::linalg::squared_columns(m(w0, dw), m(u0, du))
        };
        let (ahead, behind) = (shifted(step), shifted(-step));
        let mut narrowed = false;
        for c in 0..3 {
            for k in 0..3 {
                let (d, p) = (dual[c][k], plain[c][k]);
                assert_eq!(bits(d.value), bits(base[c][k]), "value [{c}][{k}]");
                assert_eq!(bits(d.deriv), bits(p.deriv), "tangent [{c}][{k}]");
                narrowed |= bits(d.value) != bits(p.value);
                let fd = (ahead[c][k] - behind[c][k]) / (2.0 * step);
                let mid = 0.5
                    * (crate::test_support::RawEnds::lo(d.deriv)
                        + crate::test_support::RawEnds::hi(d.deriv));
                assert!(
                    (fd - mid).abs() < 1e-6,
                    "tangent [{c}][{k}]: {mid} against a difference {fd}"
                );
            }
        }
        assert!(
            narrowed,
            "the base's enclosure is the plain value everywhere"
        );
        let tangent_lives = dual
            .iter()
            .flatten()
            .any(|d| crate::test_support::RawEnds::lo(d.deriv).abs() > 1e-3);
        assert!(tangent_lives, "the frame's tangent is not zero");
    }

    /// **A dual over an enclosure meets two readings through its base**:
    /// `x³ − x` over a box, `x` with a live tangent, read as
    /// `(x − 1)·x·(x + 1)` and as `x³ − x`. The value is `Interval`'s meet,
    /// bounds and decoration, narrower than either reading; the tangent is
    /// the first reading's, which is not the second's, whichever is first.
    /// At `Dual64` the first reading answers alone, a tangent of `−0.0` with
    /// its sign, and the second is never built. Red where the dual keeps the
    /// first reading's value, or answers another tangent.
    #[test]
    fn a_dual_over_an_enclosure_meets_two_readings_through_its_base() {
        use crate::test_support::RawEnds;
        fn factored<T: Real>(x: T) -> T {
            (x - T::one()) * x * (x + T::one())
        }
        fn expanded<T: Real>(x: T) -> T {
            x.powi(3) - x
        }
        let words = |x: Interval| {
            let (lo, hi) = (RawEnds::lo(x).to_bits(), RawEnds::hi(x).to_bits());
            (lo, hi, format!("{:?}", x.decoration()))
        };
        let width = |x: Interval| RawEnds::hi(x) - RawEnds::lo(x);
        let boxed = Interval::from_bounds(0.45, 0.65);
        let x = Dual::new(boxed, Interval::from_f64(0.7));
        let (f, e) = (factored(x), expanded(x));
        assert_ne!(words(f.deriv), words(e.deriv), "the two tangents part");
        let base = Interval::meet_readings(factored(boxed), || expanded(boxed));
        assert!(width(base) < width(f.value).min(width(e.value)));
        for (first, second) in [(f, e), (e, f)] {
            let met = Real::meet_readings(first, || second);
            assert_eq!(words(met.value), words(base), "the value is the base's");
            assert_eq!(
                words(met.deriv),
                words(first.deriv),
                "the tangent is first's"
            );
        }
        for tangent in [0.7, -0.0] {
            let at = Dual::new(0.5, tangent);
            let point = Real::meet_readings(at, || panic!("a point meets nothing"));
            assert_eq!(
                (point.value.to_bits(), point.deriv.to_bits()),
                (at.value.to_bits(), at.deriv.to_bits())
            );
        }
    }

    /// **A meet that poisons its value poisons its tangent**: a certified
    /// first reading with a clean tangent met with an uncertified second
    /// answers NaI (`Interval::meet_readings`), and the tangent beside it is
    /// no certified enclosure either. Red where the first reading's tangent
    /// is handed on clean.
    #[test]
    fn a_meet_with_a_poisoned_reading_poisons_the_tangent_too() {
        let clean = Dual::new(Interval::from_bounds(0.25, 0.5), Interval::from_f64(0.7));
        let nai = Dual::constant(Interval::from_f64(f64::NAN));
        let met = Real::meet_readings(clean, || nai);
        assert!(met.value.is_poison(), "{met:?}");
        assert!(met.deriv.is_poison(), "{met:?}");
    }

    /// One box squared at `Dual<Interval>` against `Interval`'s door, the
    /// tangent `[0.7, 0.1, −0.2]` on `w` and `[−0.3, 0.5, 0.4]` on `u`:
    /// the entries whose value is not the door's bit for bit or whose
    /// tangent is not the plain squaring's dual tangent. The two answer
    /// `None` together.
    fn squared_apart_from_the_door(name: &str, w0: [f64; 3], u0: [f64; 3], r: f64) -> usize {
        let bits = |x: Interval| {
            (
                crate::test_support::RawEnds::lo(x).to_bits(),
                crate::test_support::RawEnds::hi(x).to_bits(),
            )
        };
        let (dw, du) = ([0.7, 0.1, -0.2], [-0.3, 0.5, 0.4]);
        let boxed = |x: f64| Interval::from_bounds(x - r, x + r);
        let at = |p: [f64; 3], d: [f64; 3]| {
            core::array::from_fn::<_, 3, _>(|i| Dual::new(boxed(p[i]), Interval::from_f64(d[i])))
        };
        let (w, u) = (at(w0, dw), at(u0, du));
        let base = Interval::square_frame(w0.map(boxed), u0.map(boxed));
        let dual = <Dual<Interval> as Real>::square_frame(w, u);
        let plain = crate::linalg::squared_columns(w, u);
        match (base, dual) {
            (None, None) => 0,
            (Some(b), Some(d)) => (0..9)
                .filter(|i| {
                    let (c, k) = (i / 3, i % 3);
                    bits(d[c][k].value) != bits(b[c][k])
                        || bits(d[c][k].deriv) != bits(plain[c][k].deriv)
                })
                .count(),
            (b, d) => panic!(
                "{name}: the door answers {} and the dual {}",
                b.is_some(),
                d.is_some()
            ),
        }
    }

    /// **A dual's squared frame is its base's door on every box shape**:
    /// a point, boxes of half-width `1e-12` to `0.2`, a near-degenerate
    /// pair, `u` along `w`, the axes permuted, `w` and `u` swapped, and a
    /// `w` box holding zero (where the door falls back to the plain
    /// squaring entry by entry). Each entry's value is
    /// `Interval::square_frame`'s and its tangent the plain dual
    /// tangent, bit for bit.
    #[test]
    fn a_duals_squared_frame_is_its_bases_door_on_every_box_shape() {
        let w0 = [0.3, -0.4, 0.86];
        let u0 = [0.9, 0.2, 0.1];
        for (name, w, u, r) in [
            ("a point", w0, u0, 0.0),
            ("a 1e-12 box", w0, u0, 1e-12),
            ("a 0.05 box", w0, u0, 0.05),
            ("a 0.2 box", w0, u0, 0.2),
            ("a near-degenerate pair", w0, [0.3 + 1e-6, -0.4, 0.86], 1e-8),
            ("u along w", w0, w0, 1e-3),
            (
                "the axes permuted",
                [0.86, 0.3, -0.4],
                [0.1, 0.9, 0.2],
                1e-7,
            ),
            ("w and u swapped", u0, w0, 1e-7),
            ("a w box holding zero", [0.0, 0.0, 0.0], u0, 1e-3),
        ] {
            assert_eq!(squared_apart_from_the_door(name, w, u, r), 0, "{name}");
        }
    }

    /// **A slotted dual squares through its base too**: at
    /// `Dual<Interval, Slots<Interval, 4>>`, each input seeded in its
    /// own slot, every entry's value is `Interval`'s door bit for bit
    /// and every slot of its tangent the plain squaring's.
    #[test]
    fn a_slotted_duals_squared_frame_is_its_bases_door() {
        type Slotted = Dual<Interval, Slots<Interval, 4>>;
        let bits = |x: Interval| {
            (
                crate::test_support::RawEnds::lo(x).to_bits(),
                crate::test_support::RawEnds::hi(x).to_bits(),
            )
        };
        let r = 1e-7;
        let boxed = |x: f64| Interval::from_bounds(x - r, x + r);
        let (w0, u0) = ([0.3, -0.4, 0.86], [0.9, 0.2, 0.1]);
        let seeded = |p: [f64; 3], off: usize| -> [Slotted; 3] {
            core::array::from_fn(|i| {
                let mut s = [Interval::zero(); 4];
                s[(i + off) % 4] = Interval::from_f64(1.0 + i as f64);
                Dual {
                    value: boxed(p[i]),
                    deriv: Slots(s),
                }
            })
        };
        let (w, u) = (seeded(w0, 0), seeded(u0, 1));
        let dual = <Slotted as Real>::square_frame(w, u).expect("an enclosure answers");
        let base = Interval::square_frame(w0.map(boxed), u0.map(boxed)).expect("the base answers");
        let plain = crate::linalg::squared_columns(w, u);
        for c in 0..3 {
            for k in 0..3 {
                assert_eq!(bits(dual[c][k].value), bits(base[c][k]), "value [{c}][{k}]");
                for s in 0..4 {
                    assert_eq!(
                        bits(dual[c][k].deriv.0[s]),
                        bits(plain[c][k].deriv.0[s]),
                        "tangent [{c}][{k}] slot {s}"
                    );
                }
            }
        }
    }
}
