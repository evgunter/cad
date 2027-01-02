//! The [`Interval`] scalar over the in-repo `interval-transcendentals` crate
//! — Q1's certified instantiation of [`Real`] and [`Decide`], and the
//! enclosure certification arithmetic is built from
//! (`crates/geom-brep/README.md` C9): one type in both roles, read by
//! certification code through the
//! [`Certification`](certification::Certification) doors of the child module
//! [`certification`], imported by name. It compiles in every build, and so do
//! the lane-trait impls at it in the crates above this one.
//!
//! An `Interval` is a machine-representable enclosure `[lo, hi]` of the
//! **true real value** of a computation: every operation returns an
//! interval guaranteed (IEEE 1788 decorations, outward-rounded endpoints
//! with proven error pads) to contain the exact result over all inputs in
//! the operand enclosures.
//! Predicates decided at this type are therefore *certified*: a definite
//! [`Sign`] holds for the true value, not merely for one f64 evaluation
//! of it. An indeterminate outcome unwinds to Q1's subdivision driver,
//! which splits the parameter box and re-runs.
//!
//! # The decoration is the poison channel
//!
//! The newtype wraps a *decorated* interval
//! ([`interval_transcendentals::DInterval`]) and never a bare one,
//! deliberately. The backend **clamps** partially-out-of-domain inputs to
//! the domain (`sqrt([-1, 4]) = [0, 2]`; only a *fully* out-of-domain
//! input goes empty) and records the
//! violation solely in the IEEE 1788 decoration, which degrades
//! monotonically through every subsequent operation. A bare-interval
//! wrapper would launder domain violations into plausible enclosures;
//! the decorated one carries the poison to the decision point, where
//! [`Decide::sign_within`] refuses to branch on any decoration below
//! [`Decoration::Def`] ("defined on the whole input box"): `Trv` means
//! "the domain was violated somewhere upstream" — exactly what must never
//! decide topology. Poison thus flows through *values* (clamped
//! enclosures keep computing) but never through *decisions*, the same
//! policy [`crate::real`] states for NaN at `f64`.
//!
//! Every door where a decoration turns into a refusal asks the same question
//! through [`Interval::is_certified`]: [`Decide::sign_within`], which will
//! not branch; [`crate::CertifiedEnclosure::certified_bracket`], which will
//! not hand the value to certification arithmetic; the cap
//! [`Interval::from_certified`] puts on a crossing; and the
//! [`Certification`](certification::Certification) doors that arithmetic
//! builds its brackets through, which refuse a value that is not certified
//! whatever its endpoints say. [`Bounds`] is deliberately **not** one of
//! them: it answers "what bracket does this carry?", and a clamped enclosure
//! carries a perfectly sound one — reporting its endpoints is right, and
//! containment properties written against `Bounds` depend on it. So a site
//! that reads one endpoint of a certification bracket and compares it asks
//! `is_certified()` first.
//!
//! Every door refuses below `Def`, so the backend's one operation whose
//! result always carries `Trv` — `DInterval::intersection` — would be
//! refused on every result if this scalar ever exposed it. It does not;
//! its one caller, `Certification::clamped_to`, reads its endpoints and
//! keeps the enclosure's own decoration. The other meet in this file,
//! [`Real::meet_readings`], does not call it: it takes the intersection
//! from the two readings' endpoints and keeps the weaker one's
//! decoration, so it is decorated as its readings are.
//!
//! # Certification semantics: truth containment, not f64 containment
//!
//! An enclosure brackets the TRUE value — never, by contract, the `f64`
//! evaluation of the same expression. Certification code therefore bounds
//! *residual quantities* evaluated at interval type and never asserts
//! "f64 value ∈ enclosure" for transcendental results; the same rule binds
//! this module's tests. Exact single operations (`+`, `−`, `·`, `/`,
//! `sqrt`) are correctly rounded at `f64` and the backend pads their
//! endpoints outward, so their f64 results *are* contained — those may be
//! asserted.
//!
//! Under the pre-M5 inari backend the rule had teeth of its own: inari's
//! transcendentals are correctly rounded, so a libm-computed `f64` really
//! could land outside a 1-ulp enclosure (libm promises no correct
//! rounding — its divergence from std reaches 4 ulps in the census). The
//! present backend derives its pads FROM libm's own error bound, which
//! *argues* that the f64 lane should now be contained op-for-op. Exactly
//! one instance of that is PINNED —
//! `review_m0_pr4::powi_f64_lane_is_contained_by_the_padded_enclosure`,
//! which was the inverse assertion before the swap. The general claim is
//! an argument, not a tested property; nothing may be built on it. The
//! discipline stands regardless: it must not depend on which backend is
//! installed, and a future retightening would restore the old behavior
//! without warning.
//!
//! # Tightness is a quality, containment is the contract
//!
//! The backend cannot set the FPU rounding mode from portable Rust, so it
//! pads every inexact endpoint outward instead: ≤ 1 ulp per arithmetic or
//! `sqrt` endpoint, ≤ 4 ulp per transcendental endpoint, each pad *proven*
//! conservative rather than guessed (`interval-transcendentals/docs/
//! derivations.md`). Enclosures are therefore a few ulps wider than the
//! MPFR-tight ones the `inari` backend produced before M5 PR 1 — wider is
//! sound, narrower would be a correctness bug. Extremum bounds stay exact
//! (`±1` for `sin`/`cos`, the clipped ranges of the inverse functions, the
//! zero lower bound of even powers over zero-straddling enclosures).
//!
//! Three deliberate semantic divergences from the old backend survive into
//! kernel-visible behavior, all documented in
//! `interval-transcendentals/docs/semantics-diffs.md`: `floor` over a box
//! it is *constant* on keeps `Com` (D8, restriction- rather than
//! ambient-continuity); `atan2` over a box on the closed upper half-plane
//! whose `x` is strictly negative likewise reaches `Com` (D2); and `atan2`
//! over an origin-containing box returns the full `[-π, π]` hull rather
//! than a quadrant-tight one (D4 — at the `Trv` decoration that box
//! carries, the value cannot decide anything anyway).
//!
//! # Determinism, and no CPU floor of its own
//!
//! The backend is pure Rust over the pinned pure-Rust [`libm`] — the same
//! transcendental implementation D9 already mandates for `f64` — plus f64
//! arithmetic and `next_up`/`next_down` stepping. There is no
//! platform-conditional path anywhere in it and no inline assembly: the
//! same build on the same inputs yields bit-identical endpoints, and
//! this scalar imposes no instruction-set floor on any build. (The
//! historical repo-wide `-C target-cpu=x86-64-v3` rustflag was dropped
//! after the swap — 2026-07-29, Ev's #127 review; `f64::mul_add` in the
//! backend's witness paths is correctly-rounded with or without
//! hardware FMA, so results are unchanged.) This crate's
//! `forbid(unsafe_code)` is untouched, and so is
//! the backend's.
//!
//! **Licensing**: this scalar and its backend are MIT OR Apache-2.0 and
//! C-free, like every other part of the kernel — which is what lets them
//! sit in every build. The LGPL-3.0+ `gmp-mpfr-sys`/`rug` obligation
//! that `inari/gmp` used to impose on consumers of the scalar is gone
//! (issue #4's license fork, closed by M5 PR 1); inari remains only as
//! the backend crate's *dev*-dependency differential oracle, which never
//! enters a kernel build.
//!
//! # Non-real inputs
//!
//! `f64`'s NaN and ±∞ are not real numbers and have no enclosure;
//! [`Real::from_f64`] maps them to the ill-formed interval (NaI) — poison
//! from the moment of construction, never a silent clamp.

use core::ops::{Add, Div, Mul, Neg, Sub};

use interval_transcendentals::{DInterval, Decoration};

use crate::dual::{Kink, KinkJacobian, Scale};
use crate::predicate::{Against, Decide, MarginDiag, OpenSign, SettledSign, Sign};
use crate::real::{Bounds, CertifiedBounds, Real};
use crate::tolerance::Tol;

pub mod certification;

/// An enclosure of a true real value: the interval scalar over
/// [`interval_transcendentals::DInterval`] (see the [module docs](self)
/// for the poison and certification semantics).
///
/// Deliberately **no** `PartialEq`: IEEE 1788's NaI is not equal to itself
/// (like NaN), and comparing enclosures for equality is not a meaningful
/// geometric question — classification goes through [`Decide`], bound
/// extraction through [`Bounds`].
#[derive(Debug, Clone, Copy)]
pub struct Interval(DInterval);

impl Interval {
    /// Constructs the enclosure `[lo, hi]` from explicit bounds — the
    /// **subdivision driver's** constructor (the door *into* interval
    /// values, as [`Bounds`] is the door out), used to materialize
    /// parameter sub-boxes for interval replay. The same style-rule scope
    /// as [`Bounds`] applies (L7): driver/certification code only, never
    /// evaluation signatures — evaluation code receives already-built
    /// scalars generically.
    ///
    /// Total: an invalid pair (any NaN, `lo > hi`, or an infinite endpoint
    /// where IEEE 1788 admits none, e.g. `[+∞, +∞]`) yields NaI — poison,
    /// per the module-level policy, not an error value to branch around.
    /// Half-unbounded enclosures (`[0, +∞]`) are valid and carry
    /// decoration [`Decoration::Dac`] (`Com` requires boundedness).
    ///
    /// **Laundering warning.** A [`Bounds`]-extract → `from_bounds`-rebuild
    /// round trip mid-pipeline discards the decoration history: a `Trv`
    /// (domain-violated) enclosure re-enters as a fresh `Com`, scrubbed of
    /// its poison — the one genuine laundering door around the decoration
    /// channel. So a rebuild from another enclosure's endpoints is written
    /// behind that enclosure's own [`Interval::is_certified`] check, or
    /// argued safe by construction at the site (certification code does both
    /// where it pads, splits or re-centres a bracket), and a narrowing that
    /// keeps the decoration is
    /// [`Certification::clamped_to`](certification::Certification::clamped_to);
    /// an unguarded rebuild of a value that came out of [`Bounds`]
    /// mid-computation is the laundering itself.
    pub fn from_bounds(lo: f64, hi: f64) -> Self {
        Self(DInterval::from_bounds(lo, hi))
    }

    /// The raw representation as bits — `(inf.to_bits(),
    /// sup.to_bits(), decoration)` with the decoration mapped `Ill` =
    /// 0, `Trv` = 1, `Def` = 2, `Dac` = 3, `Com` = 4. An **identity
    /// channel, not a comparison door**: two intervals with equal
    /// triples are the same stored value (same bound bits, same
    /// decoration); no geometric meaning is implied, and this is
    /// *never* a substitute for [`Decide`] classification (the
    /// no-`PartialEq` rationale on the type stands). Serves
    /// content-key hashing and D9 determinism pins. Unlike [`Bounds`], this does not collapse
    /// NaI and empty: their decorations differ (`Ill` vs `Trv`).
    ///
    /// **Not a coincidence channel (allowlist justification, M4
    /// PR 5)**: this is SCALAR PLUMBING — exact access to this
    /// scalar's own storage representation (content-key hashing,
    /// determinism pins), never a comparison between descriptions.
    /// Production bit-identity COINCIDENCE checking is retired (N6);
    /// the CI tripwire's consumer allowlist is empty,
    /// and this entry stays on the plumbing justification (#53).
    #[must_use]
    pub fn repr_bits(self) -> (u64, u64, u8) {
        let dec = match self.0.decoration() {
            Decoration::Ill => 0,
            Decoration::Trv => 1,
            Decoration::Def => 2,
            Decoration::Dac => 3,
            Decoration::Com => 4,
        };
        (self.0.lo().to_bits(), self.0.hi().to_bits(), dec)
    }

    /// Whether the decoration certifies that the computation behind this
    /// enclosure was **defined on the whole input box** — `Decoration::Def`
    /// or better.
    ///
    /// The one spelling of that threshold, and the refusal predicate
    /// certification arithmetic asks by name. Every door that turns an
    /// enclosure into a commitment asks through this:
    /// [`Decide::sign_within`], which will not branch on an uncertified
    /// value, [`crate::CertifiedEnclosure::certified_bracket`], which will
    /// not hand one to certification arithmetic, and the
    /// [`Certification`](certification::Certification) doors, which refuse
    /// one. They are the same question — *may this decide anything?* — and
    /// they must not be able to drift apart.
    ///
    /// It is not [`Real::is_poison`], which at this scalar is NaI or empty
    /// only: a `Trv` enclosure with real endpoints is not poison to
    /// evaluation code and is a refusal here.
    ///
    /// `Def` is the threshold rather than `Dac` or `Com` because it is
    /// exactly the claim a sound commitment needs: continuity and
    /// boundedness are not required to know a sign or to bound a residual.
    /// Below it (`Trv`, `Ill`) some operand went outside its domain and the
    /// backend clamped, so the enclosure describes a *different* expression
    /// from the one that was asked for.
    ///
    /// Note what this is NOT: a bracket-validity test. A `Trv` enclosure is
    /// still a sound bracket of the values its expression was defined on —
    /// which is why [`Bounds`] reports its endpoints unchanged and
    /// containment properties written against `Bounds` hold for it.
    #[must_use]
    pub fn is_certified(self) -> bool {
        self.0.decoration() >= Decoration::Def
    }

    /// Whether `self` and `other` are the same stored enclosure: the
    /// same bound bits and the same decoration ([`Interval::repr_bits`]
    /// equal). Scalar plumbing for an arithmetic fast path that may hand
    /// back one operand in place of an expression of both — the de
    /// Casteljau step's equal neighbours (`spline::blossom`) — where
    /// either answer is a sound enclosure and the operand is the
    /// narrower; and this scalar's [`Real::same_value`], where a
    /// certificate's support is compared. Never a coincidence decision (the no-`PartialEq`
    /// rationale on the type stands): it picks between two sound
    /// enclosures and decides nothing. The decoration is in the
    /// comparison so the fast path cannot hand back a stronger claim
    /// than the expression would carry: a refusal, or `Def` beside
    /// `Com`, takes the expression.
    #[must_use]
    pub(crate) fn same_enclosure(self, other: Self) -> bool {
        self.repr_bits() == other.repr_bits()
    }

    /// The decoration, for rows that pin which level an operation
    /// carries.
    #[cfg(test)]
    pub(crate) fn decoration(self) -> Decoration {
        self.0.decoration()
    }

    /// Reads a scalar's bracket into certification arithmetic through
    /// the **certified** door, carrying the refusal in the DECORATION
    /// rather than in the endpoints — the crossing from a lane scalar
    /// (`f64`, [`crate::Probe`], [`crate::Sym`], or this scalar itself)
    /// into the enclosures certificates are built from.
    ///
    /// A scalar that may not certify crosses as its own bracket capped at
    /// `Trv` — endpoints intact, the refusal recorded where every
    /// [`Certification`](certification::Certification) door reads it. The
    /// scalar records a domain violation in its decoration, not in its
    /// endpoints (`sqrt([−1, 4])` is `[0, 2]` at `Trv`), so the violation has
    /// to be read HERE, and carried on in the channel the
    /// [`Certification`](certification::Certification) doors read. Whatever
    /// is built from the crossing is a certificate, so a scalar carrying a
    /// sound bracket its computation is not entitled to stays a refusal,
    /// rather than becoming a plausible bound nothing downstream can
    /// question.
    ///
    /// A scalar that does certify crosses capped at `Def` — unless its
    /// bracket is no interval at all: `f64::INFINITY` certifies as `[∞, ∞]`,
    /// which [`Interval::from_bounds`] mints as NaI, so that crossing
    /// refuses, in the safe direction. The cap is exactly what
    /// [`certified_bracket`](crate::CertifiedEnclosure::certified_bracket)
    /// promises and no more: the door's verdict is two-valued, and most of
    /// its implementors (`f64`, `Probe`, `Sym`) have no decoration to carry,
    /// so `Def` is the strongest claim every implementor makes. A bound built
    /// from an `f64` is then exactly as strong as the identical bound built
    /// from an `Interval`, and none of the
    /// [`Certification`](certification::Certification) doors reads a
    /// decoration above `Def`.
    ///
    /// The endpoints are [`Bounds`]'s, and the verdict is the certified
    /// door's; that is why the parameter is [`CertifiedBounds`], both
    /// doors under one name. At `f64` and `Probe` a refusal IS a NaN, so
    /// the crossing is NaI there; at the interval scalar it keeps the
    /// sound endpoints the clamp left.
    ///
    /// [`Interval::from_bounds`] over `lo()`/`hi()` is the *driver's*
    /// spelling: reading a bracket is not certifying it, and that
    /// spelling mints a fresh `Com`/`Dac` with no claim about the
    /// computation behind it.
    #[must_use]
    pub fn from_certified<T: CertifiedBounds>(x: T) -> Self {
        // Asked once where it certifies: a symbolic value's ends cost a
        // read of its expression.
        if let Some(e) = x.certified_bracket() {
            return Self::at_most_defined(e.lo(), e.hi());
        }
        #[expect(
            clippy::disallowed_methods,
            reason = "carried: the enclosure is capped below `Def`, so the refusal stays on it"
        )]
        let ends = x.unasked_ends();
        let (lo, hi) = ends.unwrap_or((f64::NAN, f64::NAN));
        Self(DInterval::from_bounds(lo, hi).with_dec_capped(Decoration::Trv))
    }

    /// `[lo, hi]` decorated `Def`: the conversion from
    /// [`Ends`](crate::Ends), which promises that much.
    pub(crate) fn at_most_defined(lo: f64, hi: f64) -> Self {
        Self(DInterval::from_bounds(lo, hi).with_dec_capped(Decoration::Def))
    }
}

// The directed scalar helpers certification arithmetic reads its `f64`
// bounds through. Each is the kernel's ONE spelling of its rounding
// rule: a site that wants a norm or a quotient rounded to the safe side
// calls these rather than re-spelling a bare `/`, which rounds to
// nearest and can land on the unsafe side. A root is
// `Certification::sqrt`.

/// The enclosure of `‖v‖²`: the DEPENDENT square per component (the
/// even power, so a side straddling zero keeps a zero lower end, where
/// `x·x` would treat its factors as independent and go negative), and
/// both sums in interval arithmetic.
#[must_use]
pub fn norm_sq(v: &[Interval; 3]) -> Interval {
    v[0].powi(2) + v[1].powi(2) + v[2].powi(2)
}

/// Interval dot product of two triples, fixed ascending order (D9).
#[must_use]
pub fn dot(a: &[Interval; 3], b: &[Interval; 3]) -> Interval {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Interval cross product of two triples, fixed component order (D9).
#[must_use]
pub fn cross(a: &[Interval; 3], b: &[Interval; 3]) -> [Interval; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A certified upper bound on `‖v‖` for a componentwise enclosure: the
/// upper end of [`norm_sq`]'s root, which is
/// [`Certification::sqrt`](certification::Certification::sqrt)'s
/// backend. An `f64` fold of the same
/// endpoints rounds to nearest at each step and can land BELOW the
/// real norm, which is the unsound side wherever the result divides a
/// lower bound or crosses a metre length into chart units.
///
/// A refused enclosure answers `NaN`: no bound at all. It is asked by
/// name because a refused enclosure carries ordinary endpoints, and a
/// root of one would be a plausible bound with nothing behind it. An
/// overflowed sum answers `+∞`.
///
/// A free function rather than a
/// [`Certification`](certification::Certification) door: the doors are
/// scalar methods, and this reads a vector.
#[must_use]
pub fn norm_sup(v: &[Interval; 3]) -> f64 {
    // The backend's root, which is `Certification::sqrt`'s: naming the door
    // here would list this file as an importer, and it holds `Real`.
    certified_hi(Interval(norm_sq(v).0.sqrt()))
}

/// `num / den` rounded DOWN — a lower bound on the real quotient,
/// which is what a lower bound divided by an upper bound has to stay.
/// A quotient rounded to nearest can land half an ulp above the real
/// one.
///
/// The quotient is interval arithmetic's (`.lo()` of the point
/// quotient). Where that refuses — a zero, infinite or NaN operand —
/// the bare `num / den` is returned, which is exact or has no real
/// value to bound (`x/±∞`, `x/0`, `0/0`, NaN), so each caller's own
/// reading of those cases is unchanged.
#[must_use]
pub fn div_down(num: f64, den: f64) -> f64 {
    let q = Interval::from_bounds(num, num) / Interval::from_bounds(den, den);
    q.ends().map_or(num / den, crate::Ends::lo)
}

/// The larger of two `f64` bounds, `NaN` if either is: [`Real::max`] at
/// `f64`, for the certification files that may not name `Real`.
/// `f64::max` would drop a refused bound.
#[must_use]
pub fn max_bound(a: f64, b: f64) -> f64 {
    <f64 as Real>::max(a, b)
}

/// The smaller of two `f64` bounds, `NaN` if either is: the meet of two
/// upper bounds on one quantity, which keeps a refused side refused.
#[must_use]
pub fn min_bound(a: f64, b: f64) -> f64 {
    -max_bound(-a, -b)
}

/// The upper end of an enclosure, `NaN` when it is refused: an upper
/// bound on the value, or no bound at all. Asked by name because a
/// refused enclosure carries ordinary endpoints.
#[must_use]
// sole-bounds: payload — an enclosure's upper end as an outward f64 bound, `NaN` when refused, and
// stop
pub fn certified_hi<T: crate::Bounds>(x: T) -> f64 {
    x.ends().map_or(f64::NAN, crate::Ends::hi)
}

/// The lower end of an enclosure, `NaN` when it is refused:
/// [`certified_hi`]'s other side.
#[must_use]
// sole-bounds: payload — an enclosure's lower end as an outward f64 bound, `NaN` when refused, and
// stop
pub fn certified_lo<T: crate::Bounds>(x: T) -> f64 {
    x.ends().map_or(f64::NAN, crate::Ends::lo)
}

/// The middle of an enclosure, `NaN` at poison: [`crate::SpanLocate::middle`]
/// for the certification files, which may not bring that trait into
/// scope. It does not ask: a seed, a cut or a direction to look along,
/// never a bound.
#[must_use]
pub fn middle_of<T: crate::SpanLocate>(x: T) -> f64 {
    x.middle().unwrap_or(f64::NAN)
}

/// `num / den` rounded UP — an upper bound on the real quotient, which
/// is what an upper bound divided by a positive lower bound has to
/// stay. Refusals fall back to the bare quotient exactly as
/// [`div_down`]'s do.
#[must_use]
pub fn div_up(num: f64, den: f64) -> f64 {
    let q = Interval::from_bounds(num, num) / Interval::from_bounds(den, den);
    q.ends().map_or(num / den, crate::Ends::hi)
}

/// `a + b` rounded UP — an upper bound on the real sum, which is what a
/// sum of upper bounds (half-widths, pads) has to stay. A sum rounded to
/// nearest can land half an ulp below the real one. Refusals fall back to
/// the bare sum exactly as [`div_down`]'s do; an exact sum (`0 + 0`
/// among them) is returned exactly.
#[must_use]
pub fn add_up(a: f64, b: f64) -> f64 {
    let s = Interval::from_bounds(a, a) + Interval::from_bounds(b, b);
    s.ends().map_or(a + b, crate::Ends::hi)
}

impl Interval {
    /// `self · w` for a multiplier with a non-negative lower end, read
    /// on the two corners its signs select ([`DInterval::mul_nonneg`]).
    #[must_use]
    pub fn mul_nonneg(self, w: Self) -> Self {
        Self(self.0.mul_nonneg(w.0))
    }
}

impl Add for Interval {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Interval {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl Mul for Interval {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self(self.0 * rhs.0)
    }
}

impl Div for Interval {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self(self.0 / rhs.0)
    }
}

impl Neg for Interval {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}
/// **`Interval`'s running sum**, held as a point and a box of what is left
/// of it: the point moves to the middle of the next sum, and the box takes
/// the term less that move, which is rounded at the box's own size.
#[derive(Clone, Copy, Debug)]
pub struct Centred {
    /// The terms' plain sum: the answer for two terms or one, and where
    /// `split` is `None`.
    plain: Interval,
    terms: usize,
    /// The point and the box. `None` once a term has no certificate or the
    /// point would leave the format.
    split: Option<(f64, Interval)>,
}

impl Centred {
    fn moved(at: f64, left: Interval, term: Interval) -> Option<(f64, Interval)> {
        let next = at + crate::mid_param(term.0.lo(), term.0.hi());
        if !term.is_certified() || !next.is_finite() {
            return None;
        }
        // from_f64: concrete — a point of the sum is a choice, held as the f64 it is
        let (from, to) = (Interval::from_f64(at), Interval::from_f64(next));
        // `at − next + term`, in the two orders: the one that starts with
        // the nearer pair loses nothing.
        let rest = Interval::meet_readings((from - to) + term, || (term - to) + from);
        Some((next, left + rest))
    }
}

impl crate::real::RunningSum<Interval> for Centred {
    fn of(first: Interval) -> Self {
        Self {
            plain: first,
            terms: 1,
            split: Self::moved(0.0, Interval::zero(), first),
        }
    }

    fn and(self, term: Interval) -> Self {
        Self {
            plain: self.plain + term,
            terms: self.terms + 1,
            split: self
                .split
                .and_then(|(at, left)| Self::moved(at, left, term)),
        }
    }

    fn read(self) -> Interval {
        match self.split {
            // from_f64: concrete — a point of the sum is a choice, held as the f64 it is
            Some((at, left)) if self.terms > 2 => Interval::from_f64(at) + left,
            _ => self.plain,
        }
    }
}

/// [`Real`] over enclosures: every operation returns an IEEE 1788
/// decorated enclosure of the true image — outward-padded rather than
/// MPFR-tight since the M5 PR 1 backend swap (see the
/// [module docs](self) on tightness) — total (out-of-domain input clamps
/// with a degraded decoration or goes empty — the poison channel), and
/// deterministic per D9 (bit-identical enclosures across platforms at
/// pinned dependency versions).
impl Real for Interval {
    type Sum = Centred;

    fn same_value(self, other: Self) -> bool {
        self.same_enclosure(other)
    }

    // owed(equal-wide-enclosures-are-read-as-one-value-by-six-readers) — Real::same_number at
    //   Interval: an enclosure wider than a point is read as its copy's, and another real may hold it
    fn same_number(self, other: Self) -> bool {
        self.ends() == other.ends()
    }

    /// **EXACT**: the value channel is a CERTIFIED enclosure of the
    /// real, so a comparison here is a proof — two enclosures that do
    /// not meet prove the reals differ
    /// ([`crate::sym::SymRegistration::Contradicted`], this impl's
    /// [`Real::register_equal`]), and one that excludes zero proves
    /// the margin non-zero. This is the scalar the
    /// theorem-vs-numeric contradiction is ASSERTED at.
    const WITNESS: crate::real::Witness = crate::real::Witness::Exact;

    const NAME: &'static str = "interval";

    type Carries<C: Clone + core::fmt::Debug + Send + Sync + 'static> = C;

    fn certified<D: crate::CertifyHalf<Self>>(
        half: D,
    ) -> Result<Self::Carries<D::Record>, D::Finding> {
        half.run()
    }

    type Admits<C: Clone + core::fmt::Debug + Send + Sync + 'static> = crate::real::Admission<C>;

    fn admitted<C: Clone + core::fmt::Debug + Send + Sync + 'static>(
        held: &crate::real::Admission<C>,
    ) -> &C {
        held.value()
    }

    type Expression = crate::real::NoExpression;

    fn expression(self) -> Option<crate::real::NoExpression> {
        None
    }

    /// The enclosure itself: it carries no tangent.
    type Value = Self;

    fn without_tangent(self) -> Self {
        self
    }

    fn view<F: crate::value_view::OverScalar>(
        x: &F::At<Self>,
    ) -> crate::value_view::ValueView<'_, F::At<Self>> {
        crate::value_view::ValueView::Same(x)
    }

    /// The point enclosure `[x, x]` with decoration `Com` — an exact
    /// embedding for every *finite* `f64`. NaN and ±∞ are not real
    /// numbers and have no enclosure: they map to NaI, explicitly —
    /// poison at construction rather than a silent clamp (the interval
    /// counterpart of `f64`'s NaN-in, NaN-through).
    fn from_f64(x: f64) -> Self {
        Self(DInterval::point(x))
    }

    fn from_computed(x: f64) -> Self::Value {
        // from_f64: scalar — the Real impl's own embed, forwarding to its value scalar's
        Self::from_f64(x)
    }

    /// The point `[x, x]`: what is evaluated there encloses the
    /// geometry's exact value at that point.
    fn from_place(x: f64) -> Self {
        Self(DInterval::point(x))
    }

    fn from_bound(b: crate::predicate::HeldBound) -> Self {
        Self(DInterval::point(b.get()))
    }

    /// The enclosure's ends; an empty or ill-formed one does not read.
    fn told_reading(&self) -> crate::told::Reading {
        crate::told::Reading::enclosure(self.0.lo(), self.0.hi())
    }

    /// The exact point `[0, 0]`.
    fn zero() -> Self {
        Self::from_f64(0.0)
    }

    /// The exact point `[1, 1]`.
    fn one() -> Self {
        Self::from_f64(1.0)
    }

    /// The 1-ulp enclosure of π (the two adjacent `f64`s bracketing the
    /// true π), decoration `Com` — endpoint-identical to the pre-M5 inari
    /// constant.
    fn pi() -> Self {
        Self(interval_transcendentals::pi())
    }

    /// The 1-ulp enclosure of τ = 2π, decoration `Com` — likewise
    /// endpoint-identical to the pre-M5 constant.
    fn tau() -> Self {
        Self(interval_transcendentals::tau())
    }

    /// Tight enclosure of the square root over `self ∩ [0, ∞)`. A
    /// partially negative enclosure **clamps** and degrades the
    /// decoration to `Trv` (poisoning any decision downstream); a fully
    /// negative one is empty.
    fn sqrt(self) -> Self {
        Self(self.0.sqrt())
    }

    /// Tight enclosure of the absolute value.
    fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// **The witness over a box** ([`Real::register_equal`]): two
    /// certified enclosures of one real MEET, so a claim whose two
    /// sides are disjoint over this leaf's box is refused typed. An
    /// uncertified or empty enclosure witnesses nothing — the
    /// computation was not defined on the whole box, so there is no
    /// real there to be equal to anything
    /// ([`crate::real::CertifiedEnclosure`], and clause 1 of the
    /// symbolic tier's own theorem).
    ///
    /// **This witness is EXACT** — [`Real::WITNESS`] is
    /// [`crate::Witness::Exact`] at this scalar, and this arm is that
    /// const spelled as a refusal — **so its refusal is
    /// [`crate::sym::SymRegistration::Contradicted`] and never
    /// [`crate::sym::SymRegistration::Disputed`]**: two certified
    /// enclosures that do not meet PROVE the two reals differ (or that
    /// an upstream enclosure does not contain its real), and there is no
    /// scale at which that answer is the arithmetic giving up.
    ///
    /// **`tol` is ignored, and that is the point**: the meet is EXACT.
    /// Two certified enclosures of one real overlap or they do not, and
    /// no slack enters the test — the widths already carry every error
    /// the computation made. The parameter is on the trait because the
    /// INEXACT witnesses (`f64`, [`crate::Probe`]) compare at the run's
    /// ε ([`Real::register_equal`]).
    ///
    /// Nothing is recorded here: an `Interval` carries no expression.
    /// The recording half is [`crate::Sym::register_equal`], which asks
    /// this first. The same const makes a zero the tier proves where
    /// this channel's enclosure excludes zero a failed `debug_assert!`
    /// (`sym::discharge_checked`), and a theorem the test instrument
    /// finds under a definite sign its `Enclosure` event rather than a
    /// `Rounded` one (`sym::contradiction`).
    fn register_equal(self, other: Self, _tol: Tol) -> crate::sym::SymRegistration {
        use crate::real::CertifiedEnclosure as _;
        use crate::sym::SymRegistration;
        let Some((a, b)) = self.certified_bracket().zip(other.certified_bracket()) else {
            return SymRegistration::Unwitnessed;
        };
        if a.hi() >= b.lo() && b.hi() >= a.lo() {
            SymRegistration::Witnessed
        } else {
            SymRegistration::Contradicted
        }
    }

    /// NaI and the empty interval are both poison (the [`Bounds`]
    /// convention: neither stands for any real number).
    ///
    /// **This is not the certification refusal.** A bracket that may
    /// not certify — a quotient by a divisor not proven away from zero,
    /// a `sqrt` of a bracket reaching below zero — carries decoration
    /// `Trv` and ordinary endpoints, and this answers `false` for it.
    /// On a certification value the refusal is
    /// `!`[`Interval::is_certified`], which is what every certification
    /// door reads; a site with `Real` in scope that asks this instead
    /// compiles and takes the certifying branch.
    fn is_poison(self) -> bool {
        self.0.is_nai() || self.0.is_empty()
    }

    /// Both endpoints finite, and not poison: `[MAX, ∞]` from an
    /// overflow is unbounded, where [`is_finite_length`]'s `x − x`
    /// reads the entire line and not poison.
    ///
    /// [`is_finite_length`]: crate::real::is_finite_length
    /// **The polar enclosure, to second order.** For a stated frame `M`
    /// (columns `u`, `v`, `w`) the rotation it names is its polar factor
    /// `R = M(MᵀM)^(−1/2)`, the rotation nearest it. With `G = MᵀM − I`
    /// (symmetric) and `η` an upper bound of `‖G‖_F`, which is at least
    /// `‖G‖₂` and at least `‖|G|‖₂` (`|·|` entry by entry):
    ///
    /// - `(1 + x)^(−1/2) = Σₖ cₖ·xᵏ` with `cₖ = binom(−1/2, k)`, so
    ///   `R = M − ½·M·G + M·Σₖ₌₂ cₖ·Gᵏ` wherever `‖G‖₂ < 1` (`G` is
    ///   symmetric, so the series converges as its scalar does on the
    ///   eigenvalues), and `|cₖ| ≤ 3/8` for `k ≥ 2`;
    /// - entry by entry, for `k ≥ 2`, `|Gᵏ| ≤ |G|ᵏ = |G|·|G|ᵏ⁻²·|G|`, and an
    ///   entry of `|G|ᵏ⁻²` is at most its spectral norm
    ///   (`|aᵢⱼ| = |eᵢᵀAeⱼ| ≤ ‖A‖₂`), at most `‖|G|‖₂ᵏ⁻² ≤ ηᵏ⁻²` (and
    ///   `|G|⁰ = I ≤ J`); so `|Σₖ₌₂ cₖGᵏ| ≤ (3/8)/(1 − η)·|G|·J·|G|`, `J`
    ///   the all-ones matrix, whose `(l, j)` entry is `rₗ·cⱼ`, the row and
    ///   column sums of `|G|`;
    /// - so `|R − (M − ½·M·G)|ᵢⱼ ≤ ρᵢⱼ = (3/8)/(1 − η)·aᵢ·cⱼ`, with
    ///   `aᵢ = Σₗ |Mᵢₗ|·rₗ`.
    ///
    /// (`geom-brep`'s `ssi::compensated::rotation` reads the same bound in
    /// double-double arithmetic.)
    ///
    /// Each entry is answered `(M − ½·M·G)ᵢⱼ ± ρᵢⱼ`, all of it in this
    /// outward rounded arithmetic, so it encloses `Rᵢⱼ`. For a rounded
    /// rigid frame `aᵢ` and `cⱼ` are each a few `u`, so `ρᵢⱼ` is of order
    /// `u²` and the width is the rounding of `M − ½·M·G` itself; and a
    /// column whose column of `G` vanishes (a column square to the others
    /// and unit as stated) keeps its values exactly, as the polar factor
    /// does (a frame block-diagonal in the world axes is so in `R`).
    ///
    /// `R` is a rotation and not a reflection where `det M > 0` with every
    /// singular value positive (`η < 1`), since `det M = det U · det Vᵀ
    /// · Πσᵢ` and `det R = det U · det Vᵀ` for `M = UΣVᵀ`. The determinant
    /// is enclosed here too, and a frame whose determinant is not
    /// certified positive, or whose `η` is not below one half, is
    /// answered poisoned (every entry NaI): it names no rotation this
    /// lift encloses.
    ///
    /// **Stated as points, the first-order term is exact.** Where every
    /// entry of `m` is a finite point (a frame lifted from `f64`), `G` and
    /// each entry's `M − ½·M·G` are formed as exact expansions
    /// ([`crate::exact::Expansion`]) and enclosed once, so an entry's
    /// width is the one rounding of an exact real plus `ρ`, not the
    /// interval arithmetic's: about an ulp, where `G` read through
    /// interval products is a few ulps of one wide and `M·G` carries that
    /// width into every entry. Exactness needs no product below the
    /// normal range; a stated entry under `2⁻⁴⁰⁰` in magnitude (zero
    /// excepted) takes the interval path, which encloses too.
    fn enclose_rotation(m: [[Self; 3]; 3]) -> Option<[[Self; 3]; 3]> {
        let dot = |a: [Self; 3], b: [Self; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let exact = stated_points(&m);
        let gram: Option<[[crate::exact::Expansion; 3]; 3]> = exact.map(|a| {
            core::array::from_fn(|i| {
                core::array::from_fn(|j| {
                    let mut e = crate::exact::Expansion::default();
                    for (x, y) in a[i].iter().zip(&a[j]) {
                        e.add_expansion(&crate::exact::Expansion::product(*x, *y));
                    }
                    if i == j {
                        e.add(-1.0);
                    }
                    e
                })
            })
        });
        let g: [[Self; 3]; 3] = core::array::from_fn(|i| {
            core::array::from_fn(|j| match &gram {
                Some(gram) => enclose_expansion(&gram[i][j], 0.0),
                None => {
                    let d = dot(m[i], m[j]);
                    if i == j { d - Self::one() } else { d }
                }
            })
        });
        let frobenius = g
            .iter()
            .flatten()
            .fold(Self::zero(), |acc, &x| acc + x.powi(2));
        // Every entry's width is formed from `η` and the row sums, so a
        // refused entry anywhere refuses them all.
        let eta = certified_hi(Real::sqrt(frobenius));
        let [u, v, w] = m;
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let det = dot(cross, w);
        if !(eta < 0.5 && certified_lo(det) > 0.0) {
            let poison = Self::from_bounds(f64::NAN, f64::NAN);
            return Some([[poison; 3]; 3]);
        }
        let e = Self::from_bounds(eta, eta);
        let lever = Self::from_f64(0.375) / (Self::one() - e);
        // `rₗ`, the row sums of `|G|` (`G` is symmetric, so they are its
        // column sums `cⱼ` too), `l` a column of `M`.
        let abs = |x: Self| Real::abs(x);
        let sums: [Self; 3] = core::array::from_fn(|l| abs(g[l][0]) + abs(g[l][1]) + abs(g[l][2]));
        // `aᵣ`, in world row `r`.
        let reach: [Self; 3] = core::array::from_fn(|r| {
            abs(m[0][r]) * sums[0] + abs(m[1][r]) * sums[1] + abs(m[2][r]) * sums[2]
        });
        let half = Self::from_f64(0.5);
        // `(M·G)` column `j` is `Σₗ M_l · G_lj`, `M_l` column `l`.
        Some(core::array::from_fn(|j| {
            core::array::from_fn(|r| {
                let rho = certified_hi(lever * reach[r] * sums[j]);
                match (&gram, exact) {
                    // `m[j][r] − ½ Σₗ m[l][r]·g[l][j]`, exact: `−½·m` is
                    // exact (a power of two), and every product and sum an
                    // expansion's.
                    (Some(gram), Some(a)) => {
                        let mut v = crate::exact::Expansion::default();
                        v.add(a[j][r]);
                        for l in 0..3 {
                            v.add_expansion(&gram[l][j].scaled(-0.5 * a[l][r]));
                        }
                        enclose_expansion(&v, rho)
                    }
                    _ => {
                        let mg = m[0][r] * g[0][j] + m[1][r] * g[1][j] + m[2][r] * g[2][j];
                        m[j][r] - half * mg + Self::from_bounds(-rho, rho)
                    }
                }
            })
        }))
    }

    /// **The squared frame by its centered form**: `S(X) ⊆ S(m) +
    /// Σₖ ∂ₖS(X)·(Xₖ − m)`, `m` a point of the box, the derivatives
    /// enclosed over the whole box by forward-mode duals at this scalar
    /// (the mean value theorem, entry by entry), met with the plain
    /// evaluation `S(X)`. Each is an enclosure of every frame the box's
    /// points square to, so their meet is too. Where an entry of the
    /// centered form is not a finite enclosure (a box reaching a zero
    /// length, whose derivatives are unbounded), or the plain entry is not
    /// certified, that entry is the plain evaluation's. The two go
    /// together: the duals' value channel is the plain evaluation over the
    /// box bit for bit, and each entry's derivatives divide by that
    /// entry's own denominators, so an entry the plain evaluation leaves
    /// unbounded has an unbounded derivative too (over 200 000 boxes
    /// leaning degenerate, none had one without the other).
    ///
    /// Kept for a bare `Interval`, which has no expression to read: `Sym`
    /// has no centered form and squares by the plain formula.
    fn square_frame(w: [Self; 3], u: [Self; 3]) -> Option<[[Self; 3]; 3]> {
        if let Some(stated) = stated_frame(w, u) {
            return Some(stated);
        }
        let x: [Self; 6] = [w[0], w[1], w[2], u[0], u[1], u[2]];
        if !x.iter().all(|e| e.is_finite_enclosure()) {
            return None;
        }
        let split = |a: [Self; 6]| ([a[0], a[1], a[2]], [a[3], a[4], a[5]]);
        let (pw, pu) = split(x);
        let plain = crate::linalg::squared_columns(pw, pu);
        let mid: [Self; 6] = core::array::from_fn(|k| {
            let (l, h) = (x[k].0.lo(), x[k].0.hi());
            let m = (0.5 * l + 0.5 * h).clamp(l, h);
            Self::from_bounds(m, m)
        });
        let (mw, mu) = split(mid);
        let mut centered = crate::linalg::squared_columns(mw, mu);
        let derivatives = crate::dual::squared_columns_derivatives(x);
        for (k, d) in derivatives.iter().enumerate() {
            let delta = x[k] - mid[k];
            for c in 0..3 {
                for r in 0..3 {
                    centered[c][r] = centered[c][r] + d[c][r] * delta;
                }
            }
        }
        Some(core::array::from_fn(|c| {
            core::array::from_fn(|r| {
                let (p, q) = (plain[c][r], centered[c][r]);
                if q.is_finite_enclosure() && p.is_certified() {
                    Self::meet_readings(p, || q)
                } else {
                    p
                }
            })
        }))
    }

    /// A certified point's `f64`: its two ends one bit pattern.
    fn stated_point(self) -> Option<f64> {
        stated_point(self)
    }

    /// The exact sum enclosed where every input is a stated point
    /// ([`Real::stated_point`]) each of whose products is exact as an
    /// expansion (every nonzero input within `2^±450`, so no product's
    /// residual leaves the normal range); the plain enclosure elsewhere.
    fn difference_dot(q: [Self; 3], o: [Self; 3], n: [Self; 3]) -> Self {
        let plain = || crate::real::plain_difference_dot(q, o, n);
        let in_range = |x: &f64| *x == 0.0 || (2f64.powi(-450)..=2f64.powi(450)).contains(&x.abs());
        let Some([q, o, n]) =
            stated_points(&[q, o, n]).filter(|a| a.iter().flatten().all(in_range))
        else {
            return plain();
        };
        let e = crate::exact::Expansion::difference_dot(q, o, n);
        if !e.is_finite() {
            return plain();
        }
        enclose_expansion(&e, 0.0)
    }

    /// `m`, which encloses the rotation.
    fn nearest_rotation(m: [[Self; 3]; 3]) -> [[Self; 3]; 3] {
        m
    }

    /// `v`, which encloses the unit vector.
    fn nearest_unit(v: [Self; 3]) -> [Self; 3] {
        v
    }

    /// Each component's range over the box, found at two corners.
    fn unit_along(v: [Self; 3]) -> [Self; 3] {
        let squares = v.map(|x| x.powi(2));
        let square = squares[0] + squares[1] + squares[2];
        // Outside these the squares leave the format, or the box may hold
        // the zero vector.
        let in_range = |x: f64| (2f64.powi(-1000)..=2f64.powi(1000)).contains(&x);
        if !(square.is_certified() && in_range(square.0.lo()) && in_range(square.0.hi())) {
            return crate::real::plain_unit_along(v);
        }
        let point = |x: f64| Self::from_bounds(x, x);
        let at = |x: f64, q: f64| {
            if x == 0.0 || q == 0.0 {
                // On its own axis, or square to it: exact.
                return point(if x == 0.0 { x } else { x.signum() });
            }
            point(x) / (point(x).powi(2) + point(q)).sqrt()
        };
        core::array::from_fn(|i| {
            let q = squares[(i + 1) % 3] + squares[(i + 2) % 3];
            let (ql, qh) = (q.0.lo(), q.0.hi());
            let (lo, hi) = (v[i].0.lo(), v[i].0.hi());
            let least = at(lo, if lo < 0.0 { ql } else { qh }).0.lo().max(-1.0);
            let most = at(hi, if hi > 0.0 { ql } else { qh }).0.hi().min(1.0);
            Self(DInterval::from_bounds(least, most).with_dec_capped(square.0.decoration()))
        })
    }

    /// The plain cross, which encloses it.
    fn cross_of_units(u: [Self; 3], v: [Self; 3]) -> [Self; 3] {
        crate::real::plain_cross(u, v)
    }

    /// Cramer's rule, which encloses it.
    fn meet_of_planes(normals: [[Self; 3]; 3], sides: [Self; 3]) -> [Self; 3] {
        crate::real::plain_meet_of_planes(normals, sides)
    }

    /// **The exact foot at the inputs' middles, and each input's width once.**
    /// At the middles the exact expansions are enclosed
    /// ([`stated_axis_foot`]), which is the whole reading where every
    /// input is a stated point. Elsewhere each input's distance from its
    /// middle is added through the foot's derivatives (the mean value
    /// theorem): with `s = (w·k)/|k|²`, `P` the projection across `k` and
    /// `e = δw − s·δk`,
    ///
    /// ```text
    /// radial = radial₀ + P·e − k·(radial·δk)/|k|²
    /// offset = offset₀ + n·e − δr,    n = radial/|radial|
    /// ```
    ///
    /// each met with the plain enclosure. The derivatives are read over
    /// the inputs' boxes, so each middle stands in its box. So the foot is
    /// as wide as the point, the radius, and the axis's direction levered
    /// by the distance `s` along it, and rounds nothing at that distance.
    ///
    /// The plain enclosure is read alone where an input has no middle the
    /// expansions keep: one unbounded, one whose middle is past `2^100`,
    /// and one whose middle is nearer zero than `2^-100` while its box
    /// holds no zero (a box that holds zero takes zero for its middle).
    fn axis_foot(
        at: [Self; 3],
        by: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        r: Self,
    ) -> crate::AxisFoot<Self> {
        let plain = crate::real::plain_axis_foot(at, by, o, k, r);
        // A point of the box the expansions keep; a stated point's is
        // itself.
        let mid = |x: Self| -> Option<f64> {
            if !x.is_finite_enclosure() {
                return None;
            }
            stated_point(x).or_else(|| {
                let m = crate::mid_param(x.0.lo(), x.0.hi());
                if m.abs() >= 2f64.powi(-100) {
                    return Some(m);
                }
                (x.0.lo() <= 0.0 && x.0.hi() >= 0.0).then_some(0.0)
            })
        };
        let mids = |v: [Self; 3]| Some([mid(v[0])?, mid(v[1])?, mid(v[2])?]);
        let Some((pts, r_at)) = (|| Some(([mids(at)?, mids(by)?, mids(o)?, mids(k)?], mid(r)?)))()
        else {
            return plain;
        };
        let Some(centre) = stated_axis_foot(pts, r_at) else {
            return plain;
        };
        let stated = |x: &Self| stated_point(*x).is_some();
        if [at, by, o, k].iter().flatten().all(stated) && stated(&r) {
            return centre;
        }
        let off = |x: Self, m: f64| x - Self::from_bounds(m, m);
        let [at_m, by_m, o_m, k_m] = pts;
        let w: [Self; 3] = core::array::from_fn(|i| (at[i] - o[i]) + by[i]);
        let dot = |a: [Self; 3], b: [Self; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let big_k = k[0].powi(2) + k[1].powi(2) + k[2].powi(2);
        let s = dot(w, k) / big_k;
        let dk: [Self; 3] = core::array::from_fn(|i| off(k[i], k_m[i]));
        let e: [Self; 3] = core::array::from_fn(|i| {
            off(at[i], at_m[i]) + off(by[i], by_m[i]) - off(o[i], o_m[i]) - s * dk[i]
        });
        let across: [Self; 3] = core::array::from_fn(|i| w[i] - s * k[i]);
        let turned = dot(across, dk);
        let radial: [Self; 3] = core::array::from_fn(|i| {
            let (j, l) = ((i + 1) % 3, (i + 2) % 3);
            // `P`'s row: `1 − kᵢ²/|k|²` on the diagonal, read as the other
            // two squares over `|k|²`.
            let kept = (k[j].powi(2) + k[l].powi(2)) / big_k * e[i]
                - k[i] / big_k * (k[j] * e[j] + k[l] * e[l]);
            centre.radial[i] + (kept - k[i] / big_k * turned)
        });
        let rho = (radial[0].powi(2) + radial[1].powi(2) + radial[2].powi(2)).sqrt();
        let unit = Self::from_bounds(-1.0, 1.0);
        let n = radial.map(|x| {
            let d = x / rho;
            if d.is_finite_enclosure() {
                Self::from_bounds(d.0.lo().max(-1.0), d.0.hi().min(1.0))
            } else {
                unit
            }
        });
        let offset = centre.offset + (dot(n, e) - off(r, r_at));
        // The plain offset of a box about the axis takes the root of a sum
        // its rounding may carry past zero, and is then not certified;
        // this one is, since every input is.
        let met = |p: Self, q: Self| match (q.is_finite_enclosure(), p.is_certified()) {
            (true, true) => Self::meet_readings(p, || q),
            (true, false) => q,
            (false, _) => p,
        };
        crate::AxisFoot {
            radial: core::array::from_fn(|i| met(plain.radial[i], radial[i])),
            offset: met(plain.offset, offset),
        }
    }

    /// The exact expansions enclosed, and divided in interval arithmetic,
    /// where every input is a stated point within `2^±100`
    /// ([`crate::exact::cone_foot`]); the plain enclosure elsewhere,
    /// which is sound.
    fn cone_foot(
        at: [Self; 3],
        by: [Self; 3],
        apex: [Self; 3],
        k: [Self; 3],
        slope: Self,
    ) -> crate::ConeFoot<Self> {
        let points = |v: [Self; 3]| -> Option<[f64; 3]> {
            Some([
                stated_point(v[0])?,
                stated_point(v[1])?,
                stated_point(v[2])?,
            ])
        };
        let stated = || {
            let pts = [points(at)?, points(by)?, points(apex)?, points(k)?];
            let slope = stated_point(slope)?;
            crate::real::cone_foot_in_range(pts, slope)
                .then(|| crate::exact::cone_foot(pts, slope, &|e| enclose_expansion(e, 0.0)))
                .flatten()
        };
        stated().unwrap_or_else(|| crate::real::plain_cone_foot(at, by, apex, k, slope))
    }

    /// The sine rises with the slope and the cosine falls with its size,
    /// so each is read at the ends alone ([`slope_end`]). The decoration
    /// is the plain enclosure's, and a poison's pair is it.
    fn slope_sin_cos(self) -> (Self, Self) {
        let (sin, cos) = crate::real::plain_slope_sin_cos(self);
        let (lo, hi) = (self.0.lo(), self.0.hi());
        let least = if lo > 0.0 { lo } else { (-hi).max(0.0) };
        let read = |plain: Self, ends: Option<(f64, f64)>| {
            ends.map_or(plain, |(lo, hi)| {
                Self(cap_decoration(
                    DInterval::from_bounds(lo, hi),
                    plain.0.decoration(),
                ))
            })
        };
        let sines = || Some((slope_end(lo)?.0.0, slope_end(hi)?.0.1));
        let cosines = || Some((slope_end(hi.max(-lo))?.1.0, slope_end(least)?.1.1));
        (read(sin, sines()), read(cos, cosines()))
    }

    /// The exact expansion enclosed, and divided in interval arithmetic,
    /// where every input is a stated point within `2^±100`
    /// ([`crate::exact::sphere_offset`]); the plain enclosure elsewhere,
    /// which is sound.
    fn sphere_offset(at: [Self; 3], o: [Self; 3], r: Self) -> Self {
        let points = |v: [Self; 3]| -> Option<[f64; 3]> {
            Some([
                stated_point(v[0])?,
                stated_point(v[1])?,
                stated_point(v[2])?,
            ])
        };
        let stand = || {
            let (at, o, r) = (points(at)?, points(o)?, stated_point(r)?);
            crate::real::axis_foot_in_range([at, o, [0.0; 3], [0.0; 3]], r)
                .then(|| crate::exact::sphere_offset(at, o, r))?
        };
        let Some(stand) = stand() else {
            return crate::real::plain_sphere_offset(at, o, r);
        };
        let w: [Self; 3] = core::array::from_fn(|i| at[i] - o[i]);
        let rho = (w[0].powi(2) + w[1].powi(2) + w[2].powi(2)).sqrt();
        enclose_expansion(&stand, 0.0) / (rho + r)
    }

    /// The exact expansions enclosed, and divided in interval arithmetic,
    /// where every input is a stated point within `2^±100`
    /// ([`crate::exact::tube_stand`]); the plain enclosure elsewhere,
    /// which is sound.
    fn tube_stand(
        rho: Self,
        at: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        major: Self,
        minor: Self,
    ) -> Self {
        let exact = (|| {
            let points = |v: [Self; 3]| -> Option<[f64; 3]> {
                Some([
                    stated_point(v[0])?,
                    stated_point(v[1])?,
                    stated_point(v[2])?,
                ])
            };
            let [at, o, k, radii] = [
                points(at)?,
                points(o)?,
                points(k)?,
                points([rho, major, minor])?,
            ];
            if !crate::real::axis_foot_in_range([at, o, k, radii], 0.0) {
                return None;
            }
            let [rho, big, small] = radii;
            let (square, past, big_k) = crate::exact::tube_stand(rho, at, o, k, big, small)?;
            let big_k = enclose_expansion(&big_k, 0.0);
            // An exact square's enclosure: zero is the point zero, and any
            // other is far above the least normal number.
            let reach = (enclose_expansion(&square, 0.0) / big_k).sqrt();
            Some(enclose_expansion(&past, 0.0) / big_k / (reach + minor))
        })();
        exact.unwrap_or_else(|| crate::real::plain_tube_stand(rho, at, o, k, major, minor))
    }

    /// The exact expansions enclosed where every coefficient is a stated
    /// point whose digits an exact expansion keeps
    /// ([`crate::exact::quartic_sign_algebra`]); the plain enclosure
    /// elsewhere, which is sound.
    fn quartic_sign_algebra(p: Self, q_hat: Self, s: Self) -> [Self; 2] {
        let exact = (|| {
            crate::exact::quartic_sign_algebra(
                stated_point(p)?,
                stated_point(q_hat)?,
                stated_point(s)?,
            )
        })();
        exact.map_or_else(
            || crate::real::plain_quartic_sign_algebra(p, q_hat, s),
            |parts| parts.map(|e| enclose_expansion(&e, 0.0)),
        )
    }

    /// The exact expansions enclosed where every input is a stated point
    /// whose digits an exact expansion keeps
    /// ([`crate::exact::harmonic_belly`]) and the denominator is
    /// definitely positive; the plain enclosure elsewhere, which is
    /// sound. A frame lifted from `f64` states its axis and seam as
    /// enclosures of the polar factor, not as points, so it reads the
    /// plain enclosure ([`Real::harmonic_belly`]'s docs).
    fn harmonic_belly(curve: crate::StoredHarmonic<Self>, o: [Self; 3], n: [Self; 3]) -> Self {
        let plain = || crate::real::plain_harmonic_belly(curve, o, n);
        let point = |x: Self| stated_point(x).ok_or(());
        let points = |v: [Self; 3]| -> Result<[f64; 3], ()> {
            Ok([point(v[0])?, point(v[1])?, point(v[2])?])
        };
        let stated = (|| -> Result<_, ()> {
            Ok((
                crate::StoredHarmonic {
                    at: points(curve.at)?,
                    axis: points(curve.axis)?,
                    u_ref: points(curve.u_ref)?,
                    semi: (point(curve.semi.0)?, point(curve.semi.1)?),
                    phase: (point(curve.phase.0)?, point(curve.phase.1)?),
                },
                points(o)?,
                points(n)?,
            ))
        })();
        let Ok((curve, o, n)) = stated else {
            return plain();
        };
        let Some((squares, parts)) = crate::exact::harmonic_belly(curve, o, n) else {
            return plain();
        };
        let [big_a, big_b, d] = parts.map(|e| enclose_expansion(&e, 0.0));
        let rise = (big_a.powi(2) + big_b.powi(2)).sqrt() + d.abs();
        if !rise.ends().is_some_and(|x| x.lo() > 0.0) {
            return plain();
        }
        enclose_expansion(&squares, 0.0) / rise
    }

    /// **The unit's enclosure**, the one-column case of
    /// [`Real::enclose_rotation`]'s argument: for `v` with `g = |v|² − 1`
    /// and `η ≥ |g|`, `v/|v| = v·(1 + g)^(−1/2) = v − ½·g·v + v·Σₖ₌₂ cₖgᵏ`,
    /// so each component `vᵢ` lies within `ρᵢ = |vᵢ|·(3/8)·η²/(1 − η)` of
    /// `(v − ½·g·v)ᵢ`, answered so with outward rounding (a zero component
    /// stays zero); poisoned where `η` is not below one half, or a component
    /// does not certify.
    ///
    /// Stated as points (a direction lifted from `f64`), `g` and each
    /// `vᵢ − ½·g·vᵢ` are exact expansions enclosed once, as in
    /// [`Interval::enclose_rotation`]'s exact arm.
    fn enclose_unit(v: [Self; 3]) -> Option<[Self; 3]> {
        let exact = stated_points(&[v, v, v]).map(|a| a[0]);
        let gram = exact.map(|a| {
            let mut e = crate::exact::Expansion::default();
            for c in a {
                e.add_expansion(&crate::exact::Expansion::product(c, c));
            }
            e.add(-1.0);
            e
        });
        let g = match &gram {
            Some(gram) => enclose_expansion(gram, 0.0),
            None => v[0].powi(2) + v[1].powi(2) + v[2].powi(2) - Self::one(),
        };
        let eta = certified_hi(Real::abs(g));
        if eta.is_nan() || eta >= 0.5 {
            return Some([Self::from_bounds(f64::NAN, f64::NAN); 3]);
        }
        let e = Self::from_bounds(eta, eta);
        let lever = Self::from_f64(0.375) * e.powi(2) / (Self::one() - e);
        let half = Self::from_f64(0.5);
        Some(core::array::from_fn(|i| {
            let x = v[i];
            let rho = certified_hi(Real::abs(x) * lever);
            match (&gram, exact) {
                (Some(gram), Some(a)) => {
                    let mut w = crate::exact::Expansion::default();
                    w.add(a[i]);
                    w.add_expansion(&gram.scaled(-0.5 * a[i]));
                    enclose_expansion(&w, rho)
                }
                _ => x - half * g * x + Self::from_bounds(-rho, rho),
            }
        }))
    }

    /// The intersection of the two enclosures, as
    /// `Certification::meet` reads one: a refused reading refuses the
    /// meet, and the decoration is the weaker reading's.
    ///
    /// **A disjoint meet is a kernel defect, loud.** Two sound
    /// enclosures of one real cannot be disjoint, so an empty meet says
    /// one of the two spellings is wrong: it fails a debug assertion, and
    /// a release build answers NaI, poison every consumer refuses, never
    /// an empty or arbitrary interval
    /// (`meet_readings_of_two_disjoint_enclosures_is_a_defect`).
    fn meet_readings(first: Self, second: impl FnOnce() -> Self) -> Self {
        let second = second();
        if !first.is_certified() || !second.is_certified() {
            return Self(DInterval::nai());
        }
        let (lo, hi) = (
            first.0.lo().max(second.0.lo()),
            first.0.hi().min(second.0.hi()),
        );
        if lo.is_nan() || hi.is_nan() || lo > hi {
            debug_assert!(
                false,
                "meet_readings: two readings of one real are disjoint, [{}, {}] and [{}, {}]: \
                 one spelling is wrong",
                first.0.lo(),
                first.0.hi(),
                second.0.lo(),
                second.0.hi()
            );
            return Self(DInterval::nai());
        }
        let (a, b) = (first.0.decoration(), second.0.decoration());
        let weaker = if b < a { b } else { a };
        Self(DInterval::from_bounds(lo, hi).with_dec_capped(weaker))
    }

    fn is_bounded(self) -> bool {
        !Real::is_poison(self) && self.0.lo().is_finite() && self.0.hi().is_finite()
    }

    /// The hull `[⌊lo⌋, ⌊hi⌋]` — floor spans integers ⇒ the hull is the
    /// honest enclosure (containment is the contract; a step function
    /// has no tighter interval image). Decoration per IEEE 1788: a box
    /// spanning a jump degrades to `Def` (defined everywhere on the box,
    /// discontinuous in it); a jump-free box — including one whose
    /// infimum sits exactly on an integer, since the *restriction* of
    /// floor to such a box is still constant — keeps `Com`. (That last
    /// case is the one visible change from the pre-M5 inari backend,
    /// which charged the ambient discontinuity and returned `Dac`;
    /// semantics-diffs D8. Both are 1788-compliant — a decoration may
    /// always be weaker than the tightest true one — and the direction
    /// here is *less* poison, so nothing that used to decide stops
    /// deciding.) Empty/NaI propagate. Note `Def` still classifies
    /// through [`Decide`] (the threshold is `< Def`): a spanned floor
    /// step is honest discreteness, not a domain violation.
    fn floor(self) -> Self {
        Self(self.0.floor())
    }

    /// Sign transfer over enclosures: a `sign` enclosure strictly
    /// positive (`lo > 0`) yields `|self|`, strictly negative (`hi < 0`)
    /// yields `−|self|`, and an enclosure **containing zero** yields the
    /// two-sided hull `[−sup|self|, sup|self|]` with the decoration
    /// capped at `Def` (the function is defined everywhere but jumps at
    /// `sign = 0`; the hull also covers f64's signed-zero behavior —
    /// `copysign(x, ±0.0)` takes the zero's sign *bit*, so a one-sided
    /// choice at `lo ≥ 0` would fail containment of an f64 replay seeing
    /// `−0.0`). Strictness on both sides is deliberate for exactly that
    /// reason. In the sign-definite cases the result's decoration is
    /// capped by `sign`'s (the choice is only as trustworthy as the
    /// enclosure that made it). Empty/NaI in either operand propagates.
    /// Raw endpoint comparisons are scalar-implementation code (Q1's
    /// allowance, as in [`Real::min`] at `f64`).
    fn copysign(self, sign: Self) -> Self {
        if self.0.is_nai() || sign.0.is_nai() {
            return Self(DInterval::nai());
        }
        if self.0.is_empty() || sign.0.is_empty() {
            return Self(DInterval::empty());
        }
        let mag = self.0.abs();
        if sign.0.lo() > 0.0 {
            Self(cap_decoration(mag, sign.0.decoration()))
        } else if sign.0.hi() < 0.0 {
            Self(cap_decoration(-mag, sign.0.decoration()))
        } else {
            // Zero-containing sign: hull of ±|self|, decoration ≤ Def.
            let hulled = enclosure_hull_of(mag, -mag);
            Self(cap_decoration(
                hulled,
                sign.0.decoration().min(Decoration::Def),
            ))
        }
    }

    fn between(lo: Self, hi: Self) -> Self {
        Self(enclosure_hull_of(lo.0, hi.0))
    }

    /// The decision door over enclosures ([`Real::select_le_zero`]).
    ///
    /// **Decided** when the comparison holds at every point of the
    /// enclosure: `hi ≤ 0` selects `when_le`, `lo > 0` selects
    /// `when_gt`, each with its decoration capped by the DECIDING
    /// enclosure's — the choice is only as trustworthy as the enclosure
    /// that made it, the same convention as [`Real::copysign`]'s
    /// sign-definite arms.
    ///
    /// `hi ≤ 0` includes the point tie `[0, 0]`, and that is the whole
    /// difference from `copysign`: this door's tie-break keys on the
    /// value zero rather than a zero's sign BIT, so a point enclosure
    /// of zero names one real whose arm is the same for every `f64`
    /// replay inside it. `copysign` cannot decide there — an `f64`
    /// `-0.0` and `+0.0` are one enclosure and two different answers —
    /// which is why its zero-containing arm hulls and this one does
    /// not.
    ///
    /// **Undecided** (`lo ≤ 0 < hi`, necessarily of positive width) is
    /// the hull of the two candidates with the decoration capped at
    /// `Def`: the function is defined at every point of the box and
    /// discontinuous in it, and the honest answer is both branches.
    /// Never `Trv`, never empty, never a manufactured non-real — the
    /// question is real and DL6 forbids answering a real question with
    /// one. The hull is also the minimum that can hold: an `f64` point
    /// inside the decision's enclosure may sit on either side, so any
    /// enclosure of the true answer contains both candidates.
    ///
    /// Poison: NaI or empty in the DECISION propagates (no arm is
    /// readable); in a candidate it propagates only through the arm
    /// that reads it, including the hull ([`enclosure_hull_of`] is poison-
    /// first for exactly this reason). Raw endpoint comparisons are
    /// scalar-implementation code (Q1's allowance, as in [`Real::min`]
    /// at `f64`).
    fn select_le_zero(self, when_le: Self, when_gt: Self) -> Self {
        if self.0.is_nai() {
            return Self(DInterval::nai());
        }
        if self.0.is_empty() {
            return Self(DInterval::empty());
        }
        if self.0.hi() <= 0.0 {
            Self(cap_decoration(when_le.0, self.0.decoration()))
        } else if self.0.lo() > 0.0 {
            Self(cap_decoration(when_gt.0, self.0.decoration()))
        } else {
            Self(cap_decoration(
                enclosure_hull_of(when_le.0, when_gt.0),
                self.0.decoration().min(Decoration::Def),
            ))
        }
    }

    /// **Overrides** the defaulted squaring algorithm with the backend's
    /// dedicated integer power, per the override clause in
    /// [`Real::powi`]'s docs: the interval contract is a **tight
    /// enclosure of the true power**, and repeated interval
    /// multiplication is not tight for enclosures straddling zero
    /// (`[-1, 2]·[-1, 2] = [-2, 4]`, but `x² ∈ [0, 4]` — the dependency
    /// problem). Deterministic either way (D9).
    ///
    /// Poison is never laundered: NaI and the empty enclosure propagate
    /// through **every** exponent, *including `n == 0`* — in agreement
    /// with `f64`, whose `powi` guards `n == 0` to propagate NaN (the
    /// trait's poison-propagation clause; both scalars keep the poison
    /// flowing). The one remaining `n == 0` divergence is ±∞, and it is
    /// not powi's: `f64` keeps `(±∞)⁰ = 1` because infinity is not f64
    /// poison, while here `from_f64(±∞)` is already NaI — the ratified
    /// non-real mapping (module docs), decided at construction.
    fn powi(self, n: i32) -> Self {
        Self(self.0.powi(n))
    }

    /// The product by the point `k`, which the backend computes exactly
    /// for `k` a normal power of two wherever both results stay above the
    /// smallest normal ([`DInterval::scale_pow2`]).
    fn scale_pow2(self, k: f64) -> Self {
        Self(self.0.scale_pow2(k))
    }

    /// The pair `(sin(self), cos(self))`, each component an outward-padded
    /// enclosure of its own. No paired/fused override could do
    /// better: at interval type the two components are independent
    /// enclosures of the same input interval either way, and their mutual
    /// consistency is automatic — both bracket the truth over exactly
    /// `self` — so the pair *is* the two projections, by construction
    /// (the trait's bit-identity contract for the defaulted `sin`/`cos`
    /// projections holds trivially).
    fn sin_cos(self) -> (Self, Self) {
        (Self(self.0.sin()), Self(self.0.cos()))
    }

    fn left_out(self) -> Self {
        self * Self::from_bounds(-1.0, 1.0)
    }

    /// An enclosure at every `self`. An enclosure wholly within the
    /// series' reach is the series with its dropped tail enclosed (each
    /// dropped term is smaller than the one before and of the other
    /// sign, so the tail's factor lies in `[0, 1]`); any other is the
    /// difference as written, which encloses everywhere.
    fn less_sin(self) -> Self {
        if self.0.abs().hi() <= crate::real::LESS_SIN_SERIES_BELOW {
            crate::real::less_sin_series(self, Self::from_bounds(0.0, 1.0))
        } else {
            self - self.sin()
        }
    }

    /// Tight enclosure of the tangent; an enclosure containing a pole has
    /// unbounded range and a degraded decoration.
    fn tan(self) -> Self {
        Self(self.0.tan())
    }

    /// Tight enclosure of the arcsine over `self ∩ [-1, 1]`; clamping
    /// degrades the decoration (poison), a fully out-of-domain enclosure
    /// is empty.
    fn asin(self) -> Self {
        Self(self.0.asin())
    }

    /// Tight enclosure of the arccosine over `self ∩ [-1, 1]`; same
    /// clamp/poison behavior as [`Real::asin`].
    fn acos(self) -> Self {
        Self(self.0.acos())
    }

    /// Tight enclosure of the arctangent (total on ℝ).
    fn atan(self) -> Self {
        Self(self.0.atan())
    }

    /// Enclosure of the four-quadrant arctangent of `self` (= y) and `x`.
    /// An input box containing the origin (where the function is simply
    /// undefined) widens to the full `[-π, π]` hull and degrades the
    /// decoration to `Trv`; a box straddling the branch cut on the
    /// negative x-axis also widens to the full hull, decorated `Def` —
    /// defined everywhere on the box, discontinuous inside it, which is
    /// exactly the `floor`-style honest-discreteness case and still
    /// classifies. A box on the *closed upper* half-plane with `x < 0`
    /// touches the ray but not the cut: it is continuous there and keeps
    /// `Com` (semantics-diffs D2; the pre-M5 inari backend said `Dac`,
    /// also compliant, just weaker). The origin-box hull is likewise
    /// wider than inari's quadrant-tight one (D4) — at `Trv` that value
    /// can decide nothing regardless.
    fn atan2(self, x: Self) -> Self {
        Self(self.0.atan2(x.0))
    }

    /// `atan2`, which answers a box that holds the origin uncertified.
    fn direction_angle(self, x: Self) -> Self {
        self.atan2(x)
    }

    /// The interval **envelope** minimum `[min(a.lo, b.lo),
    /// min(a.hi, b.hi)]` — the tight enclosure of `min(x, y)` over the
    /// operand enclosures, the lattice-operation reading of [`Real::min`]
    /// generalized to sets. Empty and NaI inputs propagate, satisfying
    /// the trait contract's poison-propagation intent (there is no
    /// "tie-keeps-self" at interval type: ties are a point notion, and
    /// the envelope contains both choices).
    fn min(self, other: Self) -> Self {
        Self(self.0.min_i(other.0))
    }

    /// The interval envelope maximum — same contract as [`Real::min`]'s
    /// override above, mirrored.
    fn max(self, other: Self) -> Self {
        Self(self.0.max_i(other.0))
    }
}

/// The enclosure's exact endpoints — a bracket read, never a
/// certification: that door is [`crate::real::CertifiedEnclosure`],
/// implemented just below, and where a `Bounds` bound may be written is
/// [`Bounds`]'s scope rule. Poison surfaces honestly: NaI **and**
/// the empty enclosure both yield NaN from both accessors, so either
/// bracket fails every downstream `residual ≤ ε` certification loudly
/// (D4 ¶2) — `NaN ≤ ε` is false under every comparison direction.
///
/// The empty enclosure deliberately does NOT surface as IEEE 1788's
/// canonical reversed pair (+∞, −∞): that pair's *upper* accessor is −∞,
/// which would PASS a `residual.hi() ≤ ε` certification check for a
/// residual that was poisoned to empty — the exact laundering D4 ¶2
/// exists to prevent. (The backend stores empty as NaN bounds, so this
/// holds by construction rather than by a wrapper guard; under the
/// pre-M5 inari backend the guard was explicit here.) Empty and NaI are
/// therefore indistinguishable
/// through `Bounds`, on purpose: failing certification outranks
/// IEEE 1788 representational honesty. (Code that needs to tell them
/// apart is driver/diagnostic code, which sees the decoration through
/// [`Decide::sign_within`]'s [`MarginKind::Invalid`](crate::MarginKind::Invalid), not through this
/// trait.)
impl Interval {
    /// Certified, with both ends finite: an enclosure a centered form can
    /// take a point of, and add to.
    fn is_finite_enclosure(self) -> bool {
        self.is_certified() && self.0.lo().is_finite() && self.0.hi().is_finite()
    }
}

impl Bounds for Interval {
    fn ends(self) -> Option<crate::Ends> {
        self.is_certified()
            .then(|| crate::Ends::of(self.0.lo(), self.0.hi()))
            .flatten()
    }

    fn on_value<H: crate::BracketHalf<Self>>(half: H) -> H::Out {
        half.run()
    }
}

/// The certified door, refusing exactly where [`Decide::sign_within`]
/// does ([`Interval::is_certified`]).
///
/// A `Trv` enclosure with finite endpoints — `sqrt([−1, 4])` clamping to
/// `[0, 2]` — is the case that needs it: it is a perfectly sound
/// bracket, so [`Bounds`] reports it unchanged and must, while
/// certification has to see the violation.
///
/// [`Interval::from_certified`] reads both halves rather than collapsing
/// them: [`Bounds`] hands over the sound endpoints and this door hands
/// over the verdict, which caps the crossing's decoration. Nothing is
/// laundered — a refused value arrives at `Trv`, which every
/// certification door refuses.
impl crate::real::CertifiedEnclosure for Interval {
    fn bracket_read(self) -> Interval {
        self
    }

    fn certified_bracket(self) -> Option<crate::Ends> {
        self.ends()
    }

    fn carried<C: Clone + core::fmt::Debug + Send + Sync + 'static>(record: C) -> C {
        record
    }

    fn held<C: Clone + core::fmt::Debug + Send + Sync + 'static>(held: &C) -> &C {
        held
    }

    fn admit<C: Clone + core::fmt::Debug + Send + Sync + 'static>(
        value: C,
        _: crate::real::door::AdmitDoor,
    ) -> crate::real::Admission<C> {
        crate::real::Admission::of(value)
    }
}

/// Span selection as **containment**: the inclusive hull of the spans
/// overlapped by `[lo, hi]` (each end located by the f64 tie-break —
/// see [`crate::spline::locate`]'s module docs). Sound because every
/// span's polynomial extension agrees with the curve on the span
/// itself, so hulling the per-span interval evaluations over the box
/// contains the true image.
///
/// It reads the stored **bracket**, not the certificate: a `Trv`
/// enclosure is a sound bracket and locates, and its decoration rides
/// through to whichever reader certifies. A NaI (NaN ends) or an empty
/// enclosure (inverted ends) is no bracket, so it locates nothing.
impl crate::spline::SpanLocate for Interval {
    /// A blend's `t` inside `[0, 1]` over finite `x` and `y`: the hull
    /// of the step at the eight corners. `x + (y − x)·t` is linear in
    /// `x`, in `y` and in `t` separately, so its range over the box is
    /// attained at a corner, and each corner, a step of three points,
    /// is enclosed outward; the inputs' widths are met, not multiplied
    /// (the expression reads `x` twice). The hull carries the
    /// expression's decoration, the weakest of its inputs' and steps':
    /// corners built from fresh points are `Com`, and an input that is
    /// not certified must not come out certified. Otherwise (an
    /// unblend's `t` above `1`, an unbounded or poison input) the
    /// expression.
    fn homogeneous_step(x: Self, y: Self, t: Self) -> Self {
        let plain = x + (y - x) * t;
        let (xl, xh, yl, yh) = (x.0.lo(), x.0.hi(), y.0.lo(), y.0.hi());
        let (tl, th) = (t.0.lo(), t.0.hi());
        let finite = [xl, xh, yl, yh].iter().all(|v| v.is_finite());
        if !(finite && tl >= 0.0 && th <= 1.0) {
            return plain;
        }
        let corner = |a: f64, b: f64, s: f64| {
            let (a, b, s) = (
                Self(DInterval::point(a)),
                Self(DInterval::point(b)),
                Self(DInterval::point(s)),
            );
            a + (b - a) * s
        };
        let mut acc = corner(xl, yl, tl);
        for (a, b, s) in [
            (xl, yl, th),
            (xl, yh, tl),
            (xl, yh, th),
            (xh, yl, tl),
            (xh, yl, th),
            (xh, yh, tl),
            (xh, yh, th),
        ] {
            acc = Self(enclosure_hull_of(acc.0, corner(a, b, s).0));
        }
        Self(cap_decoration(acc.0, plain.0.decoration()))
    }

    fn locate_spans<'a>(
        self,
        knots: &'a crate::spline::KnotVector,
    ) -> Option<crate::spline::SpanSet<'a>> {
        let range = crate::spline::ParamRange::new(self.0.lo(), self.0.hi())?;
        let (first, last) = knots.span_range(range);
        Some(crate::spline::SpanSet { first, last })
    }

    fn enclosure_hull(self, other: Self) -> Self {
        // The convex hull with poison-first semantics — the
        // evaluation hull `enclosure_hull_of` below, which this calls
        // (NaI/empty propagate; 1788's empty-absorbing hull would drop
        // poison).
        Self(enclosure_hull_of(self.0, other.0))
    }

    fn clip_to(self, lo: f64, hi: f64) -> Self {
        // A narrowing that keeps the decoration: the rebuilt bounds are
        // capped at `self`'s, so an uncertified value stays uncertified.
        let (l, h) = (self.0.lo().max(lo), self.0.hi().min(hi));
        let meets = matches!(
            l.partial_cmp(&h),
            Some(core::cmp::Ordering::Less | core::cmp::Ordering::Equal)
        );
        if self.0.is_nai() || self.0.is_empty() || !meets {
            return self;
        }
        Self(cap_decoration(
            DInterval::from_bounds(l, h),
            self.0.decoration(),
        ))
    }

    fn restrict_windows<const N: usize>(
        windows: [&[Self]; N],
        span: crate::spline::Span<'_>,
        held: &[Self],
        ends: (f64, f64),
        _held_ends: (Self, Self),
    ) -> [Vec<Self>; N] {
        // The certified restriction reads the knots' `f64` vector (C6's
        // interim), which a carrier's point knots have; the held values
        // are checked for length only, as at every scalar.
        if held.len() != span.structure().len() {
            return core::array::from_fn(|_| vec![Self::from_f64(f64::NAN); span.degree() + 1]);
        }
        span.bernstein_rows(windows, ends)
    }

    fn point_value(self) -> Option<f64> {
        self.ends()?.point()
    }

    fn same_in_every_channel(self, other: Self) -> bool {
        self.same_structure(other)
    }

    fn unasked_ends(self) -> Option<(f64, f64)> {
        let (lo, hi) = (self.0.lo(), self.0.hi());
        (!self.is_poison() && lo <= hi).then_some((lo, hi))
    }

    fn structure_ends(self) -> Option<crate::Ends> {
        self.ends()
    }

    fn structure_positive(self) -> bool {
        self.ends().is_some_and(|x| x.lo() > 0.0)
    }

    fn plain_constant(self) -> Option<f64> {
        self.point_value()
    }

    fn read_exactly<const N: usize>(exact: [Self; N], _: impl FnOnce() -> [Self; N]) -> [Self; N] {
        exact
    }

    fn moving_as<const N: usize>(
        exact: [Self; N],
        _: &[Self],
        _: impl FnOnce() -> [Self; N],
    ) -> [Self; N] {
        exact
    }

    fn split_projective<A: crate::spline::ProjectiveSplit<Self>>(arm: A) -> A::Out {
        arm.enclosure()
    }
}

/// Certified sign classification of an enclosure `[lo, hi]` against a
/// [`Band`](crate::Band) — the interval instantiation of the single door from numbers
/// to decisions.
///
/// **Poison first**: a decoration below [`Decoration::Def`] refuses to
/// classify at all, yielding [`MarginKind::Invalid`](crate::MarginKind::Invalid). This covers NaI
/// (`Ill`), the empty enclosure (`Trv`), and — the crucial case — a
/// *plausible-looking* enclosure whose computation violated a domain
/// somewhere (`Trv` via clamping, e.g. `sqrt([-1, 4]) = [0, 2]`). The
/// threshold is `Def` by design: `Def` and above certify the expression
/// was defined on the entire input box, which is exactly what a sound
/// branch needs; continuity (`Dac`) and boundedness (`Com`) are not
/// required for a sign decision.
///
/// For a healthy enclosure the classification is set inclusion against
/// the same closed regions the `f64` classifier uses:
///
/// - `[lo, hi] ⊆ [−zero, zero]` — every enclosed value is coincident —
///   [`Sign::Zero`];
/// - `lo ≥ escalate` — every enclosed value has full clearance —
///   [`Sign::Positive`]; mirrored for [`Sign::Negative`];
/// - of what is left, against a claim's band ([`Against`]),
///   `lo ≥ −zero` — no enclosed value is past the bound — [`Sign::Zero`],
///   and asked whether it lies past the band, `−escalate < lo` and `hi < escalate` — no
///   enclosed value is past the band — [`Sign::Zero`];
/// - anything else is [`OpenSign`] with
///   [`MarginKind::Enclosure`](crate::MarginKind::Enclosure) carrying the exact bounds.
///
/// Consequences, both deliberate: an enclosure *straddling* a region
/// boundary is indeterminate (subdivide and re-run — Q1's driver), and a
/// **point** enclosure inside the open ambiguity band `(zero, escalate)`
/// is indeterminate *even though it is exact* — the sliver band is a
/// design statement about sound geometry, not a noise model (the ratified
/// reading in `crate::predicate`'s module docs), so certifying the point
/// changes nothing.
///
/// **Driver termination rule.** The second consequence generalizes: a
/// refusal is **terminal** where no smaller box could decide it, and the
/// driver then escalates it as a genuine D4 ¶3 sliver, never retries it as
/// a resolution failure. A plain reading's
/// [`MarginKind::Enclosure`](crate::MarginKind::Enclosure) lying **wholly
/// inside one open sliver band** `(zero, escalate)`, or its mirror
/// `(-escalate, -zero)`, is one: a smaller box's lies inside it, and the
/// band is semantically indeterminate at *any* width, down to a point.
/// That is what this impl classifies. A margin less a bound can still
/// leave the band as the bound shrinks, so its decision asks more
/// ([`OpenSign::terminal_sliver`],
/// [no smaller bound decides it](crate::Allowance::no_smaller_bound_decides)).
/// [`MarginKind::Invalid`](crate::MarginKind::Invalid) outcomes split for the driver too: a
/// domain-clamp `Invalid` (`Trv` from partial clamping) may cure under
/// subdivision — the violating sub-box shrinks away — while a NaI
/// `Invalid` never cures.
impl Decide for Interval {
    /// The certified upper end, which no member passes.
    fn reach_over(self) -> crate::solved::Reach {
        crate::solved::Reach::metres(self.enclosure_probe().map_or(f64::NAN, |(_, hi)| hi))
    }

    fn enclosure_probe(self) -> Option<(f64, f64)> {
        use crate::real::CertifiedEnclosure as _;
        self.certified_bracket().map(crate::Ends::pair)
    }

    fn sign_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        let against = against.into();
        let band = against.band();
        if !self.is_certified() {
            return Err(OpenSign {
                margin: MarginDiag::INVALID,
                band,
                terminal_sliver: false,
            });
        }
        let (lo, hi) = (self.0.lo(), self.0.hi());
        let margin = MarginDiag::enclosure(lo, hi);
        let sign = if -band.zero() <= lo && hi <= band.zero() {
            Sign::Zero
        } else if lo >= band.escalate() {
            Sign::Positive
        } else if hi <= -band.escalate() {
            Sign::Negative
        } else if against.answered_over(lo, hi) {
            Sign::Zero
        } else {
            // The curability verdict: wholly inside one open sliver
            // band, no subdivision decides a plain reading.
            let terminal_sliver = margin.in_one_sliver(band);
            return Err(OpenSign {
                margin,
                band,
                terminal_sliver,
            });
        };
        Ok(SettledSign { sign, margin })
    }
}

/// Replaces `x`'s decoration with `min(x.decoration(), floor)` — the
/// derivative channel's honesty floor for the kink selectors below: a
/// tangent selected or hulled by comparing *values* is only as
/// trustworthy as those values, so their decoration caps it. Poison
/// shapes pass through unchanged (NaI stays NaI; an empty interval can
/// only carry `Trv`, already the minimum).
fn cap_decoration(x: DInterval, floor: Decoration) -> DInterval {
    x.with_dec_capped(floor)
}

/// The evaluation hull over the wrapped value — the operation
/// [`crate::SpanLocate::enclosure_hull`] names at this scalar, shared by
/// `copysign` and the kink selectors; certification's refusing hull is
/// [`Certification::hull`](certification::Certification::hull), a
/// different operation under a different name.
///
/// The convex hull of two decorated values, decorated with the *minimum*
/// of their decorations — deliberately NOT IEEE 1788's set-operation
/// convention (which would drop to `Trv` unconditionally): the hull here
/// is not a set operation on unrelated intervals but the subgradient
/// convention for a tie region (see [`KinkJacobian`]) — at the kink
/// selectors the two values are the branches' tangents — and each
/// operand keeps its own computation history. Poison first: either
/// operand NaI ⇒ NaI, either empty ⇒ empty (1788's "empty absorbs into
/// the hull" would *drop* a poisoned tangent — the opposite of poison
/// propagation).
fn enclosure_hull_of(x: DInterval, y: DInterval) -> DInterval {
    if x.is_nai() || y.is_nai() {
        return DInterval::nai();
    }
    if x.is_empty() || y.is_empty() {
        return DInterval::empty();
    }
    // The backend's `hull` carries `min` of the operand decorations by
    // design (semantics-diffs D7) — the same non-1788 convention this
    // function was written to express, so the two now agree by
    // construction. The empty guard above still differs from `hull`'s own
    // absorb-empty rule, deliberately (see the doc comment).
    x.hull(y)
}

/// Interval kink selectors (see [`KinkJacobian`] in `crate::dual` for the
/// contract, and `crate::dual`'s module docs for the ratified
/// conventions). All three are *value* computations — honest enclosures
/// of subgradients — never decisions: no `Indeterminate` is produced
/// here, and raw endpoint comparisons are allowed because this is scalar-
/// implementation code (Q1's allowance, same as [`Real::min`] at `f64`).
///
/// **Decoration convention (pinned under test, revisitable at M6):** each
/// selector's output decoration is capped by the decoration of the
/// *value(s)* that steered it — a sign factor read off a domain-violated
/// (`Trv`) value is itself only `Trv`-trustworthy, and a tangent chosen
/// by comparing `Trv` values likewise. In the clean (`Com`) case this is
/// a no-op. Nothing in M0 branches on derivative decorations ([`Decide`]
/// for duals classifies values only; `Bounds` for duals is the **value
/// channel's** bracket with the tangent discarded, so it does not read a
/// derivative decoration either). The
/// conclusion is unchanged: this convention is about honest bookkeeping,
/// not behavior.
impl KinkJacobian for Interval {
    /// `[1, 1]` when the value enclosure lies in `[0, ∞)` (including the
    /// point zero — matching `f64`'s `+1`-at-zero subgradient pick; an
    /// endpoint `-0.0` compares `≥ 0`), `[−1, −1]` in `(−∞, 0]`, and the
    /// honest straddle hull `[−1, 1]` otherwise. Empty/NaI propagates.
    /// Decoration: the value's own (the factor is exact; its
    /// trustworthiness is exactly the value's).
    fn abs_sign_factor(self) -> Self {
        if self.0.is_nai() {
            return Self(DInterval::nai());
        }
        if self.0.is_empty() {
            return Self(DInterval::empty());
        }
        let factor = if self.0.lo() >= 0.0 {
            DInterval::from_bounds(1.0, 1.0)
        } else if self.0.hi() <= 0.0 {
            DInterval::from_bounds(-1.0, -1.0)
        } else {
            DInterval::from_bounds(-1.0, 1.0)
        };
        Self(cap_decoration(factor, self.0.decoration()))
    }

    type Settle = Decoration;

    /// [`cap_decoration`]: the decided slot is only as trustworthy as
    /// the values that decided it.
    fn settle(self, cap: Decoration) -> Self {
        Self(cap_decoration(self.0, cap))
    }

    type Tie = Decoration;

    /// [`enclosure_hull_of`], capped by `cap` as a decided slot is.
    fn tangent_hull(self, other: Self, cap: Decoration) -> Self {
        Self(cap_decoration(enclosure_hull_of(self.0, other.0), cap))
    }

    /// Strict separation selects (`self` certainly below keeps its own
    /// tangent, `other` certainly below takes the other's); any overlap —
    /// including a single shared endpoint, and in particular equal point
    /// values with different tangents — hulls both tangents
    /// ([`enclosure_hull_of`]). Strictness is deliberate: with touching
    /// enclosures the minimum can sit *at* the tie, where the true
    /// one-sided derivatives are both branches' — only strict separation
    /// certifies a single branch. Empty/NaI **values** poison the tangent
    /// (both channels of a poisoned `min` are poison, mirroring `f64`'s
    /// NaN guard); the result's decoration is capped by the deciding
    /// values' ([`cap_decoration`]).
    fn min_kink(self, other: Self) -> Kink<Self> {
        if self.0.is_nai() || other.0.is_nai() {
            return Kink::Every(Self(DInterval::nai()));
        }
        if self.0.is_empty() || other.0.is_empty() {
            return Kink::Every(Self(DInterval::empty()));
        }
        let cap = self.0.decoration().min(other.0.decoration());
        if self.0.hi() < other.0.lo() {
            Kink::First(cap)
        } else if other.0.hi() < self.0.lo() {
            Kink::Second(cap)
        } else {
            Kink::Hull(cap)
        }
    }

    /// `[0, 0]` when the value enclosure certainly spans no integer step
    /// (its floor image is a single integer — the box sits on one
    /// plateau, where the derivative is exactly 0), and the honest jump
    /// enclosure `[0, +∞]` when it may span one (floor is nondecreasing,
    /// so every difference quotient over the box is ≥ 0, and across a
    /// step they are unbounded — `[0, 0]` there would falsify the
    /// mean-value enclosure `f(y) − f(x) ∈ factor·(y − x)` that makes
    /// derivative enclosures certifiable). A point enclosure exactly at
    /// an integer is on a plateau (`[0, 0]`), matching `f64`'s
    /// branch-consistent 0 at integers. Empty/NaI propagates.
    /// Decoration: the value's own on a plateau; capped at `Def` across
    /// a jump (mirroring the value channel's floor decoration).
    fn floor_jacobian_factor(self) -> Self {
        if self.0.is_nai() {
            return Self(DInterval::nai());
        }
        if self.0.is_empty() {
            return Self(DInterval::empty());
        }
        let stepped = self.0.floor();
        if stepped.lo() == stepped.hi() {
            Self(cap_decoration(
                DInterval::from_bounds(0.0, 0.0),
                self.0.decoration(),
            ))
        } else {
            Self(cap_decoration(
                DInterval::from_bounds(0.0, f64::INFINITY),
                self.0.decoration().min(Decoration::Def),
            ))
        }
    }

    /// `[0, 0]` for every nonempty enclosure — `x⁰` is the constant 1
    /// over any box, so the exact tangent factor is zero — with the
    /// zero's decoration capped by the value's (a `Trv`-or-worse value
    /// yields a zero that refuses classification instead of a fresh
    /// clean constant — the #126 laundering fix). Empty/NaI propagates.
    fn powi_zero_deriv_factor(self) -> Self {
        if self.0.is_nai() {
            return Self(DInterval::nai());
        }
        if self.0.is_empty() {
            return Self(DInterval::empty());
        }
        Self(cap_decoration(
            DInterval::from_bounds(0.0, 0.0),
            self.0.decoration(),
        ))
    }

    /// NaI unless the gap's slot is the certified point zero. Not the
    /// entire line, which a zero factor takes back to a clean zero: what
    /// the slope is unknown of is the form, not this one number.
    fn known_while_still(self, gap: Self) -> Self {
        if gap.is_certified() && gap.0.lo() == 0.0 && gap.0.hi() == 0.0 {
            self
        } else {
            Self(DInterval::nai())
        }
    }

    /// Sign-definite `sign` scales by `±abs_sign_factor(self)` (σ applied
    /// as an exact negation of each slot's product — no extra rounding),
    /// decoration capped by `sign`'s; a `sign` enclosure **containing
    /// zero** yields the entire line in every slot, decorated ≤ `Def` —
    /// the sign flip is a jump of `2·|self|` over zero width in `sign`,
    /// so no finite tangent enclosure is honest (module-doc convention).
    /// The `sign` tangent is discarded (σ is locally constant in `sign`
    /// wherever it is not jumping, and the jump case is already the
    /// entire line). Empty/NaI in either value poisons.
    fn copysign_kink(self, sign: Self) -> Scale<Self> {
        if self.0.is_nai() || sign.0.is_nai() {
            return Scale::Every(Self(DInterval::nai()));
        }
        if self.0.is_empty() || sign.0.is_empty() {
            return Scale::Every(Self(DInterval::empty()));
        }
        let negative = sign.0.hi() < 0.0;
        if sign.0.lo() > 0.0 || negative {
            Scale::By {
                factor: self.abs_sign_factor(),
                negate: negative,
                settle: sign.0.decoration(),
            }
        } else {
            Scale::Every(Self(cap_decoration(
                DInterval::entire(),
                self.0
                    .decoration()
                    .min(sign.0.decoration())
                    .min(Decoration::Def),
            )))
        }
    }

    /// [`Real::select_le_zero`]'s tangent, arm for arm: a decided
    /// decision enclosure keeps that arm's tangent with the decoration
    /// capped by the decision's; an undecided one hulls both
    /// ([`enclosure_hull_of`]), decorated ≤ `Def` — the same tie-region
    /// subgradient convention as [`KinkJacobian::min_kink`]. The
    /// decision's NaI/empty poisons; a candidate tangent's poisons only
    /// through the arm that reads it.
    fn select_le_zero_kink(self) -> Kink<Self> {
        if self.0.is_nai() {
            return Kink::Every(Self(DInterval::nai()));
        }
        if self.0.is_empty() {
            return Kink::Every(Self(DInterval::empty()));
        }
        if self.0.hi() <= 0.0 {
            Kink::First(self.0.decoration())
        } else if self.0.lo() > 0.0 {
            Kink::Second(self.0.decoration())
        } else {
            Kink::Hull(self.0.decoration().min(Decoration::Def))
        }
    }

    /// [`KinkJacobian::min_kink`] mirrored: strict separation selects the
    /// certainly-greater argument's tangent, any overlap hulls. Same
    /// poison and decoration conventions.
    fn max_kink(self, other: Self) -> Kink<Self> {
        if self.0.is_nai() || other.0.is_nai() {
            return Kink::Every(Self(DInterval::nai()));
        }
        if self.0.is_empty() || other.0.is_empty() {
            return Kink::Every(Self(DInterval::empty()));
        }
        let cap = self.0.decoration().min(other.0.decoration());
        if self.0.lo() > other.0.hi() {
            Kink::First(cap)
        } else if other.0.lo() > self.0.hi() {
            Kink::Second(cap)
        } else {
            Kink::Hull(cap)
        }
    }
}

/// **The frame two directions that are certified points name**: the
/// columns `[u, v, w]` that [`crate::RigidMotion::squared`] mints from them
/// at `f64`, read by [`Real::enclose_rotation`] as a stored frame is.
/// `None` where an entry is no point.
#[expect(
    clippy::disallowed_methods,
    reason = "a stated frame is the raw door's own mint at `f64`, enclosed"
)]
fn stated_frame(w: [Interval; 3], u: [Interval; 3]) -> Option<[[Interval; 3]; 3]> {
    let at = |[x, y, z]: [Interval; 3]| {
        Some(crate::Vec3::new(
            stated_point(x)?,
            stated_point(y)?,
            stated_point(z)?,
        ))
    };
    let minted = crate::RigidMotion::<f64>::squared(crate::Point3::origin(), at(w)?, at(u)?);
    let column = |d: crate::UnitVec3<f64>| {
        let c = d.get();
        // from_f64: concrete — a frame minted at f64 is a choice, held as the f64s it is
        [c.x, c.y, c.z].map(Interval::from_f64)
    };
    Interval::enclose_rotation([column(minted.u()), column(minted.v()), column(minted.w())])
}

/// The stated entries of `m` as `f64`s, where every one is a certified
/// finite point no product of two of which leaves the normal range
/// ([`Interval::enclose_rotation`]'s exact arm); `None` otherwise.
fn stated_points(m: &[[Interval; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let tiny = 2f64.powi(-400);
    let mut out = [[0.0; 3]; 3];
    for (j, col) in m.iter().enumerate() {
        for (r, x) in col.iter().enumerate() {
            let at = stated_point(*x)?;
            if at != 0.0 && at.abs() < tiny {
                return None;
            }
            out[j][r] = at;
        }
    }
    Some(out)
}

/// `x` as the `f64` it states, where it is a certified finite point (its
/// two ends one bit pattern); `None` otherwise ([`Real::stated_point`]).
fn stated_point(x: Interval) -> Option<f64> {
    let (lo, hi) = (x.0.lo(), x.0.hi());
    (x.is_certified() && lo.to_bits() == hi.to_bits() && lo.is_finite()).then_some(lo)
}

/// The exact foot of stated inputs ([`crate::exact::axis_foot`]),
/// enclosed and divided in interval arithmetic; `None` where one is past
/// `2^±100` or an expansion is not finite.
fn stated_axis_foot([at, by, o, k]: [[f64; 3]; 4], r: f64) -> Option<crate::AxisFoot<Interval>> {
    if !crate::real::axis_foot_in_range([at, by, o, k], r) {
        return None;
    }
    let (radial, big_k, stand) = crate::exact::axis_foot(at, by, o, k, r)?;
    let big_k = enclose_expansion(&big_k, 0.0);
    let radial = radial.map(|e| enclose_expansion(&e, 0.0) / big_k);
    // A sum of squares is no less than zero, which its outward rounding
    // may cross for a point on the axis.
    let squares = radial[0].powi(2) + radial[1].powi(2) + radial[2].powi(2);
    let rho = squares.max(<Interval as Real>::zero()).sqrt();
    // from_f64: concrete — the stated radius
    let r = <Interval as Real>::from_f64(r);
    Some(crate::AxisFoot {
        radial,
        offset: enclose_expansion(&stand, 0.0) / (big_k * (rho + r)),
    })
}

/// The lower and upper ends of the sine and of the cosine at the slope
/// `k`: the double-double's head ([`crate::exact::slope_sin_cos`]) and the
/// `f64` beside it on each side its tail and the double-double's error
/// reach; past its range, the `f64`s beside the limit
/// ([`crate::real::slope_limit`]). No end is past one. `None` for NaN;
/// zero is exact.
fn slope_end(k: f64) -> Option<((f64, f64), (f64, f64))> {
    if k == 0.0 {
        return Some(((0.0, 0.0), (1.0, 1.0)));
    }
    let within = |(lo, hi): (f64, f64), least: f64| (lo.max(least), hi.min(1.0));
    let (sin, cos) = if let Some((sin, cos)) = crate::exact::slope_sin_cos(k) {
        let ends = |x: crate::exact::Dd| {
            let slack = x.hi().abs() * crate::exact::SLOPE_ERROR;
            let (down, up) = (x.lo() - slack < 0.0, x.lo() + slack > 0.0);
            (
                if down { x.hi().next_down() } else { x.hi() },
                if up { x.hi().next_up() } else { x.hi() },
            )
        };
        (ends(sin), ends(cos))
    } else if k.is_nan() {
        return None;
    } else {
        let (sin, cos) = crate::real::slope_limit(k);
        let beside = |x: f64| (x.next_down(), x.next_up());
        (beside(sin), beside(cos))
    };
    Some((within(sin, -1.0), within(cos, 0.0)))
}

/// An exact expansion's value, widened by `±slack`, enclosed: every
/// component but the largest, and the slack, summed outward first at
/// their own small scale, then the largest added once, so the one
/// rounding at the value's scale is the last (about an ulp wide).
fn enclose_expansion(e: &crate::exact::Expansion, slack: f64) -> Interval {
    // from_f64: concrete — an expansion's components, each an exact f64
    let from = <Interval as Real>::from_f64;
    // No slack is the exact zero, not `[−0, 0]`: an exact frame's zero
    // entry reads as the zero a mint at the scalar writes.
    let small = if slack > 0.0 {
        Interval::from_bounds(-slack, slack)
    } else {
        <Interval as Real>::zero()
    };
    match e.components().split_last() {
        None => small,
        Some((&head, rest)) => rest.iter().fold(small, |acc, &c| acc + from(c)) + from(head),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use crate::test_support::RawEnds as _;
    use proptest::prelude::*;

    use super::*;
    use crate::predicate::Band;
    use crate::real::powi_by_squaring;

    // Global-state discipline (see `crate::tolerance`'s test module): all
    // bands here are built purely via `Band::new`; the tolerance-coupled
    // path at interval type lives in its own integration binary
    // (`tests/interval_band.rs`), i.e. its own process.
    //
    // Truth-containment discipline (module docs): assertions about
    // transcendental results only ever check containment of *known true
    // values* (π/6's sine is exactly 1/2) or of identities (sin² + cos² =
    // 1) — never containment of libm-computed f64 results, which can
    // legitimately fall outside a tight enclosure. Exact single ops
    // (+, −, ·, /, sqrt) are correctly rounded at f64, so their f64
    // results ARE asserted contained.

    /// Shorthand: the enclosure [lo, hi].
    fn iv(lo: f64, hi: f64) -> Interval {
        Interval::from_bounds(lo, hi)
    }

    /// **A halving pads nothing at any normal magnitude.** The product
    /// by a point power of two is exact wherever the scaled endpoints
    /// stay normal: under the backend's 2Prod floor (about `2⁻⁹⁵⁹`),
    /// where the general product cannot certify an exact corner, it
    /// would pad one step. So `x · ½`, `½ · x`, `x · (−½)` and
    /// `scale_pow2` all read the exact half here, and a halving by `·½`
    /// pads nothing.
    /// **Two disjoint readings of one real are a kernel defect, loud**
    /// (`Real::meet_readings`): `[1, 2]` and `[3, 4]` cannot both enclose
    /// one real, so a debug build fails its assertion and a release build
    /// answers NaI, never an empty or arbitrary interval.
    /// **The polar enclosure's poison arm, at its threshold**: a frame
    /// stretched along `x̂` so that `G = MᵀM − I` is `diag(g, 0, 0)`, its
    /// determinant positive. Just under `g = ½` the read encloses a
    /// rotation; just over it, where the remainder bound no longer holds,
    /// it answers poison rather than a box that may miss the polar factor.
    #[test]
    fn a_frame_stretched_past_half_its_gram_defect_reads_poison() {
        let read = |g: f64| {
            let s = (1.0 + g).sqrt();
            let col = |k: usize, x: f64| -> [Interval; 3] {
                core::array::from_fn(|i| Interval::from_f64(if i == k { x } else { 0.0 }))
            };
            <Interval as Real>::enclose_rotation([col(0, s), col(1, 1.0), col(2, 1.0)])
                .expect("Interval encloses")
        };
        let below = read(0.49);
        assert!(
            !Real::is_poison(below[0][0]) && below[0][0].lo() <= 1.0 && 1.0 <= below[0][0].hi(),
            "η 0.49 encloses the identity: {:?}",
            below[0][0]
        );
        let over = read(0.501);
        assert!(
            over.iter().flatten().all(|x| Real::is_poison(*x)),
            "η past ½ reads poison: {over:?}"
        );
    }

    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "two readings of one real are disjoint")
    )]
    fn meet_readings_of_two_disjoint_enclosures_is_a_defect() {
        let got = <Interval as Real>::meet_readings(Interval::from_bounds(1.0, 2.0), || {
            Interval::from_bounds(3.0, 4.0)
        });
        assert!(Real::is_poison(got), "a disjoint meet poisons: {got:?}");
    }

    /// Two overlapping readings meet at their intersection, the tighter
    /// enclosure of the real both enclose.
    #[test]
    fn meet_readings_of_two_overlapping_enclosures_is_their_intersection() {
        let got = <Interval as Real>::meet_readings(Interval::from_bounds(1.0, 3.0), || {
            Interval::from_bounds(2.0, 4.0)
        });
        assert_eq!((got.lo(), got.hi()), (2.0, 3.0));
        assert!(got.is_certified());
    }

    #[test]
    fn a_halving_is_exact_below_the_two_prod_floor() {
        let least = f64::MIN_POSITIVE;
        for (lo, hi) in [(4.0 * least, 8.0 * least), (-3.0e-300, 5.0e-295)] {
            let x = iv(lo, hi);
            let half = (lo * 0.5, hi * 0.5);
            let read = |v: Interval| (v.lo(), v.hi());
            assert_eq!(
                read(x * Interval::from_f64(0.5)),
                half,
                "[{lo:e}, {hi:e}] · ½"
            );
            assert_eq!(
                read(Interval::from_f64(0.5) * x),
                half,
                "½ · [{lo:e}, {hi:e}]"
            );
            assert_eq!(
                read(x.scale_pow2(0.5)),
                half,
                "[{lo:e}, {hi:e}] scaled by ½"
            );
            assert_eq!(
                read(x * Interval::from_f64(-0.5)),
                (-half.1, -half.0),
                "[{lo:e}, {hi:e}] · (−½)"
            );
        }
        let x = iv(-3.0, 0.375);
        assert_eq!(
            x.scale_pow2(0.25).repr_bits(),
            (x * Interval::from_f64(0.25)).repr_bits()
        );
        assert_eq!(Real::scale_pow2(0.375_f64, 0.25), 0.375 * 0.25);
    }

    /// A named unary trait operation (for the monotonicity tables).
    type UnaryOp = fn(Interval) -> Interval;

    /// A named binary trait operation (for the monotonicity tables).
    type BinaryOp = fn(Interval, Interval) -> Interval;

    /// The fixed pure band (zero = 1e-9, escalate = 1e-8) used by the
    /// decision tables — identical to `predicate.rs`'s `band_1e9`.
    fn band_1e9() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// Set inclusion on the underlying intervals (empty ⊆ anything;
    /// false if either side is NaI — the proptests never build NaI).
    /// Computed locally from the endpoints: set inclusion is a test-only
    /// question here, so it stays out of the backend's public surface.
    fn subset(a: Interval, b: Interval) -> bool {
        if a.0.is_nai() || b.0.is_nai() {
            return false;
        }
        if a.0.is_empty() {
            return true;
        }
        if b.0.is_empty() {
            return false;
        }
        b.0.lo() <= a.0.lo() && a.0.hi() <= b.0.hi()
    }

    /// Width of a nonempty enclosure (NaN for empty/NaI — every width
    /// assertion below then fails loudly, which is the intent).
    fn wid(a: Interval) -> f64 {
        a.0.hi() - a.0.lo()
    }

    /// The same generic consumer `real.rs`'s tests use — evaluation code
    /// written against `Real` alone, here instantiated at `Interval`.
    fn hypotenuse<T: Real>(a: T, b: T) -> T {
        (a * a + b * b).sqrt()
    }

    #[test]
    fn from_f64_embeds_finite_points_exactly() {
        // The backend stores a point's endpoints verbatim, so a zero keeps
        // its sign bit too.
        for x in [1.0, -2.5, 1e-308, -1e300, f64::MAX, 0.0, -0.0] {
            let p = Interval::from_f64(x);
            assert_eq!(p.lo().to_bits(), x.to_bits(), "lo of point {x:e}");
            assert_eq!(p.hi().to_bits(), x.to_bits(), "hi of point {x:e}");
            assert_eq!(p.0.decoration(), Decoration::Com);
        }
    }

    #[test]
    fn from_f64_poisons_non_reals() {
        // NaN and ±∞ are not real numbers: NaI explicitly, not a clamp.
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Interval::from_f64(x).0.is_nai(), "from_f64({x:e})");
        }
    }

    /// **`clip_to` intersects and keeps the decoration (C6 S5c).** A
    /// value narrowed to `[lo, hi]` is the intersection; an uncertified
    /// value stays uncertified; a value that misses `[lo, hi]`, and
    /// poison, come back as they were.
    #[test]
    fn clip_to_intersects_and_keeps_the_decoration() {
        use crate::spline::SpanLocate;
        let x = Interval::from_bounds(0.2, 0.8);
        let c = x.clip_to(0.5, 1.0);
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(c),
                crate::test_support::RawEnds::hi(c)
            ),
            (0.5, 0.8)
        );
        assert!(c.is_certified());
        let uncertified = Interval::from_bounds(-1.0, 4.0).sqrt();
        assert!(!uncertified.is_certified());
        assert!(!uncertified.clip_to(0.5, 1.0).is_certified());
        let missed = x.clip_to(0.9, 1.0);
        assert_eq!(
            (
                crate::test_support::RawEnds::lo(missed),
                crate::test_support::RawEnds::hi(missed)
            ),
            (0.2, 0.8)
        );
        assert!(Real::is_poison(
            Interval::from_f64(f64::NAN).clip_to(0.0, 1.0)
        ));
    }

    #[test]
    fn from_bounds_constructs_and_poisons() {
        let x = iv(-1.0, 2.0);
        assert_eq!(x.lo(), -1.0);
        assert_eq!(x.hi(), 2.0);
        assert_eq!(x.0.decoration(), Decoration::Com);

        // Half-unbounded is valid but only Dac (Com requires bounded).
        let half = iv(0.0, f64::INFINITY);
        assert_eq!(half.0.decoration(), Decoration::Dac);
        assert_eq!(half.lo(), 0.0);
        assert_eq!(half.hi(), f64::INFINITY);

        // Invalid pairs are NaI (total, poison — never a panic).
        assert!(iv(2.0, 1.0).0.is_nai(), "reversed bounds");
        assert!(iv(f64::NAN, 1.0).0.is_nai(), "NaN bound");
        assert!(iv(1.0, f64::NAN).0.is_nai(), "NaN bound");
        assert!(
            iv(f64::INFINITY, f64::INFINITY).0.is_nai(),
            "[+inf, +inf] encloses no real"
        );
    }

    /// The `Bounds` poison contract: empty and NaI both surface as NaN
    /// brackets — deliberately indistinguishable (doc on the impl) — and
    /// neither can ever pass a D4 ¶2 `residual.hi() ≤ ε` certification.
    #[test]
    fn bounds_poison_is_nan_and_never_certifies() {
        let empty = iv(-4.0, -1.0).sqrt();
        assert!(empty.0.is_empty());
        let nai = Interval::from_f64(f64::NAN);
        assert!(nai.0.is_nai());

        let eps = 1e-9;
        for (x, what) in [(empty, "empty"), (nai, "NaI")] {
            assert!(x.lo().is_nan(), "{what}: lo must be NaN");
            assert!(x.hi().is_nan(), "{what}: hi must be NaN");
            // The never-certifies pin: NOT the ordinary `hi > eps` check —
            // the point is that the certification comparison itself comes
            // back false, so `residual.hi() <= eps` can never pass.
            let certifies = x.hi() <= eps;
            assert!(!certifies, "{what}: a poisoned bracket must never certify");
            let certifies_lo = x.lo() <= eps;
            assert!(!certifies_lo, "{what}: nor through the lower bound");
        }
    }

    #[test]
    fn constants_are_exact_points_and_one_ulp_enclosures() {
        // Value equality for zero (the sign of a zero endpoint is a
        // representation artifact — see `from_f64_embeds_finite_points_
        // exactly`); bit equality for one.
        let zero = Interval::zero();
        assert_eq!(zero.lo(), 0.0);
        assert_eq!(zero.hi(), 0.0);
        assert_eq!(zero.0.decoration(), Decoration::Com);
        let one = Interval::one();
        assert_eq!(one.lo().to_bits(), 1.0f64.to_bits());
        assert_eq!(one.hi().to_bits(), 1.0f64.to_bits());
        assert_eq!(one.0.decoration(), Decoration::Com);

        // fl(π) rounds DOWN (π = 3.14159265358979323846… > fl(π) =
        // 3.141592653589793), so the unique 1-ulp enclosure of the true π
        // is exactly [fl(π), next_up(fl(π))] — same for τ, whose rounding
        // direction matches π's because fl(2x) = 2·fl(x) exactly.
        let pi = Interval::pi();
        assert_eq!(pi.lo(), core::f64::consts::PI);
        assert_eq!(pi.hi(), core::f64::consts::PI.next_up());
        let tau = Interval::tau();
        assert_eq!(tau.lo(), core::f64::consts::TAU);
        assert_eq!(tau.hi(), core::f64::consts::TAU.next_up());
    }

    #[test]
    fn exact_ops_have_exact_or_containing_enclosures() {
        // sqrt(4) = 2 exactly: the enclosure is the exact point.
        let two = Interval::from_f64(4.0).sqrt();
        assert_eq!(two.lo(), 2.0);
        assert_eq!(two.hi(), 2.0);

        // 0.1 + 0.2: a single correctly rounded op — the f64 result is
        // contained (allowed for exact ops, module docs) and the
        // enclosure is at most 2 ulps wide.
        //
        // Backend change (M5 PR 1, semantics-diffs D1): the width budget
        // was 1 ulp under inari, whose arithmetic is directed-rounded.
        // The present backend cannot set the rounding mode from portable
        // Rust, so it rounds to nearest and pads each inexact endpoint
        // one step outward — 2 ulps total for one inexact op. Strictly
        // wider, so containment (the actual contract) is unaffected;
        // this is a tightness pin, and it is pinned rather than deleted
        // so that any future *growth* of the pad is caught here.
        let s = Interval::from_f64(0.1) + Interval::from_f64(0.2);
        assert!(s.0.contains(0.1 + 0.2));
        assert!(s.hi() <= s.lo().next_up().next_up());
    }

    #[test]
    fn sqrt_domain_table() {
        // Fully in-domain (0 included): tight, decoration intact.
        let x = iv(0.0, 4.0).sqrt();
        assert_eq!((x.lo(), x.hi()), (0.0, 2.0));
        assert_eq!(x.0.decoration(), Decoration::Com);

        // Partially out of domain: CLAMPS to [0, 2] — a plausible
        // enclosure — and records the violation only in the decoration.
        let clamped = iv(-1.0, 4.0).sqrt();
        assert_eq!((clamped.lo(), clamped.hi()), (0.0, 2.0));
        assert_eq!(clamped.0.decoration(), Decoration::Trv);

        // Fully out of domain: empty.
        let empty = iv(-4.0, -1.0).sqrt();
        assert!(empty.0.is_empty());
        assert_eq!(empty.0.decoration(), Decoration::Trv);

        // NaI propagates.
        assert!(Interval::from_f64(f64::NAN).sqrt().0.is_nai());
    }

    #[test]
    fn powi_is_tight_across_zero() {
        // The headline case: [-1, 2]² must be [0, 4] (the true range),
        // not repeated multiplication's [-2, 4].
        let x = iv(-1.0, 2.0);
        let tight = x.powi(2);
        assert_eq!((tight.lo(), tight.hi()), (0.0, 4.0));

        // What the defaulted squaring algorithm would have produced —
        // still a *valid* enclosure (the override refines, never
        // contradicts), just not tight.
        let squared = powi_by_squaring(x, 2);
        assert_eq!((squared.lo(), squared.hi()), (-2.0, 4.0));
        assert!(subset(tight, squared));

        // Odd powers keep sign structure: [-1, 2]³ = [-1, 8].
        let cubed = x.powi(3);
        assert_eq!((cubed.lo(), cubed.hi()), (-1.0, 8.0));

        // Negative exponents: 2⁻² = 1/4 exactly. (The backend implements
        // these as `[1,1] / x^|n|`, and its division takes no pad when
        // the quotient is provably exact — semantics-diffs D1.)
        let quarter = Interval::from_f64(2.0).powi(-2);
        assert_eq!((quarter.lo(), quarter.hi()), (0.25, 0.25));
    }

    #[test]
    fn powi_zero_exponent_does_not_launder_poison() {
        // Healthy input: x⁰ = [1, 1].
        let one = iv(-1.0, 2.0).powi(0);
        assert_eq!((one.lo(), one.hi()), (1.0, 1.0));

        // Poison propagates through n = 0 — in agreement with f64, whose
        // powi guards n = 0 to propagate NaN (both scalars refuse to
        // launder poison into an exact 1).
        let empty = iv(-4.0, -1.0).sqrt();
        assert!(empty.powi(0).0.is_empty());
        assert!(Interval::from_f64(f64::NAN).powi(0).0.is_nai());
    }

    /// The subtler n = 0 laundering channel: a *clamped* (Trv) value has a
    /// plausible enclosure, and x⁰ collapses it to the exact point [1, 1] —
    /// if pown reset the decoration, the upstream domain violation would
    /// vanish into the most innocent-looking value there is. inari
    /// preserves Trv through pown; pin it, decision refusal included.
    #[test]
    fn trv_clamp_survives_zero_exponent_and_still_refuses() {
        let x = iv(-1.0, 4.0).sqrt().powi(0);
        assert_eq!((x.lo(), x.hi()), (1.0, 1.0));
        assert_eq!(x.0.decoration(), Decoration::Trv);

        let band = band_1e9();
        assert_eq!(
            x.sign_within(band).map(|d| d.sign),
            Err(OpenSign {
                margin: MarginDiag::INVALID,
                band,
                terminal_sliver: false,
            })
        );
    }

    #[test]
    fn min_max_are_interval_envelopes_and_propagate_poison() {
        // Disjoint: min/max select whole intervals.
        let a = iv(1.0, 3.0);
        let b = iv(4.0, 6.0);
        assert_eq!((Real::min(a, b).lo(), Real::min(a, b).hi()), (1.0, 3.0));
        assert_eq!((Real::max(a, b).lo(), Real::max(a, b).hi()), (4.0, 6.0));

        // Overlapping: the pointwise envelope, not either operand.
        let c = iv(0.0, 5.0);
        assert_eq!((Real::min(a, c).lo(), Real::min(a, c).hi()), (0.0, 3.0));
        assert_eq!((Real::max(a, c).lo(), Real::max(a, c).hi()), (1.0, 5.0));

        // Empty propagates (the interval reading of NaN propagation).
        let empty = iv(-4.0, -1.0).sqrt();
        assert!(Real::min(empty, a).0.is_empty());
        assert!(Real::max(a, empty).0.is_empty());

        // NaI propagates.
        let nai = Interval::from_f64(f64::NAN);
        assert!(Real::min(nai, a).0.is_nai());
        assert!(Real::max(a, nai).0.is_nai());
    }

    #[test]
    fn sin_of_pi_sixth_contains_the_true_half() {
        // sin(π/6) = 1/2 EXACTLY, and 1/2 is representable: a rare case
        // where truth containment for a transcendental is checkable
        // exactly. (Note what is NOT asserted: containment of
        // libm::sin(fl(π)/6.0) — an f64 evaluation may fall outside a
        // tight enclosure of the truth; module docs.)
        let sixth = Interval::pi() / Interval::from_f64(6.0);
        let s = sixth.sin();
        assert!(s.0.contains(0.5), "sin(π/6) enclosure must contain 1/2");
        // And the enclosure is tight: a few ulps around 0.5.
        assert!(s.hi() - s.lo() <= 1e-15);
    }

    #[test]
    fn generic_hypotenuse_at_interval_is_exact_on_3_4_5() {
        // 3² + 4² = 25 and sqrt(25) = 5, all exact: the generic consumer
        // instantiated at Interval produces the exact point [5, 5].
        let h = hypotenuse(Interval::from_f64(3.0), Interval::from_f64(4.0));
        assert_eq!((h.lo(), h.hi()), (5.0, 5.0));
    }

    #[test]
    fn sin_cos_projections_are_bit_identical_to_the_pair() {
        // Interval keeps the defaulted sin/cos projections, so this is
        // trivially true; it pins the trait contract all the same.
        for x in [-2.5, 0.0, 0.7, 3.9] {
            let v = Interval::from_f64(x);
            let (s, c) = v.sin_cos();
            assert_eq!(v.sin().lo().to_bits(), s.lo().to_bits());
            assert_eq!(v.sin().hi().to_bits(), s.hi().to_bits());
            assert_eq!(v.cos().lo().to_bits(), c.lo().to_bits());
            assert_eq!(v.cos().hi().to_bits(), c.hi().to_bits());
        }
    }

    /// THE decoration-channel test: a domain violation that leaves a
    /// perfectly plausible — even decisively positive — enclosure must
    /// still refuse to branch, because the violation lives only in the
    /// decoration.
    #[test]
    fn domain_clamp_poisons_the_decision_despite_a_plausible_enclosure() {
        let band = band_1e9();

        // sqrt([-1, 4]) clamps to [0, 2] with decoration Trv.
        let clamped = iv(-1.0, 4.0).sqrt();
        assert_eq!((clamped.lo(), clamped.hi()), (0.0, 2.0));

        // Push it decisively positive: [1, 3] — by value alone this
        // would classify Positive (lo = 1 ≫ escalate = 1e-8)...
        let shifted = clamped + Interval::one();
        assert_eq!((shifted.lo(), shifted.hi()), (1.0, 3.0));
        assert_eq!(shifted.0.decoration(), Decoration::Trv);

        // ...but the decoration says the domain was violated upstream,
        // and a poisoned computation never takes a branch.
        for poisoned in [clamped, shifted] {
            assert_eq!(
                poisoned.sign_within(band).map(|d| d.sign),
                Err(OpenSign {
                    margin: MarginDiag::INVALID,
                    band,
                    terminal_sliver: false,
                })
            );
        }
    }

    #[test]
    fn full_domain_miss_stays_empty_downstream_and_never_branches() {
        let band = band_1e9();
        let empty = Interval::from_f64(-1.0).sqrt();
        assert!(empty.0.is_empty());

        // Every downstream operation preserves emptiness...
        let downstream = (empty * Interval::from_f64(2.0) + Interval::one()).abs();
        assert!(downstream.0.is_empty());

        // ...and the decision refuses, with the poison diagnostic.
        assert_eq!(
            downstream.sign_within(band).map(|d| d.sign),
            Err(OpenSign {
                margin: MarginDiag::INVALID,
                band,
                terminal_sliver: false,
            })
        );
    }

    /// The interval boundary table, mirroring `predicate.rs`'s f64 table:
    /// every region-inclusion choice against the fixed band
    /// (zero = 1e-9, escalate = 1e-8), including enclosures straddling
    /// each boundary.
    #[test]
    fn interval_boundary_table() {
        let band = band_1e9();
        let indeterminate = |lo: f64, hi: f64| {
            Err(OpenSign {
                margin: MarginDiag::enclosure(lo, hi),
                band,
                terminal_sliver: false,
            })
        };
        // Wholly inside one open sliver band: the classifier records it
        // terminal.
        let sliver = |lo: f64, hi: f64| {
            Err(OpenSign {
                margin: MarginDiag::enclosure(lo, hi),
                band,
                terminal_sliver: true,
            })
        };
        let invalid = Err(OpenSign {
            margin: MarginDiag::INVALID,
            band,
            terminal_sliver: false,
        });

        // First representable values beyond the thresholds.
        let above_zero = 1e-9f64.next_up();
        let below_escalate = 1e-8f64.next_down();

        #[rustfmt::skip]
        let table: &[(Interval, Result<Sign, OpenSign>, &str)] = &[
            // -- Zero: the enclosure must be a SUBSET of [-zero, zero].
            (Interval::zero(),      Ok(Sign::Zero), "the exact point 0"),
            (iv(-1e-9, 1e-9),       Ok(Sign::Zero), "the entire coincidence region: closed inclusion"),
            (iv(0.0, 1e-9),         Ok(Sign::Zero), "up to and including +zero"),
            (Interval::from_f64(-1e-9), Ok(Sign::Zero), "the point at -zero exactly"),
            // -- Straddling the zero threshold: indeterminate.
            (iv(-above_zero, 0.0),  indeterminate(-above_zero, 0.0), "pokes just past -zero"),
            (iv(0.0, above_zero),   indeterminate(0.0, above_zero), "pokes just past +zero"),
            (iv(-2e-9, 2e-9),       indeterminate(-2e-9, 2e-9), "symmetric straddle of the coincidence region"),
            // -- Inside the ambiguity band: indeterminate EVEN FOR POINTS
            //    (the sliver band is semantic — ratified reading (b)).
            (Interval::from_f64(5e-9), sliver(5e-9, 5e-9), "a point in the sliver band stays indeterminate"),
            (iv(2e-9, 3e-9),        sliver(2e-9, 3e-9), "an enclosure wholly inside the band"),
            (Interval::from_f64(-5e-9), sliver(-5e-9, -5e-9), "sliver point, negative side"),
            // -- Straddling the escalate threshold: indeterminate.
            (iv(below_escalate, 1.0), indeterminate(below_escalate, 1.0), "lo one ulp short of escalate"),
            (iv(-1.0, -below_escalate), indeterminate(-1.0, -below_escalate), "hi one ulp short of -escalate"),
            (iv(5e-9, 1.0),         indeterminate(5e-9, 1.0), "from mid-band into definite territory"),
            // -- Wide enclosures spanning everything: indeterminate.
            (iv(-1.0, 1.0),         indeterminate(-1.0, 1.0), "spans all three regions"),
            (iv(0.0, f64::INFINITY), indeterminate(0.0, f64::INFINITY), "half-unbounded (Dac) still classifies by inclusion"),
            // -- Definite: lo ≥ escalate (closed), mirrored for negative.
            (Interval::from_f64(1e-8), Ok(Sign::Positive), "the point at +escalate: closed toward definite"),
            (iv(1e-8, 2e-8),        Ok(Sign::Positive), "lo exactly at escalate"),
            (iv(1.0, 2.0),          Ok(Sign::Positive), "far outside the band"),
            (iv(2.0, f64::INFINITY), Ok(Sign::Positive), "unbounded above but certifiably clear (Dac decides)"),
            (Interval::from_f64(-1e-8), Ok(Sign::Negative), "the point at -escalate"),
            (iv(-2e-8, -1e-8),      Ok(Sign::Negative), "hi exactly at -escalate"),
            (iv(f64::NEG_INFINITY, -2.0), Ok(Sign::Negative), "unbounded below but certifiably clear"),
            // -- Poison: never a branch.
            (Interval::from_f64(f64::NAN), invalid, "NaI"),
            (Interval::from_f64(-1.0).sqrt(), invalid, "empty enclosure"),
            (iv(-1.0, 4.0).sqrt(),  invalid, "clamped (Trv) enclosure — the decoration channel"),
        ];

        for (x, expected, why) in table {
            assert_eq!(
                x.sign_within(band).map(|d| d.sign),
                *expected,
                "enclosure [{:e}, {:e}]: {why}",
                x.lo(),
                x.hi()
            );
        }
    }

    #[test]
    fn evaluation_is_bit_identical_across_repetitions() {
        // D9 at interval type: the same pipeline, re-run, yields
        // bit-identical enclosure bounds every time (the probe verified
        // this across CPUs; this pins it within one process).
        fn pipeline(seed: f64) -> Interval {
            let x = Interval::from_f64(seed);
            let (s, c) = (x * Interval::pi() + Interval::one()).sin_cos();
            let h = hypotenuse(s, c);
            Real::atan2(h, x.abs() + Interval::from_f64(0.5)).powi(3) / Interval::from_f64(7.0)
        }

        for seed in [0.0, 1.5e-9, -3.25, 1234.5] {
            let first = pipeline(seed);
            let key = (first.lo().to_bits(), first.hi().to_bits());
            for _ in 0..16 {
                let again = pipeline(seed);
                assert_eq!(
                    (again.lo().to_bits(), again.hi().to_bits()),
                    key,
                    "pipeline({seed}) must be bit-identical on re-evaluation"
                );
            }
        }
    }

    /// The kink selectors' decoration convention (see the
    /// [`KinkJacobian`] impl above): outputs are capped by the deciding
    /// values' decorations, poison propagates shape-correctly. These pins
    /// live here (not in `crate::dual`'s tests) because they read the
    /// wrapped `DecInterval` directly.
    #[test]
    fn kink_selector_decorations() {
        let trv_value = iv(-1.0, 4.0).sqrt(); // [0, 2], Trv (clamped)
        let clean = iv(1.0, 2.0);
        let tangent = iv(3.0, 3.0);

        // abs factor: the value's own decoration rides on the factor.
        let factor = trv_value.abs_sign_factor();
        assert_eq!((factor.lo(), factor.hi()), (1.0, 1.0));
        assert_eq!(factor.0.decoration(), Decoration::Trv);
        let factor = clean.abs_sign_factor();
        assert_eq!(factor.0.decoration(), Decoration::Com);
        // Straddle keeps a clean input's decoration too (the hull is a
        // convention, not a domain violation).
        let factor = iv(-1.0, 2.0).abs_sign_factor();
        assert_eq!((factor.lo(), factor.hi()), (-1.0, 1.0));
        assert_eq!(factor.0.decoration(), Decoration::Com);
        // Poison shapes: NaI in, NaI out; empty in, empty out.
        assert!(Interval::from_f64(f64::NAN).abs_sign_factor().0.is_nai());
        let empty = iv(-4.0, -1.0).sqrt();
        assert!(empty.abs_sign_factor().0.is_empty());
        assert!(!empty.abs_sign_factor().0.is_nai());

        // min_kink: a Trv value on either side caps the selected tangent.
        let selected = trv_value
            .min_kink(iv(10.0, 11.0))
            .apply(tangent, iv(9.0, 9.0));
        assert_eq!((selected.lo(), selected.hi()), (3.0, 3.0));
        assert_eq!(selected.0.decoration(), Decoration::Trv);
        // Clean separation keeps the chosen tangent's decoration.
        let selected = clean.min_kink(iv(10.0, 11.0)).apply(tangent, iv(9.0, 9.0));
        assert_eq!(selected.0.decoration(), Decoration::Com);
        // The hull's decoration is the min of the tangents' (deliberately
        // NOT 1788's unconditional Trv for set ops — doc on enclosure_hull_of):
        // a Trv tangent hulled with a Com one yields Trv.
        let trv_tangent = iv(-1.0, 4.0).sqrt();
        let hulled = clean.min_kink(iv(1.0, 3.0)).apply(trv_tangent, tangent);
        assert_eq!((hulled.lo(), hulled.hi()), (0.0, 3.0));
        assert_eq!(hulled.0.decoration(), Decoration::Trv);
        let hulled = clean.min_kink(iv(1.0, 3.0)).apply(tangent, tangent);
        assert_eq!(hulled.0.decoration(), Decoration::Com);
        // Poisoned VALUES poison the tangent outright (both-channel
        // poison, mirroring f64's NaN guard in the value channel's min).
        assert!(
            Interval::from_f64(f64::NAN)
                .min_kink(clean)
                .apply(tangent, tangent)
                .0
                .is_nai()
        );
        assert!(empty.min_kink(clean).apply(tangent, tangent).0.is_empty());
        // A poisoned TANGENT inside the hull region propagates poison.
        assert!(
            clean
                .min_kink(iv(1.0, 3.0))
                .apply(empty, tangent)
                .0
                .is_empty()
        );
        assert!(
            clean
                .min_kink(iv(1.0, 3.0))
                .apply(Interval::from_f64(f64::NAN), tangent)
                .0
                .is_nai()
        );

        // max_kink mirrors: certainly-greater selects.
        let selected = iv(5.0, 6.0).max_kink(clean).apply(tangent, iv(9.0, 9.0));
        assert_eq!((selected.lo(), selected.hi()), (3.0, 3.0));
        let other_selected = clean.max_kink(iv(5.0, 6.0)).apply(tangent, iv(9.0, 9.0));
        assert_eq!((other_selected.lo(), other_selected.hi()), (9.0, 9.0));
        // Overlap hulls.
        let hulled = iv(1.0, 3.0)
            .max_kink(iv(2.0, 4.0))
            .apply(tangent, iv(9.0, 9.0));
        assert_eq!((hulled.lo(), hulled.hi()), (3.0, 9.0));
    }

    /// floor over enclosures: the hull of the endpoint floors, with the
    /// IEEE 1788 decoration story — `Com` on any plateau (including one
    /// whose infimum sits on an integer), `Def` across a step (defined
    /// everywhere, discontinuous on the box — still classifies through
    /// `Decide`, whose poison threshold is `< Def`).
    #[test]
    fn floor_hull_and_decorations() {
        // Strictly inside one plateau: a point integer result, Com.
        let plateau = iv(2.2, 2.8).floor();
        assert_eq!((plateau.lo(), plateau.hi()), (2.0, 2.0));
        assert_eq!(plateau.0.decoration(), Decoration::Com);
        // Infimum exactly on an integer: still a point, and still Com.
        //
        // Backend change (M5 PR 1, semantics-diffs D8): inari returned
        // `Dac` here, charging the AMBIENT discontinuity of floor at the
        // integer even though floor restricted to [3, 3.5] is constant
        // (hence continuous and bounded on the box, which is what 1788's
        // "restriction of f to x" wording asks about). The present
        // backend returns the tighter-but-still-correct `Com`. Both are
        // compliant — 1788 decorations are lower bounds on the true
        // property level — and the direction is LESS poison, so nothing
        // that classified before stops classifying.
        let at_edge = iv(3.0, 3.5).floor();
        assert_eq!((at_edge.lo(), at_edge.hi()), (3.0, 3.0));
        assert_eq!(at_edge.0.decoration(), Decoration::Com);
        // Across a step: the two-plateau hull, Def.
        let stepped = iv(2.5, 3.5).floor();
        assert_eq!((stepped.lo(), stepped.hi()), (2.0, 3.0));
        assert_eq!(stepped.0.decoration(), Decoration::Def);
        // Def still classifies: a stepped floor is honest discreteness,
        // not a domain violation.
        assert_eq!(
            stepped.sign_within(band_1e9()).map(|d| d.sign),
            Ok(Sign::Positive)
        );
        // Negative side.
        let negative = iv(-2.3, -2.1).floor();
        assert_eq!((negative.lo(), negative.hi()), (-3.0, -3.0));
        // Poison propagates.
        assert!(Interval::from_f64(f64::NAN).floor().0.is_nai());
        assert!(iv(-4.0, -1.0).sqrt().floor().0.is_empty());
    }

    /// copysign over enclosures: strict sign-definiteness selects
    /// `±|self|`; a zero-containing sign yields the two-sided hull with
    /// decoration capped at `Def` (the jump), covering both f64
    /// signed-zero behaviors.
    #[test]
    fn copysign_selects_or_hulls() {
        // Certainly positive / certainly negative sign.
        let pos = iv(-3.0, -2.0).copysign(iv(0.5, 1.0));
        assert_eq!((pos.lo(), pos.hi()), (2.0, 3.0));
        assert_eq!(pos.0.decoration(), Decoration::Com);
        let neg = iv(2.0, 3.0).copysign(iv(-1.0, -0.5));
        assert_eq!((neg.lo(), neg.hi()), (-3.0, -2.0));
        // Zero-containing sign (strictness: [0, 1] contains zero): the
        // two-sided hull, Def-capped — covers copysign(x, -0.0) = -|x|.
        for s in [iv(-1.0, 1.0), iv(0.0, 1.0), iv(-1.0, 0.0), Interval::zero()] {
            let hulled = iv(2.0, 3.0).copysign(s);
            assert_eq!((hulled.lo(), hulled.hi()), (-3.0, 3.0));
            assert_eq!(hulled.0.decoration(), Decoration::Def);
        }
        // Magnitude straddling zero: |[-1, 2]| = [0, 2], transferred.
        let mag_straddle = iv(-1.0, 2.0).copysign(iv(-2.0, -1.0));
        assert_eq!((mag_straddle.lo(), mag_straddle.hi()), (-2.0, 0.0));
        // Poison propagates through both operands.
        assert!(
            Interval::from_f64(f64::NAN)
                .copysign(iv(1.0, 2.0))
                .0
                .is_nai()
        );
        assert!(
            iv(1.0, 2.0)
                .copysign(Interval::from_f64(f64::NAN))
                .0
                .is_nai()
        );
        assert!(iv(1.0, 2.0).copysign(iv(-4.0, -1.0).sqrt()).0.is_empty());
    }

    /// The door at `Interval`: decided on both sides INCLUDING the
    /// point tie, hulled with `Def` when undecided, and the enclosure
    /// property that buys.
    #[test]
    fn select_le_zero_decides_or_hulls() {
        let (a, b) = (iv(2.0, 3.0), iv(-9.0, -8.0));
        // Certainly ≤ 0 and certainly > 0: the arm, verbatim, with the
        // decoration capped by the DECISION's.
        let le = iv(-2.0, -1.0).select_le_zero(a, b);
        assert_eq!((le.lo(), le.hi()), (2.0, 3.0));
        assert_eq!(le.0.decoration(), Decoration::Com);
        let gt = iv(1.0, 2.0).select_le_zero(a, b);
        assert_eq!((gt.lo(), gt.hi()), (-9.0, -8.0));
        // The POINT TIE decides — the case `copysign` cannot take,
        // because its answer would depend on a zero's sign bit and this
        // one does not. Both spellings of the zero are one enclosure
        // and one arm.
        for tie in [Interval::zero(), Interval::from_f64(-0.0), iv(-0.0, 0.0)] {
            let t = tie.select_le_zero(a, b);
            assert_eq!((t.lo(), t.hi()), (2.0, 3.0));
            assert_eq!(t.0.decoration(), Decoration::Com);
        }
        // A one-sided enclosure with zero at its TOP is still decided…
        let top = iv(-1.0, 0.0).select_le_zero(a, b);
        assert_eq!((top.lo(), top.hi()), (2.0, 3.0));
        // …and one with zero at its BOTTOM is not: positive width
        // across the tie is undecided, and the answer is the hull of
        // both arms, capped at Def. Never Trv, never empty (DL6).
        for d in [iv(0.0, 1.0), iv(-1.0, 1.0), iv(-1.0, 5.0)] {
            let h = d.select_le_zero(a, b);
            assert_eq!((h.lo(), h.hi()), (-9.0, 3.0));
            assert_eq!(h.0.decoration(), Decoration::Def);
            assert!(h.is_certified());
        }
        // The enclosure property: an `f64` decision inside the box
        // lands on an arm, and both arms are inside the answer.
        let d = iv(-1.0, 1.0);
        let h = d.select_le_zero(a, b);
        for x in [-1.0f64, -0.5, -0.0, 0.0, 0.25, 1.0] {
            let f = <f64 as Real>::select_le_zero(x, 2.5, -8.5);
            assert!(
                h.lo() <= f && f <= h.hi(),
                "f64 at {x} gives {f}, outside the hull"
            );
        }
        // Poison in the DECISION propagates; in an unread candidate it
        // does not; in a read one — the hull reads both — it does.
        assert!(Interval::from_f64(f64::NAN).select_le_zero(a, b).0.is_nai());
        assert!(iv(-4.0, -1.0).sqrt().select_le_zero(a, b).0.is_empty());
        let poison = Interval::from_f64(f64::NAN);
        let unread = iv(-1.0, -0.5).select_le_zero(a, poison);
        assert_eq!((unread.lo(), unread.hi()), (2.0, 3.0));
        assert!(iv(-1.0, -0.5).select_le_zero(poison, a).0.is_nai());
        assert!(iv(-1.0, 1.0).select_le_zero(a, poison).0.is_nai());
    }

    /// reduce_periodic at interval type: containment of the true reduced
    /// value by composition (the compositional body is the definition),
    /// and honest widening across a seam-straddling box.
    #[test]
    fn reduce_periodic_containment() {
        // A point well inside one period of an exact period: exact.
        let r = Interval::from_f64(5.0).reduce_periodic(Interval::from_f64(2.0));
        assert_eq!((r.lo(), r.hi()), (1.0, 1.0));
        // θ + τ (computed at interval type with the τ enclosure) reduces
        // to an enclosure containing θ = 1.5 — the containment form of
        // periodicity.
        let theta = Interval::from_f64(1.5);
        let shifted = (theta + Interval::tau()).reduce_periodic(Interval::tau());
        assert!(shifted.0.contains(1.5));
        assert!(wid(shifted) < 1e-14);
        // A box straddling a period boundary: floor spans an integer, so
        // the reduction honestly widens toward the full period.
        let straddle = iv(6.2, 6.4).reduce_periodic(Interval::tau());
        assert!(straddle.0.contains(6.2) && straddle.0.contains(0.2 /* ≈ 6.4 − τ */));
        // Decoration records the floor step (Def), not a domain violation.
        assert_eq!(straddle.0.decoration(), Decoration::Def);
        // Zero or poisoned period poisons.
        assert!(
            Interval::from_f64(1.0)
                .reduce_periodic(Interval::zero())
                .0
                .is_empty()
        );
    }

    /// The floor/copysign kink factors' decoration and poison behavior
    /// (companion to `kink_selector_decorations` for the M2 additions).
    #[test]
    fn floor_and_copysign_kink_factors() {
        // Plateau: exact zero factor, value's decoration (Com).
        let f = iv(2.2, 2.8).floor_jacobian_factor();
        assert_eq!((f.lo(), f.hi()), (0.0, 0.0));
        assert_eq!(f.0.decoration(), Decoration::Com);
        // Point at an integer: plateau (matches f64's 0-at-k pick).
        let f = Interval::from_f64(3.0).floor_jacobian_factor();
        assert_eq!((f.lo(), f.hi()), (0.0, 0.0));
        // Step-spanning: the jump enclosure [0, +∞], Def-capped.
        let f = iv(2.5, 3.5).floor_jacobian_factor();
        assert_eq!((f.lo(), f.hi()), (0.0, f64::INFINITY));
        assert_eq!(f.0.decoration(), Decoration::Def);
        // Poison propagates.
        assert!(
            Interval::from_f64(f64::NAN)
                .floor_jacobian_factor()
                .0
                .is_nai()
        );
        assert!(iv(-4.0, -1.0).sqrt().floor_jacobian_factor().0.is_empty());

        // copysign_kink: definite sign selects ±abs′·tangent…
        let t = iv(2.0, 3.0).copysign_kink(iv(1.0, 2.0)).apply(iv(7.0, 7.0));
        assert_eq!((t.lo(), t.hi()), (7.0, 7.0));
        let t = iv(2.0, 3.0)
            .copysign_kink(iv(-2.0, -1.0))
            .apply(iv(7.0, 7.0));
        assert_eq!((t.lo(), t.hi()), (-7.0, -7.0));
        // …a straddling magnitude hulls through abs′…
        let t = iv(-1.0, 2.0)
            .copysign_kink(iv(1.0, 2.0))
            .apply(iv(7.0, 7.0));
        assert_eq!((t.lo(), t.hi()), (-7.0, 7.0));
        // …and a zero-containing sign is the entire line, Def-capped.
        let t = iv(2.0, 3.0)
            .copysign_kink(iv(-1.0, 1.0))
            .apply(iv(7.0, 7.0));
        assert_eq!((t.lo(), t.hi()), (f64::NEG_INFINITY, f64::INFINITY));
        assert_eq!(t.0.decoration(), Decoration::Def);
        // Poison in either deciding value poisons the tangent.
        assert!(
            iv(2.0, 3.0)
                .copysign_kink(Interval::from_f64(f64::NAN))
                .apply(iv(7.0, 7.0))
                .0
                .is_nai()
        );
    }

    /// A refused side answers NaN, not a root of its endpoints.
    #[test]
    fn norm_sup_of_a_refused_enclosure_is_nan() {
        let refused = Interval::from_f64(f64::NAN);
        assert!(norm_sup(&[iv(1.0, 2.0), refused, iv(0.0, 0.0)]).is_nan());
    }

    proptest! {
        /// Inclusion monotonicity, unary: x ⊆ y ⇒ f(x) ⊆ f(y) — the
        /// defining property of interval extensions, over every unary
        /// trait operation (including ones with partial domains, where
        /// clamping preserves inclusion).
        #[test]
        fn unary_ops_are_inclusion_monotone(
            raw in proptest::array::uniform4(-50.0..50.0f64),
        ) {
            let mut s = raw;
            s.sort_by(f64::total_cmp);
            let outer = iv(s[0], s[3]);
            let inner = iv(s[1], s[2]);

            let ops: &[(&str, UnaryOp)] = &[
                ("sqrt", Real::sqrt),
                ("abs", Real::abs),
                ("sin", Real::sin),
                ("cos", Real::cos),
                ("tan", Real::tan),
                ("asin", Real::asin),
                ("acos", Real::acos),
                ("atan", Real::atan),
                ("sq", |x| x.powi(2)),
                ("cube", |x| x.powi(3)),
                ("recip", |x| x.powi(-1)),
                ("floor", Real::floor),
            ];
            for (name, f) in ops {
                prop_assert!(
                    subset(f(inner), f(outer)),
                    "{name}: f([{:e}, {:e}]) ⊄ f([{:e}, {:e}])",
                    inner.lo(), inner.hi(), outer.lo(), outer.hi()
                );
            }
        }

        /// Inclusion monotonicity, binary: x₁ ⊆ y₁ and x₂ ⊆ y₂ ⇒
        /// x₁ ∘ x₂ ⊆ y₁ ∘ y₂ for every binary trait operation.
        #[test]
        fn binary_ops_are_inclusion_monotone(
            raw_a in proptest::array::uniform4(-50.0..50.0f64),
            raw_b in proptest::array::uniform4(-50.0..50.0f64),
        ) {
            let (mut a, mut b) = (raw_a, raw_b);
            a.sort_by(f64::total_cmp);
            b.sort_by(f64::total_cmp);
            let (outer_a, inner_a) = (iv(a[0], a[3]), iv(a[1], a[2]));
            let (outer_b, inner_b) = (iv(b[0], b[3]), iv(b[1], b[2]));

            let ops: &[(&str, BinaryOp)] = &[
                ("add", |x, y| x + y),
                ("sub", |x, y| x - y),
                ("mul", |x, y| x * y),
                ("div", |x, y| x / y),
                ("min", Real::min),
                ("max", Real::max),
                ("atan2", Real::atan2),
                ("copysign", Real::copysign),
                ("reduce_periodic", Real::reduce_periodic),
            ];
            for (name, f) in ops {
                prop_assert!(
                    subset(f(inner_a, inner_b), f(outer_a, outer_b)),
                    "{name} not inclusion-monotone"
                );
            }
        }

        /// Exact single operations at points contain the f64 result:
        /// +, −, ·, /, sqrt are correctly rounded in IEEE 754, so the
        /// f64 value is one of the enclosure's endpoints' neighbors —
        /// containment is guaranteed. (Transcendentals are deliberately
        /// NOT tested this way; module docs.)
        #[test]
        fn exact_point_ops_contain_the_f64_result(
            a in -1.0e6..1.0e6f64,
            b in -1.0e6..1.0e6f64,
        ) {
            let (pa, pb) = (Interval::from_f64(a), Interval::from_f64(b));
            prop_assert!((pa + pb).0.contains(a + b));
            prop_assert!((pa - pb).0.contains(a - b));
            prop_assert!((pa * pb).0.contains(a * b));
            // floor and copysign are exact operations too.
            prop_assert!(pa.floor().0.contains(<f64 as Real>::floor(a)));
            prop_assert!(pa.copysign(pb).0.contains(<f64 as Real>::copysign(a, b)));
            prop_assume!(b.abs() > 1e-3); // keep a/b finite
            prop_assert!((pa / pb).0.contains(a / b));
            // reduce_periodic composes exact ops only (÷, floor, ·, −),
            // and containment composes through exact ops — so the f64
            // reduction is contained in the interval reduction.
            let (pos_b, abs_b) = (Interval::from_f64(b.abs()), b.abs());
            prop_assert!(
                pa.reduce_periodic(pos_b)
                    .0
                    .contains(<f64 as Real>::reduce_periodic(a, abs_b))
            );
        }

        /// sqrt at nonnegative points contains the (exactly rounded)
        /// f64 sqrt, and the enclosure is at most 2 ulps wide.
        ///
        /// Backend change (M5 PR 1, semantics-diffs D1): the width budget
        /// was 1 ulp under inari's directed rounding. The present backend
        /// rounds to nearest and pads one step per inexact endpoint, so an
        /// inexact sqrt is 2 ulps wide; an endpoint whose square root is
        /// provably exact (FMA witness) still takes no pad at all, which
        /// is why `sqrt(4) = [2, 2]` above still holds.
        #[test]
        fn sqrt_point_containment(x in 0.0..1.0e12f64) {
            let r = Interval::from_f64(x).sqrt();
            prop_assert!(r.0.contains(x.sqrt()));
            prop_assert!(r.hi() <= r.lo().next_up().next_up());
        }

        /// The Pythagorean identity as a truth-containment statement:
        /// sin²x + cos²x − 1 encloses 0 with tiny width, for every x —
        /// the interval way of testing transcendentals (no f64 value
        /// containment involved).
        #[test]
        fn pythagorean_identity_encloses_zero(x in -1.0e3..1.0e3f64) {
            let (s, c) = Interval::from_f64(x).sin_cos();
            let residual = s * s + c * c - Interval::one();
            prop_assert!(residual.0.contains(0.0));
            prop_assert!(wid(residual) < 1e-13);
        }

        /// Classification at interval type agrees with f64 classification
        /// on healthy POINT enclosures — the two instantiations of
        /// `Decide` implement the same decision table.
        #[test]
        fn point_classification_agrees_with_f64(
            zero in 1.0e-12..1.0e-3f64,
            ratio in 1.5..100.0f64,
            t in -3.0..3.0f64,
        ) {
            let band = Band::new(zero, zero * ratio).unwrap();
            let m = t * band.escalate();
            let at_f64 = m.sign_within(band).map(|d| d.sign);
            let at_interval = Interval::from_f64(m).sign_within(band).map(|d| d.sign);
            match (at_f64, at_interval) {
                (Ok(a), Ok(b)) => prop_assert_eq!(a, b),
                (Err(e_f), Err(e_i)) => {
                    prop_assert_eq!(e_f.margin, MarginDiag::value(m));
                    prop_assert_eq!(e_i.margin, MarginDiag::enclosure(m, m));
                    prop_assert_eq!(e_i.band, band);
                }
                (a, b) => prop_assert!(
                    false,
                    "instantiations disagree at m = {}: f64 → {:?}, interval → {:?}",
                    m, a, b
                ),
            }
        }
    }
}
