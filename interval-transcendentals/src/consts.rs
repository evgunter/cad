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
/// [`neg_frac_pi_2`] is here: the [`Grid`]s' four phase offsets
/// (`frac_pi_2`, `neg_frac_pi_2`, `zero`, `pi`) are one family, and a
/// family is only checkable while all of it is in one module — the four
/// are, and a fifth built at a call site would be the drift this
/// placement refuses.
pub(crate) fn zero() -> DInterval {
    DInterval::make(0.0, 0.0, Decoration::Com)
}

/// **A grid `{c + p·k}` a trig enclosure asks about**: `sin`'s and
/// `cos`'s extrema and `tan`'s poles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grid {
    /// `sin`'s maxima, `π/2 + 2πk`.
    SinMax,
    /// `sin`'s minima, `−π/2 + 2πk`.
    SinMin,
    /// `cos`'s maxima, `2πk`.
    CosMax,
    /// `cos`'s minima, `π + 2πk`.
    CosMin,
    /// `tan`'s poles, `π/2 + πk`.
    TanPole,
}

impl Grid {
    /// The grid's offset `c` and period `p`, enclosed. What
    /// [`grid_by_quotients`]' proof asks of them is held for each grid by
    /// `every_grid_is_one_the_quotients_proof_covers`.
    fn enclosed(self) -> (DInterval, DInterval) {
        match self {
            Self::SinMax => (frac_pi_2(), tau()),
            Self::SinMin => (neg_frac_pi_2(), tau()),
            Self::CosMax => (zero(), tau()),
            Self::CosMin => (pi(), tau()),
            Self::TanPole => (frac_pi_2(), pi()),
        }
    }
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
pub(crate) fn grid_possibly_hits(x: &DInterval, grid: Grid) -> bool {
    let (c, p) = grid.enclosed();
    debug_assert!(!x.is_empty() && !x.is_nai());
    if !x.lo.is_finite() || !x.hi.is_finite() {
        return true;
    }
    grid_by_quotients(x.lo, x.hi, c, p).unwrap_or_else(|| grid_by_division(x, c, p))
}

/// The grid test itself: K divided out in interval arithmetic, and
/// whether it holds an integer.
fn grid_by_division(x: &DInterval, c: DInterval, p: DInterval) -> bool {
    #[cfg(test)]
    tests::DIVISIONS.with(|n| n.set(n.get() + 1));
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

/// **[`grid_by_division`]'s answer for the finite range `lo..hi`, read
/// off two plain quotients, or `None` where they do not settle it**:
/// where one is [`TRUSTED`] or more in magnitude, or stands within
/// [`CLEAR`] of an integer. Where it answers it is the division's bit;
/// the proof is `docs/derivations.md` §4, "Two plain quotients".
#[inline]
fn grid_by_quotients(lo: f64, hi: f64, c: DInterval, p: DInterval) -> Option<bool> {
    debug_assert!(lo.is_finite() && hi.is_finite(), "a finite range");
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

    thread_local! {
        /// The divisions this thread has taken to settle a grid.
        pub(super) static DIVISIONS: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    }

    /// Every [`Grid`], each found from the one before it: the match has an
    /// arm for each, so one more is not left out.
    fn grids() -> impl Iterator<Item = Grid> {
        core::iter::successors(Some(Grid::SinMax), |g| match g {
            Grid::SinMax => Some(Grid::SinMin),
            Grid::SinMin => Some(Grid::CosMax),
            Grid::CosMax => Some(Grid::CosMin),
            Grid::CosMin => Some(Grid::TanPole),
            Grid::TanPole => None,
        })
    }

    /// **What the quotients' proof asks of a grid** (`docs/derivations.md`
    /// §4): an offset under 4 and a period over 3, each a point or one ulp
    /// wide.
    #[test]
    fn every_grid_is_one_the_quotients_proof_covers() {
        for grid in grids() {
            let (c, p) = grid.enclosed();
            assert!(c.lo.abs() < 4.0 && c.hi <= c.lo.next_up(), "{grid:?}: c");
            assert!(p.lo > 3.0 && p.hi <= p.lo.next_up(), "{grid:?}: p");
        }
    }

    /// The quotients settle `lo..hi` on a grid as the division does, or
    /// not at all. Whether they settled it.
    fn agrees(lo: f64, hi: f64, grid: Grid) -> bool {
        let (c, p) = grid.enclosed();
        let quick = grid_by_quotients(lo, hi, c, p);
        let divided = grid_by_division(&DInterval::make(lo, hi, Decoration::Com), c, p);
        assert!(
            quick.is_none_or(|q| q == divided),
            "{lo:e}..{hi:e} ({:#x}..{:#x}) on {grid:?}: the quotients say {quick:?}, the \
             division {divided}",
            lo.to_bits(),
            hi.to_bits()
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
    /// end `2^16` periods off or more, up to the largest finite one, and an
    /// end on a grid point. **They settle the plain ranges**, with and
    /// without a grid point in them, wider than a period too.
    #[test]
    fn the_quotients_hand_on_what_they_do_not_trust() {
        for grid in grids() {
            let (c, p) = grid.enclosed();
            let answer = |lo, hi| grid_by_quotients(lo, hi, c, p);
            let at = |k: f64| c.lo + k * p.lo;
            for far in [f64::MAX, 1e300, at(TRUSTED + 1.4)] {
                assert_eq!(answer(at(0.3), far), None, "{grid:?}: to {far:e}");
                assert_eq!(answer(-far, at(0.3)), None, "{grid:?}: from -{far:e}");
            }
            assert_eq!(answer(at(TRUSTED - 0.7), at(TRUSTED - 0.6)), Some(false));
            for k in [0.0, 1.0, -3.0, 1000.0] {
                assert_eq!(answer(at(k), at(k + 0.4)), None, "{grid:?}: from point {k}");
                assert_eq!(answer(at(k - 0.4), at(k)), None, "{grid:?}: to point {k}");
            }
            for (from, to, hit) in PLAIN {
                assert_eq!(
                    answer(at(from), at(to)),
                    Some(hit),
                    "{grid:?}: {from}..{to}"
                );
                assert!(agrees(at(from), at(to), grid));
            }
        }
    }

    /// Ranges whose ends stand clear of every grid point, in periods past
    /// the offset, and whether one holds a grid point.
    const PLAIN: [(f64, f64, bool); 6] = [
        (0.1, 0.9, false),
        (0.1, 0.1, false),
        (0.9, 1.1, true),
        (-0.1, 0.1, true),
        (-7.4, 12.6, true),
        (40_000.2, 40_000.7, false),
    ];

    /// **A plain range takes no division**, asked as the trig enclosures
    /// ask it; one that ends on a grid point takes one. Red where
    /// [`grid_possibly_hits`] goes to the division first, which answers the
    /// same and costs several times as much.
    #[test]
    fn a_plain_range_is_settled_with_no_division() {
        let taken = |lo: f64, hi: f64, grid| {
            let before = DIVISIONS.with(core::cell::Cell::get);
            let hit = grid_possibly_hits(&DInterval::from_bounds(lo, hi), grid);
            (hit, DIVISIONS.with(core::cell::Cell::get) - before)
        };
        for grid in grids() {
            let (c, p) = grid.enclosed();
            let at = |k: f64| c.lo + k * p.lo;
            for (from, to, hit) in PLAIN {
                assert_eq!(
                    taken(at(from), at(to), grid),
                    (hit, 0),
                    "{grid:?}: {from}..{to}"
                );
            }
            assert_eq!(
                taken(at(1.0), at(1.4), grid),
                (true, 1),
                "{grid:?}: from a point"
            );
        }
    }
}
