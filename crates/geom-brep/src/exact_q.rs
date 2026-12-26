//! Exact rationals for the oracle rows: a finite `f64`'s exact value,
//! the four operations, and Boehm's knot insertion over a coefficient
//! line, so a row can hold a refinement made in the ring against the
//! exact refined coefficients of the described spline.
#![allow(clippy::unwrap_used)]

use num_bigint::{BigInt, Sign};

/// An exact rational: `n / d`, `d > 0`.
#[derive(Clone, Debug)]
pub(crate) struct Q {
    n: BigInt,
    d: BigInt,
}

impl Q {
    /// The exact value of a finite `f64` (`m · 2^e`).
    pub(crate) fn of(x: f64) -> Self {
        let bits = x.to_bits();
        let sign: i64 = if bits >> 63 == 1 { -1 } else { 1 };
        let exp = i32::try_from((bits >> 52) & 0x7ff).unwrap();
        let frac = i64::try_from(bits & ((1 << 52) - 1)).unwrap();
        let (m, e) = if exp == 0 {
            (frac, -1074)
        } else {
            (frac | (1 << 52), exp - 1075)
        };
        let m = BigInt::from(sign * m);
        if e >= 0 {
            Self {
                n: m << usize::try_from(e).unwrap(),
                d: BigInt::from(1),
            }
        } else {
            Self {
                n: m,
                d: BigInt::from(1) << usize::try_from(-e).unwrap(),
            }
        }
    }

    /// The integer `n`.
    pub(crate) fn whole(n: BigInt) -> Self {
        Self {
            n,
            d: BigInt::from(1),
        }
    }

    pub(crate) fn add(&self, o: &Self) -> Self {
        Self {
            n: &self.n * &o.d + &o.n * &self.d,
            d: &self.d * &o.d,
        }
    }

    pub(crate) fn sub(&self, o: &Self) -> Self {
        Self {
            n: &self.n * &o.d - &o.n * &self.d,
            d: &self.d * &o.d,
        }
    }

    pub(crate) fn mul(&self, o: &Self) -> Self {
        Self {
            n: &self.n * &o.n,
            d: &self.d * &o.d,
        }
    }

    pub(crate) fn div(&self, o: &Self) -> Self {
        let (n, d) = (&self.n * &o.d, &self.d * &o.n);
        if d.sign() == Sign::Minus {
            Self { n: -n, d: -d }
        } else {
            Self { n, d }
        }
    }

    /// `|self|`.
    pub(crate) fn abs(&self) -> Self {
        Self {
            n: if self.n.sign() == Sign::Minus {
                -&self.n
            } else {
                self.n.clone()
            },
            d: self.d.clone(),
        }
    }

    /// `self ≤ o`, exactly.
    pub(crate) fn le(&self, o: &Self) -> bool {
        &self.n * &o.d <= &o.n * &self.d
    }

    /// `self / o` as an `f64`, to a few ulps: a measurement's read-out
    /// (how far an exact excess stands below its charge), never a
    /// decision. `o` is nonzero.
    pub(crate) fn ratio(&self, o: &Self) -> f64 {
        // n₁d₂ / (n₂d₁), both sides shifted to 64 significant bits.
        let (num, den) = (&self.n * &o.d, &o.n * &self.d);
        let top = |x: &BigInt| -> (f64, i64) {
            let bits = i64::try_from(x.bits()).unwrap();
            let shift = (bits - 64).max(0);
            let head = (x >> usize::try_from(shift).unwrap()).to_u64_digits().1;
            let mut v = 0.0;
            for (k, d) in head.iter().enumerate() {
                v += *d as f64 * 2f64.powi(64 * i32::try_from(k).unwrap());
            }
            (v, shift)
        };
        let ((a, ea), (b, eb)) = (top(&num), top(&den));
        if b == 0.0 {
            return f64::INFINITY;
        }
        let sign = if (num.sign() == Sign::Minus) == (den.sign() == Sign::Minus) {
            1.0
        } else {
            -1.0
        };
        sign * a / b * 2f64.powi(i32::try_from(ea - eb).unwrap())
    }

    /// `lo ≤ self ≤ hi`, exactly.
    pub(crate) fn within(&self, lo: f64, hi: f64) -> bool {
        let (lo, hi) = (Self::of(lo), Self::of(hi));
        &lo.n * &self.d <= &self.n * &lo.d && &self.n * &hi.d <= &hi.n * &self.d
    }
}

/// `(sin x, cos x)` of the `f64` `x` itself, for `|x| ≤ 4`, within
/// `2⁻¹⁴⁰`: a Taylor series in fixed point at `2⁻¹⁶⁰`, so a row reads
/// the exact sine and cosine of the angle a scalar was handed, not an
/// enclosure. There is no argument reduction. Each of the series' terms
/// (about seventy at `|x| = 4`) truncates by under two units of
/// `2⁻¹⁶⁰`, and the factors `|x|/k` carry each truncation forward by at
/// most `e⁴`, which is what `2⁻¹⁴⁰` covers. Past `|x| = 4` the terms
/// grow as `|x|ᵏ/k!` before they fall, so a large `x` would run long and
/// lose that bound; it is refused instead. The rows hand it half-angles.
pub(crate) fn sin_cos(x: f64) -> (Q, Q) {
    // work-bound: unspendable — no loop: the fractional bits of a fixed-point number
    const FIX: usize = 160;
    assert!(
        x.abs() <= 4.0,
        "exact_q::sin_cos holds its bound for |x| ≤ 4 only, got {x}"
    );
    let t = Q::of(x);
    let fixed = (t.n << FIX) / t.d;
    let (mut sin, mut cos) = (BigInt::from(0), BigInt::from(0));
    let mut term = BigInt::from(1) << FIX;
    let mut k = 0_u32;
    while term != BigInt::from(0) {
        match k % 4 {
            0 => cos += &term,
            1 => sin += &term,
            2 => cos -= &term,
            _ => sin -= &term,
        }
        k += 1;
        term = ((term * &fixed) >> FIX) / BigInt::from(k);
    }
    let one = BigInt::from(1) << FIX;
    (
        Q {
            n: sin,
            d: one.clone(),
        },
        Q { n: cos, d: one },
    )
}

/// `line`, the coefficients of a degree-`p` spline on `knots`, with
/// `u` inserted once (Boehm), exactly. `u` must lie strictly inside
/// the domain; the vector after is [`with_knot`]`(knots, u)`.
pub(crate) fn insert(knots: &[f64], p: usize, line: &[Q], u: f64) -> Vec<Q> {
    let n = line.len();
    // The span `s` with `knots[s] ≤ u < knots[s + 1]`.
    let s = (p..n).rfind(|&i| knots[i] <= u).unwrap();
    let uq = Q::of(u);
    (0..=n)
        .map(|i| {
            if i + p <= s {
                line[i].clone()
            } else if i > s {
                line[i - 1].clone()
            } else {
                let lo = Q::of(knots[i]);
                let a = uq.sub(&lo).div(&Q::of(knots[i + p]).sub(&lo));
                a.mul(&line[i]).add(&Q::of(1.0).sub(&a).mul(&line[i - 1]))
            }
        })
        .collect()
}

/// `knots` with `u` inserted in order.
pub(crate) fn with_knot(knots: &[f64], u: f64) -> Vec<f64> {
    let mut out = knots.to_vec();
    let at = out.partition_point(|&k| k <= u);
    out.insert(at, u);
    out
}

/// A row-major `nu × nv` net of `C` channels, each `u`-line refined by
/// inserting `us` in order (Boehm, exactly) on the degree-`p` vector
/// `knots`: the refined net and vector.
pub(crate) fn refine_u<const C: usize>(
    net: &[[Q; C]],
    (nu, nv): (usize, usize),
    (knots, p): (&[f64], usize),
    us: &[f64],
) -> (Vec<[Q; C]>, Vec<f64>) {
    let (mut net, mut knots, mut nu) = (net.to_vec(), knots.to_vec(), nu);
    for &u in us {
        let lines: Vec<[Vec<Q>; C]> = (0..nv)
            .map(|j| {
                core::array::from_fn(|c| {
                    let line: Vec<Q> = (0..nu).map(|i| net[i * nv + j][c].clone()).collect();
                    insert(&knots, p, &line, u)
                })
            })
            .collect();
        net = (0..=nu)
            .flat_map(|i| {
                let lines = &lines;
                (0..nv).map(move |j| core::array::from_fn(|c| lines[j][c][i].clone()))
            })
            .collect();
        knots = with_knot(&knots, u);
        nu += 1;
    }
    (net, knots)
}

/// The transpose of a row-major `nu × nv` net.
pub(crate) fn transposed<T: Clone>(net: &[T], (nu, nv): (usize, usize)) -> Vec<T> {
    (0..nv)
        .flat_map(|j| (0..nu).map(move |i| net[i * nv + j].clone()))
        .collect()
}
