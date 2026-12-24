//! **A decision read through a perfect square's root takes an arm only
//! where every member of the box takes it** (`sym/signed.rs`'s
//! `square_tightened`): review rows for the read that took no arm on a
//! cylinder seam's radial sag.
//!
//! The read replaces a straddling term-by-term enclosure of `p` by the
//! square of its root's enclosure, where `poly_sqrt` finds a root. These
//! rows sample squares, near-squares (a square less a little, which is
//! negative somewhere near the root's zero) and squares spelled with a
//! shared term, over boxes that hold the root's zero and boxes that do
//! not, and hold every arm the tier takes against the members.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::predicate::{Band, Margin};
use geom_core::sym::with_session_rules;
use geom_core::{Interval, ParamSymbol, Real, Sym, SymBudget, SymRules, Tol};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        SymSquareReadReview,
    }
}

fn over(name: &str, lo: f64, hi: f64) -> Sym<Interval> {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// A small deterministic generator: dyadic values in `[−1, 1]` on a
/// grid of 1/64.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let k = ((self.0 >> 33) % 129) as i64 - 64;
        k as f64 / 64.0
    }
}

/// Which arm `select_le_zero(p, a, a + 1)` took over the box: `Some(true)`
/// the `p ≤ 0` arm, `Some(false)` the other, `None` neither.
fn arm(
    build: impl Fn(Sym<Interval>, Sym<Interval>) -> Sym<Interval>,
    bx: [(f64, f64); 2],
) -> Option<bool> {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let band = Band::linear(Tol::witness()).unwrap();
    let (taken, _) = with_session_rules(budget, SymRules::shipped(), || {
        let x = over("x", bx[0].0, bx[0].1);
        let y = over("y", bx[1].0, bx[1].1);
        let a = over("a", 3.0, 4.0);
        let p = build(x, y);
        let low = p.select_le_zero(a, a + Sym::from_f64(1.0)) - a;
        let hi = p.select_le_zero(a, a + Sym::from_f64(1.0)) - (a + Sym::from_f64(1.0));
        let is_zero = |m: Sym<Interval>| {
            matches!(
                geom_core::k_stats::decide(Asked::SymSquareReadReview, Margin::of(m), band),
                Ok(geom_core::predicate::Sign::Zero)
            )
        };
        if is_zero(low) {
            Some(true)
        } else if is_zero(hi) {
            Some(false)
        } else {
            None
        }
    });
    taken
}

/// **No arm the square read takes is wrong at a member**: 400 random
/// boxes of squares `(c₀ + c₁x + c₂y)²`, near-squares (the square less
/// `2⁻¹⁰`) and squares with a shared term spelled twice
/// (`(c₀ + c₁x + c₂y + xy − yx)²`), each arm held against the members'
/// range, read off the root's corners (it is linear). A square over a
/// box its root's zero crosses is zero at a member, so no `> 0` arm may
/// be taken there.
///
/// Red where a straddling enclosure is tightened through a root it is
/// not the square of, or the square's enclosure is read past its zero.
#[test]
fn the_square_reads_arm_holds_at_every_member() {
    let mut g = Lcg(0x5eed_9719);
    let (mut taken, mut tried, mut straddled) = (0usize, 0usize, 0usize);
    for case in 0..400 {
        let c = [g.next(), g.next(), g.next()];
        let (x0, y0) = (g.next(), g.next());
        let (wx, wy) = ((g.next().abs() + 0.02) / 2.0, (g.next().abs() + 0.02) / 2.0);
        let bx = [(x0 - wx, x0 + wx), (y0 - wy, y0 + wy)];
        let kind = case % 3;
        let delta = if kind == 1 { 1.0 / 1024.0 } else { 0.0 };
        let q = move |x: Sym<Interval>, y: Sym<Interval>| {
            let k = |v: f64| Sym::from_f64(v);
            let base = k(c[0]) + k(c[1]) * x + k(c[2]) * y;
            if kind == 2 {
                base + x * y - y * x
            } else {
                base
            }
        };
        let build = move |x: Sym<Interval>, y: Sym<Interval>| {
            let r = q(x, y);
            r * r - Sym::from_f64(delta)
        };
        tried += 1;
        let Some(le_zero) = arm(build, bx) else {
            continue;
        };
        taken += 1;
        // `q` is linear, so its range over the box is its corners' range;
        // `p = q² − δ` then ranges over `[min q² − δ, max q² − δ]`, with
        // `min q² = 0` where `q` changes sign in the box.
        let corners = [
            (bx[0].0, bx[1].0),
            (bx[0].0, bx[1].1),
            (bx[0].1, bx[1].0),
            (bx[0].1, bx[1].1),
        ]
        .map(|(x, y)| c[0] + c[1] * x + c[2] * y);
        let (q_lo, q_hi) = corners
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &q| {
                (l.min(q), h.max(q))
            });
        // A corner within rounding of zero is no witness either way.
        if q_lo.abs() <= 1e-12 || q_hi.abs() <= 1e-12 {
            continue;
        }
        let sq_min = if q_lo < 0.0 && 0.0 < q_hi {
            0.0
        } else {
            (q_lo * q_lo).min(q_hi * q_hi)
        };
        let sq_max = (q_lo * q_lo).max(q_hi * q_hi);
        let (p_min, p_max) = (sq_min - delta, sq_max - delta);
        let holds = if le_zero { p_max <= 0.0 } else { p_min > 0.0 };
        assert!(
            holds,
            "case {case} (kind {kind}, c {c:?}, box {bx:?}): the tier took the {} arm and \
             the members range over [{p_min}, {p_max}]",
            if le_zero { "≤ 0" } else { "> 0" }
        );
        if q_lo < 0.0 && 0.0 < q_hi {
            straddled += 1;
        }
    }
    println!(
        "arms taken on {taken} of {tried} boxes; {straddled} taken over a box the root's zero crosses"
    );
    assert!(
        taken > tried / 4,
        "the read takes too few arms to test: {taken} of {tried}"
    );
}
