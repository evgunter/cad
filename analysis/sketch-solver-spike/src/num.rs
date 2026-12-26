//! The scalars the constraint equations are written over: f64, a hand-made
//! outward-rounded interval, and a forward-mode dual with a small fixed gradient.
use std::ops::{Add, Div, Mul, Neg, Sub};

pub trait Num:
    Copy
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    fn c(v: f64) -> Self;
    /// (cos, sin)
    fn cos_sin(self) -> (Self, Self);
    fn sq(self) -> Self;
    fn sqrt(self) -> Self;
}

impl Num for f64 {
    fn c(v: f64) -> f64 {
        v
    }
    fn cos_sin(self) -> (f64, f64) {
        (libm::cos(self), libm::sin(self))
    }
    fn sq(self) -> f64 {
        self * self
    }
    fn sqrt(self) -> f64 {
        f64::sqrt(self)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Iv {
    pub lo: f64,
    pub hi: f64,
}
impl Iv {
    pub fn new(lo: f64, hi: f64) -> Iv {
        Iv { lo, hi }
    }
    /// Every operation moves both ends outward by at least an ulp of theirs
    /// (|x|·2⁻⁵²·1.03 ≥ ulp(x)), and by the smallest normal number where that is
    /// more. A NaN end becomes the whole line.
    #[inline(always)]
    fn out(lo: f64, hi: f64) -> Iv {
        const E: f64 = 2.3e-16;
        let (l, h) = (
            lo - lo.abs() * E - f64::MIN_POSITIVE,
            hi + hi.abs() * E + f64::MIN_POSITIVE,
        );
        // An infinite end stays infinite except where the wrong way round, which is NaN here.
        if l <= h {
            Iv { lo: l, hi: h }
        } else {
            Iv {
                lo: f64::NEG_INFINITY,
                hi: f64::INFINITY,
            }
        }
    }
    pub fn mag(self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }
}
impl Add for Iv {
    type Output = Iv;
    fn add(self, o: Iv) -> Iv {
        // An exact zero adds nothing, so sparse gradients stay sparse.
        if o.lo == 0.0 && o.hi == 0.0 {
            return self;
        }
        if self.lo == 0.0 && self.hi == 0.0 {
            return o;
        }
        Iv::out(self.lo + o.lo, self.hi + o.hi)
    }
}
impl Sub for Iv {
    type Output = Iv;
    fn sub(self, o: Iv) -> Iv {
        self + -o
    }
}
impl Neg for Iv {
    type Output = Iv;
    fn neg(self) -> Iv {
        Iv {
            lo: -self.hi,
            hi: -self.lo,
        }
    }
}
impl Mul for Iv {
    type Output = Iv;
    #[inline(always)]
    fn mul(self, o: Iv) -> Iv {
        if (self.lo == 0.0 && self.hi == 0.0) || (o.lo == 0.0 && o.hi == 0.0) {
            return Iv { lo: 0.0, hi: 0.0 };
        }
        let (a, b, c, d) = (
            self.lo * o.lo,
            self.lo * o.hi,
            self.hi * o.lo,
            self.hi * o.hi,
        );
        if (a + b + c + d).is_nan() {
            return Iv {
                lo: f64::NEG_INFINITY,
                hi: f64::INFINITY,
            };
        }
        let (p, q) = if a < b { (a, b) } else { (b, a) };
        let (r, s) = if c < d { (c, d) } else { (d, c) };
        Iv::out(if p < r { p } else { r }, if q > s { q } else { s })
    }
}
impl Div for Iv {
    type Output = Iv;
    fn div(self, o: Iv) -> Iv {
        if o.lo <= 0.0 && o.hi >= 0.0 {
            return Iv::out(f64::NAN, 0.0);
        }
        if self.lo == 0.0 && self.hi == 0.0 {
            return self;
        }
        self * Iv::out(1.0 / o.hi, 1.0 / o.lo)
    }
}
impl Num for Iv {
    fn c(v: f64) -> Iv {
        Iv { lo: v, hi: v }
    }
    /// The value at the middle, plus or minus the half-width (both slopes are at
    /// most 1) and an allowance above libm's error.
    fn cos_sin(self) -> (Iv, Iv) {
        let m = 0.5 * (self.lo + self.hi);
        let r = (self.hi - m).max(m - self.lo) + 1e-15;
        let f = |v: f64| Iv::out(v - r, v + r);
        (f(libm::cos(m)), f(libm::sin(m)))
    }
    fn sq(self) -> Iv {
        let (a, b) = (self.lo * self.lo, self.hi * self.hi);
        let r = Iv::out(
            if self.lo <= 0.0 && self.hi >= 0.0 {
                0.0
            } else {
                a.min(b)
            },
            a.max(b),
        );
        Iv {
            lo: r.lo.max(0.0),
            hi: r.hi,
        }
    }
    fn sqrt(self) -> Iv {
        let r = Iv::out(self.lo.max(0.0).sqrt(), self.hi.sqrt());
        Iv {
            lo: r.lo.max(0.0),
            hi: r.hi,
        }
    }
}

/// A value along a piece of path: a + b·τ for every τ in [0, h]. Two points that move
/// together keep an exact difference, which plain intervals of their coordinates lose.
#[derive(Clone, Copy, Debug)]
pub struct Along {
    pub a: Iv,
    pub b: Iv,
    pub h: f64,
}
impl Along {
    pub fn range(self) -> Iv {
        self.a + self.b * Iv::new(0.0, self.h)
    }
    /// The mean value form: f(a + bτ) lies in f(a) + f'(range)·b·τ.
    fn mean(self, fa: Iv, slope: Iv) -> Along {
        Along {
            a: fa,
            b: slope * self.b,
            h: self.h,
        }
    }
    fn is_fixed(self) -> bool {
        self.b.lo == 0.0 && self.b.hi == 0.0
    }
}
impl Add for Along {
    type Output = Along;
    fn add(self, o: Along) -> Along {
        Along {
            a: self.a + o.a,
            b: self.b + o.b,
            h: self.h.max(o.h),
        }
    }
}
impl Neg for Along {
    type Output = Along;
    fn neg(self) -> Along {
        Along {
            a: -self.a,
            b: -self.b,
            h: self.h,
        }
    }
}
impl Sub for Along {
    type Output = Along;
    fn sub(self, o: Along) -> Along {
        self + -o
    }
}
impl Mul for Along {
    type Output = Along;
    fn mul(self, o: Along) -> Along {
        // (a + bτ)(c + dτ) = ac + (a·d + b·(c + dτ))·τ
        Along {
            a: self.a * o.a,
            b: self.a * o.b + self.b * o.range(),
            h: self.h.max(o.h),
        }
    }
}
impl Div for Along {
    type Output = Along;
    fn div(self, o: Along) -> Along {
        if o.is_fixed() {
            return Along {
                a: self.a / o.a,
                b: self.b / o.a,
                h: self.h,
            };
        }
        let r = o.range();
        self * o.mean(Iv::c(1.0) / o.a, -(Iv::c(1.0) / Num::sq(r)))
    }
}
impl Num for Along {
    fn c(v: f64) -> Along {
        Along {
            a: Iv::c(v),
            b: Iv::c(0.0),
            h: 0.0,
        }
    }
    fn cos_sin(self) -> (Along, Along) {
        let (ca, sa) = self.a.cos_sin();
        let (c, s) = self.range().cos_sin();
        (self.mean(ca, -s), self.mean(sa, c))
    }
    fn sq(self) -> Along {
        // a² + (2a + bτ)·b·τ
        let two = Iv::c(2.0) * self.a + self.b * Iv::new(0.0, self.h);
        self.mean(self.a.sq(), two)
    }
    fn sqrt(self) -> Along {
        if self.is_fixed() {
            return Along {
                a: self.a.sqrt(),
                ..self
            };
        }
        self.mean(self.a.sqrt(), Iv::c(0.5) / self.range().sqrt())
    }
}

/// The most variables one constraint reads, and one place for its dimension.
pub const N: usize = 9;
#[derive(Clone, Copy, Debug)]
pub struct Du<S> {
    pub v: S,
    pub g: [S; N],
}
impl<S: Num> Du<S> {
    fn map2(v: S, a: &Self, b: &Self, f: impl Fn(S, S) -> S) -> Self {
        let mut g = [S::c(0.0); N];
        for i in 0..N {
            g[i] = f(a.g[i], b.g[i]);
        }
        Du { v, g }
    }
    fn scale(v: S, a: &Self, k: S) -> Self {
        let mut g = [S::c(0.0); N];
        for i in 0..N {
            g[i] = a.g[i] * k;
        }
        Du { v, g }
    }
}
impl<S: Num> Add for Du<S> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Du::map2(self.v + o.v, &self, &o, |a, b| a + b)
    }
}
impl<S: Num> Sub for Du<S> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Du::map2(self.v - o.v, &self, &o, |a, b| a - b)
    }
}
impl<S: Num> Neg for Du<S> {
    type Output = Self;
    fn neg(self) -> Self {
        Du::scale(-self.v, &self, S::c(-1.0))
    }
}
impl<S: Num> Mul for Du<S> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Du::map2(self.v * o.v, &self, &o, |a, b| a * o.v + b * self.v)
    }
}
impl<S: Num> Div for Du<S> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        Du::map2(q, &self, &o, |a, b| (a - q * b) / o.v)
    }
}
impl<S: Num> Num for Du<S> {
    fn c(v: f64) -> Self {
        Du {
            v: S::c(v),
            g: [S::c(0.0); N],
        }
    }
    fn cos_sin(self) -> (Self, Self) {
        let (c, s) = self.v.cos_sin();
        (Du::scale(c, &self, -s), Du::scale(s, &self, c))
    }
    fn sq(self) -> Self {
        Du::scale(self.v.sq(), &self, S::c(2.0) * self.v)
    }
    fn sqrt(self) -> Self {
        let r = self.v.sqrt();
        Du::scale(r, &self, S::c(0.5) / r)
    }
}
