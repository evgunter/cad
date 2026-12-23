//! Enclosures of π-family constants and the conservative grid test.
//!
//! Direction facts (verified against the MPFR oracle in the harness, and
//! standard: the 53-bit round-to-nearest of π lands BELOW π, and scaling
//! by powers of two is exact):
//!   `f64::consts::PI       < π    < next_up(PI)`
//!   `f64::consts::FRAC_PI_2 < π/2 < next_up(FRAC_PI_2)`
//!   `f64::consts::TAU      < 2π   < next_up(TAU)`

use crate::interval::{DInterval, Decoration};

/// One-ulp-wide enclosure of π.
pub fn pi() -> DInterval {
    DInterval::make(
        core::f64::consts::PI,
        core::f64::consts::PI.next_up(),
        Decoration::Com,
    )
}

/// One-ulp-wide enclosure of 2π.
pub fn tau() -> DInterval {
    DInterval::make(
        core::f64::consts::TAU,
        core::f64::consts::TAU.next_up(),
        Decoration::Com,
    )
}

/// One-ulp-wide enclosure of π/2.
pub fn frac_pi_2() -> DInterval {
    DInterval::make(
        core::f64::consts::FRAC_PI_2,
        core::f64::consts::FRAC_PI_2.next_up(),
        Decoration::Com,
    )
}

/// One-ulp-wide enclosure of −π/2, for `sin`'s minimum grid.
///
/// It IS the negation of [`frac_pi_2`] rather than a second hand-written
/// pair of endpoints, because interval negation is exact (`arith.rs`'s
/// `Neg` swaps the endpoints and negates them, and f64 negation is
/// exact). That is what puts it under `certify_constants`' cross-check
/// against the MPFR oracle: the harness certifies `frac_pi_2`, and the
/// only step between them is exact.
///
/// `pub(crate)`, unlike its three siblings: they are re-exported from
/// `lib.rs` because the kernel's `Real` trait asks for them, and this one
/// is not on that surface.
pub(crate) fn neg_frac_pi_2() -> DInterval {
    -frac_pi_2()
}

/// Exact enclosure of 0, the phase offset of `cos`'s maxima.
///
/// Here rather than inline in `trig.rs` for the same reason
/// [`neg_frac_pi_2`] is here: `grid_possibly_hits`' four phase offsets
/// (`frac_pi_2`, `neg_frac_pi_2`, `zero`, `pi`) are one family, and a
/// family is only checkable while all of it is in one module — the four
/// are, and a fifth built at a call site would be the drift this
/// placement refuses.
pub(crate) fn zero() -> DInterval {
    DInterval::make(0.0, 0.0, Decoration::Com)
}

/// Conservative test: might the arithmetic grid `{c + k·p : k ∈ ℤ}`
/// intersect the (nonempty, non-NaI) interval `x`? `c` and `p` are tiny
/// enclosures of the (irrational) offset and period, `p > 0`.
///
/// Method: `K = (x − c) / p` in outward interval arithmetic; the grid
/// intersects `x` iff K contains an integer; outward rounding only WIDENS
/// K, so "K contains an integer" can only flip from false to true —
/// errors land on the conservative "possibly" side. Callers use:
/// - `possibly == true`  → include the extremum value / declare the pole
///   (loosening or extra poison, never unsoundness);
/// - `possibly == false` → PROOF that no grid point lies in `x`
///   (monotone-branch shortcut is then valid).
///
/// For very large `|x|` (≳ 2^52·p / width-of-p, i.e. ~4·10^15 here) K is
/// wider than 1 and always contains an integer: the test degrades to
/// "always possibly", which is exactly the documented graceful refusal
/// for huge arguments. Infinite bounds likewise return `true`.
///
/// **That is TOTAL degradation. Partial degradation starts seven
/// binades earlier, near `|x| ≈ 2^32`** — K's width passes 1 ulp of an
/// integer long before it passes 1 — and a false "possibly" there costs
/// a pinned extremum where the true image is a sliver. Measured: 0
/// false captures per 200 000 thin `sin` points below 2^31, 1 at 2^32,
/// 125 at 2^40, all 200 000 at 2^52. Sound throughout; loose from 2^32.
/// **`certify.rs`'s tightness ceilings depend on that number**, not on
/// the 2^52 one — see the constraint recorded on its `WINDOWS`.
///
/// **Most ranges never reach the division**: two plain quotients give its
/// answer wherever neither stands near an integer
/// ([`grid_by_quotients`]), and the division is taken only where they do
/// not settle it. The answer is the division's bit for bit.
pub(crate) fn grid_possibly_hits(x: &DInterval, c: DInterval, p: DInterval) -> bool {
    debug_assert!(!x.is_empty() && !x.is_nai());
    if !x.lo.is_finite() || !x.hi.is_finite() {
        return true;
    }
    grid_by_quotients(x.lo, x.hi, c, p).unwrap_or_else(|| grid_by_division(x, c, p))
}

/// The grid test itself: K divided out in interval arithmetic, and
/// whether it holds an integer.
fn grid_by_division(x: &DInterval, c: DInterval, p: DInterval) -> bool {
    let k = (*x - c) / p;
    debug_assert!(!k.is_empty() && !k.is_nai());
    if !k.lo.is_finite() || !k.hi.is_finite() {
        return true;
    }
    k.hi.floor() >= k.lo.ceil()
}

/// The quotients [`grid_by_quotients`] trusts, by magnitude.
const TRUSTED: f64 = 65_536.0; // 2^16

/// How far a quotient must stand from every integer to be trusted: 2^-30.
const CLEAR: f64 = 1.0 / 1_073_741_824.0;

/// **[`grid_by_division`]'s answer read off two plain quotients, or
/// `None` where they do not settle it.** It answers only where it proves
/// that the division gives the same bit, so it can only send a range to
/// the division that did not need it.
///
/// Let `a = (lo − c.lo) / p.lo` and `b = (hi − c.lo) / p.lo` in `f64`,
/// and `u = 2^-53`. Both are taken only where `|a|, |b| < 2^16`
/// ([`TRUSTED`]).
///
/// **`K.lo` lies within `2^-33` of `a`, and `K.hi` of `b`.** With
/// `t = lo − c.lo` exactly, `|t / p.lo| < 2^16·(1 + 3u)`:
/// - `a` rounds twice, so it is within `2.1u·|t / p.lo|` of `t / p.lo`.
/// - `K.lo` is the least of two quotients of the numerator's low end by
///   `p`'s two ends. The numerator rounds once and steps outward at most
///   once: `3u` relative. Each quotient does the same: `3u`. `p` is one
///   ulp wide, under `2u` relative.
/// - `K.lo`'s numerator takes `c.hi` for `c.lo`, one ulp of a number under
///   4 over a `p` above 3: under `2u` in the quotient.
///
/// So the two differ by under `10.2u·2^16 + 2u < 2^-33`. (A result below
/// the normal range rounds by under `2^-1074`, inside the slack.) `K.hi`
/// against `b` is the mirror image.
///
/// **Then the floors settle it.** Where `a` and `b` each stand `2^-30`
/// ([`CLEAR`]) or more from every integer, eight times that gap, no
/// integer lies between `a` and `K.lo` or between `b` and `K.hi`. So
/// `⌈K.lo⌉ = ⌊a⌋ + 1` and `⌊K.hi⌋ = ⌊b⌋`, and the division's test
/// `⌊K.hi⌋ ≥ ⌈K.lo⌉` is `⌊b⌋ > ⌊a⌋`. How wide the range is does not
/// enter: one of many periods has `⌊b⌋` far past `⌊a⌋`. (`q − ⌊q⌋` rounds
/// by at most `u`, which the eightfold gap holds too.)
///
/// **What it does not trust** goes to the division: a quotient of `2^16`
/// or more, an infinite or NaN one (each comparison is false of a NaN),
/// and an end near a grid point, where the division's own rounding
/// decides.
#[inline]
fn grid_by_quotients(lo: f64, hi: f64, c: DInterval, p: DInterval) -> Option<bool> {
    debug_assert!(c.lo.abs() < 4.0 && c.hi <= c.lo.next_up(), "a phase offset");
    debug_assert!(p.lo > 3.0 && p.hi <= p.lo.next_up(), "a period");
    let (a, b) = ((lo - c.lo) / p.lo, (hi - c.lo) / p.lo);
    let settled = |q: f64| {
        let past = q - q.floor();
        q.abs() < TRUSTED && (CLEAR..=1.0 - CLEAR).contains(&past)
    };
    (settled(a) && settled(b)).then(|| b.floor() > a.floor())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The direction facts this module's header asserts, checked rather
    /// than only written down. Each constant's enclosure must be the
    /// one-ulp bracket `[c, next_up(c)]` around the f64 constant, which
    /// is what makes it an enclosure of the irrational value given the
    /// header's rounding-direction facts (certified against MPFR in
    /// `certify_constants`).
    #[test]
    fn each_constant_is_the_one_ulp_bracket_above_its_f64() {
        for (iv, c, name) in [
            (pi(), core::f64::consts::PI, "pi"),
            (tau(), core::f64::consts::TAU, "tau"),
            (frac_pi_2(), core::f64::consts::FRAC_PI_2, "frac_pi_2"),
        ] {
            assert_eq!(iv.lo(), c, "{name}: lo");
            assert_eq!(iv.hi(), c.next_up(), "{name}: hi");
            assert_eq!(iv.decoration(), Decoration::Com, "{name}: dec");
        }
    }

    /// `neg_frac_pi_2` is the exact negation of `frac_pi_2`, endpoints
    /// swapped — the property that lets it inherit `frac_pi_2`'s
    /// certification instead of needing its own oracle row.
    #[test]
    fn neg_frac_pi_2_is_the_exact_negation_of_frac_pi_2() {
        let (p, n) = (frac_pi_2(), neg_frac_pi_2());
        assert_eq!(n.lo(), -p.hi());
        assert_eq!(n.hi(), -p.lo());
        assert_eq!(n.decoration(), p.decoration());
    }

    /// The grids the trig enclosures ask about: `sin`'s and `cos`'s
    /// extrema and `tan`'s poles.
    fn grids() -> [(DInterval, DInterval); 5] {
        [
            (frac_pi_2(), tau()),
            (neg_frac_pi_2(), tau()),
            (zero(), tau()),
            (pi(), tau()),
            (frac_pi_2(), pi()),
        ]
    }

    /// The quotients settle `lo..hi` on a grid as the division does, or
    /// not at all. Whether they settled it.
    fn agrees(lo: f64, hi: f64, (c, p): (DInterval, DInterval)) -> bool {
        let quick = grid_by_quotients(lo, hi, c, p);
        let divided = grid_by_division(&DInterval::make(lo, hi, Decoration::Com), c, p);
        assert!(
            quick.is_none_or(|q| q == divided),
            "{lo:e}..{hi:e} ({:#x}..{:#x}) on the grid {:e} + k·{:e}: the quotients say {quick:?}, \
             the division {divided}",
            lo.to_bits(),
            hi.to_bits(),
            c.lo,
            p.lo
        );
        quick.is_some()
    }

    /// `x` moved by `n` representable steps.
    fn ulps(x: f64, n: i64) -> f64 {
        (0..n.unsigned_abs()).fold(x, |x, _| if n < 0 { x.next_down() } else { x.next_up() })
    }

    /// **The quotients answer as the division does, wherever they answer**:
    /// drawn ranges on each grid the trig enclosures ask about. Lanes:
    /// ends at any bit pattern, subnormals among them; a range of any width
    /// at any magnitude to `2^70`; an end a few ulps from a multiple of
    /// `π/2` up to `2^60` of them, where the division's rounding decides;
    /// and an end whose quotient stands about [`CLEAR`] from an integer,
    /// inside and past [`TRUSTED`]. Red where the trusted magnitude is
    /// raised to `2^40`, or the clearance dropped to `2^-52`.
    #[test]
    fn the_quotients_answer_as_the_division_does() {
        use test_utils::fuzz::{Rng, scaled, start};
        fn sign(rng: &mut Rng) -> f64 {
            if rng.next_u64() & 1 == 0 { 1.0 } else { -1.0 }
        }
        let mut rng = start("consts::grid");
        for _ in 0..scaled(20_000) {
            let raw = |rng: &mut Rng| f64::from_bits(rng.next_u64());
            let subnormal = |rng: &mut Rng| f64::from_bits(rng.next_u64() & 0x800f_ffff_ffff_ffff);
            let quarter = |rng: &mut Rng| {
                let k = rng.log_uniform(1.0, 2f64.powi(60)).round();
                let steps = (rng.next_u64() % 17) as i64 - 8;
                ulps(sign(rng) * k * core::f64::consts::FRAC_PI_2, steps)
            };
            let clear = |rng: &mut Rng| {
                let k = rng.log_uniform(1.0, 2f64.powi(24)).round();
                let gap = sign(rng) * CLEAR * rng.range(0.5, 2.0);
                sign(rng) * (k + gap) * core::f64::consts::FRAC_PI_2
            };
            let any = |rng: &mut Rng| sign(rng) * rng.log_uniform(1e-12, 2f64.powi(70));
            let near = |rng: &mut Rng, x: f64| x + sign(rng) * rng.log_uniform(1e-16, 1e3);
            let (q, z, x) = (quarter(&mut rng), clear(&mut rng), any(&mut rng));
            let ranges = [
                (raw(&mut rng), raw(&mut rng)),
                (subnormal(&mut rng), subnormal(&mut rng)),
                (subnormal(&mut rng), near(&mut rng, 0.0)),
                (x, near(&mut rng, x)),
                (x, any(&mut rng)),
                (q, q),
                (q, ulps(q, (rng.next_u64() % 9) as i64)),
                (q, near(&mut rng, q)),
                (q, quarter(&mut rng)),
                (z, z),
                (z, near(&mut rng, z)),
                (z, clear(&mut rng)),
            ];
            for (a, b) in ranges {
                if a.is_finite() && b.is_finite() {
                    for grid in grids() {
                        agrees(a.min(b), a.max(b), grid);
                    }
                }
            }
        }
    }

    /// **What the quotients do not trust they hand to the division**: an
    /// infinite or NaN end, a finite one whose quotient overflows, one of
    /// `2^16` periods or more, and an end on or beside a grid point. **And
    /// they settle the plain ranges**, with and without a grid point in
    /// them, wider than a period too.
    #[test]
    fn the_quotients_hand_on_what_they_do_not_trust() {
        for (c, p) in grids() {
            let answer = |lo, hi| grid_by_quotients(lo, hi, c, p);
            for lo in [f64::NEG_INFINITY, f64::NAN, -f64::MAX, -1e300] {
                assert_eq!(answer(lo, c.lo + 0.3 * p.lo), None, "from {lo:e}");
            }
            for hi in [f64::INFINITY, f64::NAN, f64::MAX, 1e300] {
                assert_eq!(answer(c.lo + 0.3 * p.lo, hi), None, "to {hi:e}");
            }
            let at = |k: f64| c.lo + k * p.lo;
            for k in [0.0, 1.0, -3.0, 1000.0] {
                assert_eq!(answer(at(k), at(k + 0.4)), None, "from grid point {k}");
                assert_eq!(answer(at(k - 0.4), at(k)), None, "to grid point {k}");
            }
            assert_eq!(answer(at(TRUSTED + 0.3), at(TRUSTED + 0.4)), None);
            assert_eq!(answer(at(TRUSTED - 0.7), at(TRUSTED - 0.6)), Some(false));
            for (from, to, hit) in [
                (0.1, 0.9, false),
                (0.1, 0.1, false),
                (0.9, 1.1, true),
                (-0.1, 0.1, true),
                (-7.4, 12.6, true),
                (40_000.2, 40_000.7, false),
            ] {
                assert_eq!(answer(at(from), at(to)), Some(hit), "{from}..{to}");
                assert!(agrees(at(from), at(to), (c, p)));
            }
        }
    }
}
