//! # interval-transcendentals
//!
//! Rigorous interval transcendentals over [`libm`], C-free and
//! MIT OR Apache-2.0, with PROVEN outward error pads — the in-house
//! candidate replacement for `inari`'s gmp/MPFR-backed transcendentals
//! (DESIGN.md "Tabled (far future)"; motivation: inari's `gmp` feature
//! drags LGPL-3.0+ transitive deps, needs an AVX+FMA floor for its
//! directed-rounding asm, and upstream is dormant).
//!
//! **Scope: the public surface is exactly these thirty-one items, and
//! nothing else.**
//! - *transcendental and algebraic:* `sin`, `cos`, `sin_cos`, `tan`,
//!   `asin`, `acos`, `atan`, `atan2`, `sqrt`, `powi`;
//! - *constants:* `pi`, `tau`, `frac_pi_2`;
//! - *endpoint-exact:* `abs`, `min_i`, `max_i`, `floor`, and the
//!   1-ulp-padded operator impls `+ − × ÷ neg`;
//! - *set operations:* `hull`, `intersection`;
//! - *the type itself:* `point`, `from_bounds`, `empty`, `entire`,
//!   `nai`, `lo`, `hi`, `decoration`, `is_empty`, `is_nai`, `contains`,
//!   `with_dec_capped`.
//!
//! That list is checkable — `git grep 'pub fn' src/` returns exactly the
//! non-operator entries above — and it is meant to be: a `pub fn` that
//! is not on it means either the list is wrong or the function should
//! not exist.
//!
//! The list is not the same claim as *"everything here has a caller"*.
//! Which functions the kernel actually consumes, and which are
//! deliberately not built at all, is the census in `docs/inventory.md`.
//!
//! ## Signed zeros
//!
//! `-0` and `+0` are one real number, so an endpoint's zero sign is
//! never part of what an enclosure says, and no enclosure semantics
//! depend on it. The kernel's identity channels do read it:
//! `Interval::repr_bits` reports the stored bits, and content keys
//! (`editor-core`'s eval memo), `geom-core`'s `bit_identity` and
//! `topo`'s source bit witnesses are built from them. That is a reason
//! for the bit to be a function of the source and the inputs (below),
//! not for any operation to preserve it. There is no sign-preservation
//! convention, and none is owed: `+`, `−` and `neg` give the sign `f64`
//! would on point operands, `abs` gives `+0` as `f64::abs` does, and
//! `×` and `÷` give `+0` for a zero factor or numerator whatever the
//! operands' signs.
//!
//! What IS owed is that the bit is a function of the source and the
//! inputs (D9). Every endpoint chosen between two candidates — `min_i`,
//! `max_i`, `hull`, `intersection`, and the corner folds of `×` and `÷`
//! — therefore decides a choice between zeros of opposite sign by rule:
//! **a lower endpoint takes `-0`, an upper endpoint `+0`**, in either
//! operand order. `f64::min`/`f64::max` (IEEE 754-2008 `minNum`/
//! `maxNum`) leave that choice unspecified, and what they compile to
//! answers it differently by optimisation level and operand order. The
//! rule is the outward one, the direction every padded endpoint here
//! already leans, and it makes `hull` and `intersection` commute bit
//! for bit.
//!
//! ## Soundness contract
//!
//! Every operation returns an enclosure of the TRUE real image of its
//! input enclosures (containment, certified against inari-with-MPFR as
//! oracle in `tests/`), with the IEEE 1788 decoration as the poison
//! channel: decoration below `Def` must never decide topology (the
//! kernel's M0 ruling).
//!
//! **`Trv` on the wire is not always a domain violation.** Three
//! distinct things lower a decoration to `Trv`, and a consumer reading
//! the channel has to tell them apart:
//! 1. a silent DOMAIN CLAMP (`sqrt` of a zero-straddling box, `asin` /
//!    `acos` past ±1, `tan` where a pole is possible, division by a
//!    zero-touching divisor) — the class this contract is about, and the
//!    reason the clamp can never decide anything;
//! 2. `atan2` at a box containing the ORIGIN, where the function is
//!    genuinely undefined at a point of its own input;
//! 3. **[`DInterval::intersection`], on EVERY input** — see
//!    `docs/semantics-diffs.md` §D7 (titled for `hull`, whose divergence
//!    it is; `intersection` is the 1788-conforming case it is defined
//!    against) for why. A result of `[3, 4]` from two clean operands
//!    carries `Trv` and is perfectly trustworthy.
//!
//! (3) is listed here, and only listed, because a consumer that started
//! consulting the decoration inside `lo()`/`hi()` would poison every
//! intersection result — and that consumer's author is reading this
//! header, not the divergences file. What they need from here is that
//! the case EXISTS; why it is right is §D7's, and is not repeated.
//!
//! Pads are derived, not guessed: `docs/derivations.md` proves each
//! function pad conservative from (a) the correctly-rounded ops 1-step
//! neighbor lemma and (b) libm's CI-enforced BIT-DISTANCE bounds (1 for
//! the sin family, 2 for atan2) via Lemma P3 (k bit-steps from the
//! correctly rounded reference need k+1 outward steps), backed by the
//! differential harness.
//!
//! ## Honest domain contract (big arguments)
//!
//! Endpoint values of `sin`/`cos`/`tan` are accurate for ALL finite
//! arguments (libm uses full Payne–Hanek reduction). What degrades for
//! huge inputs is *extremum/pole localization*: the conservative grid
//! test loses the ability to prove absence entirely once `|x| ≳ 2^52 ≈
//! 4·10^15` (π-grid quotient enclosure wider than 1), and loses it on
//! SOME inputs from about `|x| ≈ 2^32` — the two thresholds are seven
//! binades apart and `consts::grid_possibly_hits` records both, because
//! the harness's tightness ceilings depend on the earlier one.
//! Consequences, by design:
//! - `sin`/`cos`: widen toward the trivial enclosure `[-1, 1]` — sound,
//!   maximally loose, decoration untouched;
//! - `tan`: returns the whole line with decoration `Trv` (a loud refusal:
//!   pole-freedom is no longer provable).
//!
//! Nothing ever returns a thin wrong interval.
//!
//! ## Tightness (a contract, enforced in both tiers)
//!
//! vs inari (correctly rounded): arithmetic and `sqrt` ≤ 1 ulp per
//! inexact endpoint; transcendentals ≤ 4 ulp per endpoint plus
//! conservative extremum capture; `atan2` boxes containing the origin
//! return the full-range hull (inari may be tighter there). Looseness is
//! acceptable by contract; unsoundness is not.
//!
//! Two things compute with those numbers, because a bound nothing
//! computes with is one careless "let us pad a bit more to be safe" from
//! silently widening every enclosure in the kernel with all lanes green:
//! - `tests/pad_contract.rs` bounds each PAD from above against the
//!   backend's own value, in the oracle-free tier the kernel's CI runs,
//!   so a raised `PAD_ULPS` goes red immediately;
//! - `Tightness`' ceiling in `tests/certify.rs` bounds the whole
//!   ENCLOSURE against the correctly-rounded oracle, which catches a
//!   widening that does not come from a pad.
//!
//! Two accumulators carry no ceiling. The huge-magnitude window's is
//! complete — its looseness is documented and unbounded by design. **
//! `powi`'s is a deferral, not an unguardable**: something downstream
//! does compute with that width (`crates/geom-core`'s
//! `powi_f64_lane_is_contained_by_the_padded_enclosure`), and an
//! exponent-dependent ceiling is derivable and not derived. **That is
//! owed work, not a contract** — do not read the absence of a ceiling
//! here as a statement that none exists.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

#[cfg(step_ops)]
pub mod steps {
    //! Scratch, never merged: operations by kind, for the step log.
    use std::cell::Cell;
    thread_local! {
        /// Sums and differences; products; quotients and roots; the rest.
        pub static OPS: [Cell<u64>; 4] = const { [const { Cell::new(0) }; 4] };
        /// What is left till the next sample of the stack.
        static LEFT: Cell<i64> = const { Cell::new(0) };
    }
    /// What takes a sample, and how many units lie between two.
    pub static HOOK: std::sync::OnceLock<(fn(), i64)> = std::sync::OnceLock::new();
    /// `n` units done.
    #[inline]
    pub fn tick(n: i64) {
        let _ = LEFT.try_with(|l| {
            let v = l.get() - n;
            l.set(v);
            if v < 0 {
                due(l);
            }
        });
    }
    #[cold]
    #[inline(never)]
    fn due(l: &Cell<i64>) {
        if let Some(&(f, every)) = HOOK.get() {
            l.set(every + l.get());
            if l.get() < 0 { l.set(every) }
            f();
        } else {
            l.set(1 << 20);
        }
    }
    #[inline]
    pub(crate) fn op(k: usize) {
        let _ = OPS.try_with(|c| c[k].set(c[k].get().wrapping_add(1)));
        tick(1);
    }
}

mod algebraic;
mod arith;
mod consts;
mod interval;
mod invtrig;
mod ops;
mod round;
mod trig;

pub use consts::{frac_pi_2, pi, tau};
pub use interval::{DInterval, Decoration};
