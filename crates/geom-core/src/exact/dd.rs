//! **Double-double arithmetic**: a real carried as the unevaluated sum
//! of two `f64`s, about 106 bits, each operation one of the double-word
//! algorithms whose error is proved in units of `u² = 2⁻¹⁰⁶`.
//!
//! The algorithms and their bounds are those of Joldes, Muller and
//! Popescu, "Tight and rigorous error bounds for basic building blocks of
//! double-word arithmetic" (ACM TOMS 44(2), 2017; *JMP* below), as
//! formally proven, and in one case tightened, by Muller and Rideau,
//! "Formalization of double-word arithmetic, and comments on …" (ACM TOMS
//! 48(1), 2022; *MR*), and for the square root Lefèvre, Louvet, Muller,
//! Picot and Rideau, "Accurate calculation of Euclidean norms using
//! double-word arithmetic" (ACM TOMS 49(1), 2023; *LLMPR*). Each bound is
//! on the relative error of one operation whose operands are double-word
//! numbers, and holds in the absence of underflow and overflow: a result
//! or an intermediate below the normal range, or one that overflows,
//! voids it, and an operation's caller who can meet either says what it
//! does about that case.

use super::{fast_two_sum, two_product, two_sum};

/// **A double-double** (a *double-word number*, JMP §1): the real
/// `hi + lo`, kept as two `f64`s with `hi` the nearest `f64` to the sum
/// (`|lo| ≤ ulp(hi)/2`). Every constructor and operation here keeps that
/// invariant, which each operation's bound assumes of its operands.
///
/// Two double-doubles are equal exactly when their real values are
/// (`hi` is the value's rounding and `lo` the exact rest), so the derived
/// `PartialEq` compares reals.
///
/// The arithmetic is `+`, `−`, `×` and `÷` (the `core::ops` traits) and
/// [`Self::sqrt`]; each documents its algorithm and its bound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dd {
    hi: f64,
    lo: f64,
}

impl Dd {
    /// Zero.
    pub const ZERO: Self = Self { hi: 0.0, lo: 0.0 };

    /// `x`, exactly.
    #[must_use]
    pub const fn of(x: f64) -> Self {
        Self { hi: x, lo: 0.0 }
    }

    /// An error-free transform's `(head, rest)` pair, which is a
    /// double-double as it stands.
    const fn pair((hi, lo): (f64, f64)) -> Self {
        Self { hi, lo }
    }

    /// `a + b`, exactly ([`two_sum`]).
    #[must_use]
    pub fn sum(a: f64, b: f64) -> Self {
        Self::pair(two_sum(a, b))
    }

    /// `a − b`, exactly ([`two_sum`]).
    #[must_use]
    pub fn difference(a: f64, b: f64) -> Self {
        Self::sum(a, -b)
    }

    /// `a · b`, exactly where the product neither overflows nor falls
    /// below the normal range ([`two_product`]).
    #[must_use]
    pub fn product(a: f64, b: f64) -> Self {
        Self::pair(two_product(a, b))
    }

    /// The leading part: the value rounded to the nearest `f64` (the
    /// type's invariant), so also its `f64` reading.
    #[must_use]
    pub const fn hi(self) -> f64 {
        self.hi
    }

    /// The trailing part: the value less [`Self::hi`], exactly.
    #[must_use]
    pub const fn lo(self) -> f64 {
        self.lo
    }

    /// `|self|`, exactly.
    #[must_use]
    pub fn abs(self) -> Self {
        if self.hi < 0.0 { -self } else { self }
    }

    /// `x·y` for an `f64` `y` by DWTimesFP1 (JMP Algorithm 7; relative
    /// error at most `(3/2)u² + 4u³`, JMP Theorem 4.1). The product
    /// [`Div`](core::ops::Div) is proven with.
    fn times_f64(self, y: f64) -> Self {
        let (ch, cl1) = two_product(self.hi, y);
        let cl2 = self.lo * y;
        let (th, tl) = fast_two_sum(ch, cl2);
        Self::pair(fast_two_sum(th, tl + cl1))
    }

    /// **`√self`**, by SQRTDWtoDW (LLMPR Algorithm 8): relative error at
    /// most `(25/8)u²` (LLMPR Theorem 3.6 in the published text, 3.5 in
    /// the 2021 preprint; asymptotically optimal), for
    /// `self` at least `2⁻⁹⁶⁸` (the theorem's `x ≥ 2^2k`,
    /// `k ≥ (e_min + p)/2`). Zero answers zero, and a negative value NaN,
    /// as `f64::sqrt` does.
    #[must_use]
    pub fn sqrt(self) -> Self {
        if self.hi == 0.0 {
            return Self::ZERO;
        }
        if self.hi < 0.0 {
            return Self::of(f64::NAN);
        }
        let sh = self.hi.sqrt();
        let rho1 = (-sh).mul_add(sh, self.hi);
        let rho2 = self.lo + rho1;
        Self::pair(fast_two_sum(sh, rho2 / (2.0 * sh)))
    }
}

impl core::ops::Neg for Dd {
    type Output = Self;

    /// `−self`, exactly.
    fn neg(self) -> Self {
        Self {
            hi: -self.hi,
            lo: -self.lo,
        }
    }
}

impl core::ops::Add for Dd {
    type Output = Self;

    /// The sum by AccurateDWPlusDW (JMP Algorithm 6, the QD library's
    /// "IEEE addition"): relative error at most `3u²/(1 − 4u)`, under
    /// `3u² + 13u³` (JMP Theorem 3.1; asymptotically optimal, MR
    /// Property 2.1), whatever the operands' signs. (The "sloppy" sum,
    /// JMP Algorithm 5, has no relative bound when they differ.)
    fn add(self, y: Self) -> Self {
        let (sh, sl) = two_sum(self.hi, y.hi);
        let (th, tl) = two_sum(self.lo, y.lo);
        let (vh, vl) = fast_two_sum(sh, sl + th);
        Self::pair(fast_two_sum(vh, tl + vl))
    }
}

impl core::ops::Sub for Dd {
    type Output = Self;

    /// `self + (−y)`, the sum's algorithm and bound.
    fn sub(self, y: Self) -> Self {
        self + -y
    }
}

impl core::ops::Mul for Dd {
    type Output = Self;

    /// The product by DWTimesDW3 (JMP Algorithm 12, with fused
    /// multiply-adds): relative error at most `(4u² + ½u³)/(1 + u)²`,
    /// under `4u²` (MR Theorem 2.8, tightening JMP Theorem 5.4's `5u²`).
    fn mul(self, y: Self) -> Self {
        let (ch, cl1) = two_product(self.hi, y.hi);
        let tl0 = self.lo * y.lo;
        let tl1 = self.hi.mul_add(y.lo, tl0);
        let cl2 = self.lo.mul_add(y.hi, tl1);
        Self::pair(fast_two_sum(ch, cl1 + cl2))
    }
}

impl core::ops::Div for Dd {
    type Output = Self;

    /// The quotient by DWDivDW2 (JMP Algorithm 17, its partial product
    /// by DWTimesFP1): relative error at most `15u² + 56u³` (JMP
    /// Theorem 7.1, formally proven in MR). A zero divisor answers NaN,
    /// where `f64` division answers `±∞` for a nonzero dividend: the
    /// partial product `y·th` multiplies the zero divisor by `th = ±∞`,
    /// and `0·∞` is NaN.
    fn div(self, y: Self) -> Self {
        let th = self.hi / y.hi;
        let r = y.times_f64(th);
        let pi_h = self.hi - r.hi;
        let delta_l = self.lo - r.lo;
        let delta = pi_h + delta_l;
        Self::pair(fast_two_sum(th, delta / y.hi))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use crate::test_support::RawEnds as _;

    use super::Dd;
    use crate::exact::Dyadic;
    use core::cmp::Ordering;

    /// `x`'s exact value.
    fn exact(x: Dd) -> Dyadic {
        Dyadic::of(x.hi())
            .unwrap()
            .plus(&Dyadic::of(x.lo()).unwrap())
    }

    /// `k·2⁻ⁿ`, exactly.
    fn units(k: i64, n: i64) -> Dyadic {
        Dyadic::int(k).scaled(-n)
    }

    /// Whether `|got − want| ≤ bound·|want|`, decided exactly.
    fn within(got: &Dyadic, want: &Dyadic, bound: &Dyadic) -> bool {
        got.minus(want).abs() <= bound.times(&want.abs())
    }

    /// `3u² + 13u³`, the sum's bound.
    fn sum_bound() -> Dyadic {
        units(3, 106).plus(&units(13, 159))
    }

    /// Whether `x` keeps the type's invariant: `hi` is `hi + lo` rounded.
    fn normalised(x: Dd) -> bool {
        x.hi() + x.lo() == x.hi() && x.lo().abs() <= x.hi().abs() * f64::EPSILON / 2.0
    }

    /// A double-double drawn over sixty binades either way of one, its
    /// rest anywhere within half an ulp of its head, either sign.
    fn draw(rng: &mut test_utils::fuzz::Rng) -> Dd {
        let e = i32::try_from(rng.below(120)).unwrap() - 60;
        let hi = rng.range(1.0, 2.0) * 2f64.powi(e) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let lo = rng.range(-0.5, 0.5) * f64::EPSILON * hi.abs();
        let x = Dd::sum(hi, lo);
        assert!(normalised(x), "{x:?} is a double-double");
        x
    }

    /// **Every operation stays within its cited bound of the exact
    /// result**, over random operands of either sign and sixty binades
    /// of spread, so sums that cancel to a few bits are drawn. The sum,
    /// difference and product are compared with their exact values; the
    /// quotient `q ≈ x/y` by `|q·y − x| ≤ b·|x|`, which is its relative
    /// error; the root `s ≈ √x` by `|s² − x| ≤ (2b + b²)·x`, which a
    /// relative error `b` implies. Red with the sloppy sum (no relative
    /// bound across signs), or a product, quotient or root whose
    /// low-order term is dropped.
    #[test]
    fn every_operation_is_within_its_cited_bound() {
        let mut rng = test_utils::fuzz::start("exact::dd::cited_bounds");
        let product_bound = units(4, 106);
        let quotient_bound = units(15, 106).plus(&units(56, 159));
        let root_bound = units(25, 109);
        let root_check = root_bound.scaled(1).plus(&root_bound.times(&root_bound));
        for _ in 0..test_utils::fuzz::scaled(4_000) {
            let why = test_utils::fuzz::replay();
            let (x, mut y) = (draw(&mut rng), draw(&mut rng));
            if rng.below(4) == 0 {
                // Close to `−x`, so the sum cancels.
                y = Dd::sum(-x.hi(), y.hi() * 2f64.powi(-40));
            }
            let (ex, ey) = (exact(x), exact(y));
            for (name, got, want, bound) in [
                ("x + y", x + y, ex.plus(&ey), sum_bound()),
                ("x − y", x - y, ex.minus(&ey), sum_bound()),
                ("x · y", x * y, ex.times(&ey), product_bound.clone()),
            ] {
                assert!(normalised(got), "{name} of {x:?}, {y:?}: {got:?}; {why}");
                assert!(
                    within(&exact(got), &want, &bound),
                    "{name} of {x:?}, {y:?}: {got:?} past its bound; {why}"
                );
            }
            let q = x / y;
            assert!(normalised(q), "x / y of {x:?}, {y:?}: {q:?}; {why}");
            assert!(
                within(&exact(q).times(&ey), &ex, &quotient_bound),
                "x / y of {x:?}, {y:?}: {q:?} past its bound; {why}"
            );
            let s = x.abs().sqrt();
            let (es, ax) = (exact(s), ex.abs());
            assert!(normalised(s), "√|x| of {x:?}: {s:?}; {why}");
            assert!(
                within(&es.times(&es), &ax, &root_check),
                "√|x| of {x:?}: {s:?} past its bound; {why}"
            );
        }
    }

    /// **A sum across signs keeps its relative accuracy**: JMP's operands
    /// (§3, after Algorithm 5) on which the sloppy sum answers zero for
    /// the exact `2⁻¹⁰⁶`. Red with the sloppy sum.
    #[test]
    fn a_sum_across_signs_is_not_the_sloppy_sum() {
        let p = 2f64.powi(-53);
        let x = Dd::sum(1.0 + 8.0 * p, -p);
        let y = Dd::sum(-1.0 - 6.0 * p, -p + p * p);
        let want = exact(x).plus(&exact(y));
        assert_eq!(want, units(1, 106), "the operands sum to 2⁻¹⁰⁶");
        let got = x + y;
        assert!(
            within(&exact(got), &want, &sum_bound()),
            "{got:?} against 2⁻¹⁰⁶"
        );
    }

    /// **The product is DWTimesDW3, not DWTimesDW2**: the operands JMP
    /// report (§5, after Theorem 5.3) as their worst case for Algorithm 11,
    /// the product without the `xl·yl` term, whose relative error there is
    /// about `4.94u²`, past Algorithm 12's `4u²`; Algorithm 12's is about
    /// `0.95u²`. The random draws above do not find such a case: a product
    /// that drops the term stays inside `4u²` on all of them. Red with
    /// that product.
    #[test]
    fn the_product_keeps_the_low_parts_product() {
        let x = Dd::sum(
            4_515_802_244_422_058.0,
            -2_189_678_420_952_711.0 / 2f64.powi(52),
        );
        let y = Dd::sum(
            4_503_988_428_047_019.0,
            -2_248_477_851_812_015.0 / 2f64.powi(52),
        );
        assert_eq!(
            exact(x),
            Dyadic::int(4_515_802_244_422_058).minus(&units(2_189_678_420_952_711, 52)),
            "the operands are JMP's, exactly"
        );
        assert_eq!(
            exact(y),
            Dyadic::int(4_503_988_428_047_019).minus(&units(2_248_477_851_812_015, 52)),
            "the operands are JMP's, exactly"
        );
        let got = x * y;
        assert!(
            within(&exact(got), &exact(x).times(&exact(y)), &units(4, 106)),
            "{got:?} past 4u² of x · y"
        );
    }

    /// **The edges**: an exact zero and a negative under the root answer
    /// as `f64::sqrt` does, a zero divisor answers NaN (not `f64`'s `∞`),
    /// and the constructors are exact on what they are given.
    #[test]
    fn the_edges_answer_zero_or_nan_and_the_constructors_are_exact() {
        assert_eq!(Dd::ZERO.sqrt(), Dd::ZERO, "√0");
        assert!(Dd::of(-1.0).sqrt().hi().is_nan(), "√−1 is NaN");
        assert!((Dd::of(1.0) / Dd::ZERO).hi().is_nan(), "1 / 0 is NaN");
        assert!((Dd::of(-1.0) / Dd::ZERO).hi().is_nan(), "−1 / 0 is NaN");
        assert!((Dd::ZERO / Dd::ZERO).hi().is_nan(), "0 / 0 is NaN");
        let tenth = Dd::product(0.1, 0.1);
        assert_eq!(
            exact(tenth),
            Dyadic::of(0.1).unwrap().times(&Dyadic::of(0.1).unwrap()),
            "the product is exact"
        );
        assert_eq!(
            exact(Dd::difference(1.0, 1e-30)).cmp(&Dyadic::int(1)),
            Ordering::Less,
            "the difference keeps what rounding drops"
        );
        assert_eq!((-tenth).abs(), tenth, "|−x| = x");
    }

    test_utils::gated_to!["crates/geom-core/src/exact/dd.rs"];
}
