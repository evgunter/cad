//! **A conic's position, and the one polynomial along a conic.**
//!
//! A conic states where it is as one opaque [`Position`],
//! `P(θ) = S + U·κ(θ) + V·σ(θ)`: `S` the point it stores, `U` and `V` its
//! semi-axis vectors, `κ` and `σ` the placement's two functions of the
//! parameter (`cos θ`, `sin θ` about a centre; `cos θ − cos θ₀`,
//! `sin θ − sin θ₀` about a point of the arc, the first formed as
//! `−(2·sin²(θ/2) − (1 − cos θ₀))` so nothing cancels at the anchor).
//! No reader sees `S`, the phase or the placement.
//!
//! A reader builds a [`ConicPoly`] from it: a polynomial in `(κ, σ)` of
//! degree at most four, about the same stored point. A height above a
//! plane is of degree one ([`Position::height`]), a squared distance
//! from a point or an axis of degree two ([`Position::squared_distance`]),
//! and products of these (a cone's form, a torus's implicit) are formed
//! by the reader with this type's sums and products. Each coefficient
//! carries a first-order bound on its own rounding, so a value read at a
//! parameter carries the bound that holds THERE ([`ConicPoly::jet_at`]),
//! not one whole-turn noise.
//!
//! The polynomial states numbers: values and derivatives with their
//! bound, a range over a window, a bound on its fourth derivative, the
//! magnitude its rounding is metered against, its half-angle
//! coefficients about an anchor the caller names, and at degree one its
//! extremes and roots, posed by the placement's own rule. Every band,
//! sign, meter and refusal is the caller's.

use geom_core::running::rounding_charge;
use geom_core::{Decide, Point3, Real, Rounded, UnitVec3, Vec3};

use super::{
    CREST_ROW, Held, anchored_roots, centred_roots, crest_roots, offset_crests, offset_extent,
    offsets, running_offsets, running_sin_cos,
};
use crate::azimuth::Azimuth;
use crate::curves::boxes::ArcWindow;

mod norm;

/// The highest degree a [`ConicPoly`] holds: a torus's implicit.
pub const MAX_DEGREE: usize = 4;

/// Coefficients indexed `[i][j]` for `κ^i·σ^j`, `i + j ≤ MAX_DEGREE`.
type Grid<X> = [[X; MAX_DEGREE + 1]; MAX_DEGREE + 1];

/// **Where a conic is**, `P(θ) = S + U·κ(θ) + V·σ(θ)` about the point it
/// stores ([module docs](self)). Opaque: its `Debug` names the type and
/// no field, and a reader reads it only by the polynomials it builds.
#[derive(Clone, Copy)]
pub struct Position<T: Real> {
    /// `S`, the stored point.
    at: Point3<T>,
    /// The unit seam and `axis × seam`, as the evaluator reads them.
    u: Vec3<T>,
    v: Vec3<T>,
    /// The unit plane normal.
    axis: Vec3<T>,
    /// `(a, b)`, the semi-axes along `u` and `v`.
    semi: (T, T),
    held: Held<T>,
}

impl<T: Real> core::fmt::Debug for Position<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Position").finish_non_exhaustive()
    }
}

impl<T: Real> Position<T> {
    /// The position of a conic stored at `at` (`held` names which point
    /// that is) with unit seam `u`, `v = axis × u` and semi-axes `semi`.
    pub(super) fn new(
        at: Point3<T>,
        (u, v, axis): (Vec3<T>, Vec3<T>, Vec3<T>),
        semi: (T, T),
        held: Held<T>,
    ) -> Self {
        Self {
            at,
            u,
            v,
            axis,
            semi,
            held,
        }
    }

    /// **The height along `n`**, `(a·(u·n), b·(v·n))`, read off `n`'s
    /// part across the conic's plane with no cancellation as the conic
    /// turns parallel to `n`'s plane (`(â × n) × â`, `n` moved by `∓|n|·â`
    /// first, so its cross with `â` cancels nothing). `n` need not be unit.
    pub(super) fn along(&self, n: Vec3<T>) -> (T, T) {
        let (a, b) = self.semi;
        let axis = self.axis;
        let across = |m: Vec3<T>| axis.cross(m).cross(axis);
        let scaled = axis * n.norm();
        let (facing, away) = (across(n - scaled), across(n + scaled));
        let key = axis.dot(n);
        let d = Vec3::new(
            key.select_le_zero(away.x, facing.x),
            key.select_le_zero(away.y, facing.y),
            key.select_le_zero(away.z, facing.z),
        );
        (a * self.u.dot(d), b * self.v.dot(d))
    }

    /// **The conic's height along `n` from `o`**, `(P(θ) − o)·n`, of
    /// degree one: the stored point's height ([`crate::plane_offset`])
    /// plus [`Self::along`]'s pair, bit for bit. `n` need not be unit.
    ///
    /// Each coefficient's bound is that of its own formula: the same
    /// formula in running arithmetic (`geom_core::running`), its bound
    /// and its distance from the plain value. [`Self::along`] reads the
    /// frame as square, where the curve the stored numbers state has the
    /// pair `(a·(u·n), b·(v·n))`; the two differ by exactly
    /// `a·((u·n)(|â|² − 1) − (u·â)(â·n))` (and `v`'s likewise), which is
    /// charged as measured, so the bound holds of the stated curve on any
    /// admitted frame.
    #[must_use]
    pub fn height(&self, o: Point3<T>, n: Vec3<T>) -> ConicPoly<T> {
        let (p, q) = self.along(n);
        let (a, b) = self.semi;
        let (rp, rq) = self.along_rounded(n);
        let skew = self.skew_along(n);
        let h = crate::frame::plane_offset(o, n, self.at);
        let rh = crate::frame::plane_offset_rounded(o, n, self.at);
        let off = |plain: T, run: Rounded<T>| {
            exact(plain).with_charge(run.error + (plain - run.value).abs())
        };
        let reach = n.norm();
        let d = self.at - o;
        let products = (d.x * n.x).abs() + (d.y * n.y).abs() + (d.z * n.z).abs();
        let mut c = ConicPoly::zero(self.held);
        c.c[0][0] = off(h, rh);
        c.c[1][0] = off(p, rp).with_charge(a.abs() * skew.0);
        c.c[0][1] = off(q, rq).with_charge(b.abs() * skew.1);
        c.mag[0][0] = products;
        c.mag[1][0] = a.abs() * reach;
        c.mag[0][1] = b.abs() * reach;
        c.degree = 1;
        c
    }

    /// [`Self::along`] in running arithmetic, its inputs exact.
    fn along_rounded(&self, n: Vec3<T>) -> (Rounded<T>, Rounded<T>) {
        use geom_core::running::{cross, dot, exact_vec};
        let (a, b) = self.semi;
        let ax = exact_vec(self.axis);
        let nr = exact_vec(n);
        let len = dot(nr, nr).sqrt();
        let across = |m: [Rounded<T>; 3]| cross(cross(ax, m), ax);
        let facing = across(core::array::from_fn(|i| nr[i] - ax[i] * len));
        let away = across(core::array::from_fn(|i| nr[i] + ax[i] * len));
        let key = self.axis.dot(n);
        let d: [Rounded<T>; 3] =
            core::array::from_fn(|i| Rounded::select_le_zero(key, away[i], facing[i]));
        (
            dot(exact_vec(self.u), d) * exact(a),
            dot(exact_vec(self.v), d) * exact(b),
        )
    }

    /// **How far the square frame's pair stands from the stated one**, per
    /// unit semi-axis: bounds on `|(u·n)(|â|² − 1) − (u·â)(â·n)|` and on
    /// `v`'s, each term read at the scalar with its own dots' rounding
    /// (four units of their products) added, so a frame square to its
    /// rounding is charged only that.
    fn skew_along(&self, n: Vec3<T>) -> (T, T) {
        let unit = T::from_f64(4.0 * geom_core::UNIT_ROUNDOFF);
        let mag =
            |x: Vec3<T>, y: Vec3<T>| (x.x * y.x).abs() + (x.y * y.y).abs() + (x.z * y.z).abs();
        let dot_hi = |x: Vec3<T>, y: Vec3<T>| x.dot(y).abs() + unit * mag(x, y);
        let ax = self.axis;
        let defect = (ax.dot(ax) - T::one()).abs() + unit * mag(ax, ax);
        let along = dot_hi(ax, n);
        let one = |w: Vec3<T>| dot_hi(w, n) * defect + dot_hi(w, ax) * along;
        (one(self.u), one(self.v))
    }

    /// **The squared distance from `o`, or from the axis through `o`
    /// along the unit `axis`**, `|⊥(P(θ) − o)|²` with `⊥` the identity or
    /// the part across `axis`: `|e + U′·κ + V′·σ|²`, `e = ⊥(S − o)`,
    /// `U′ = a·⊥u`, `V′ = b·⊥v`. Of degree two, its constant the stored
    /// point's own squared distance, so beside the stored point every
    /// reading holds at the arc's scale however far the centre lies.
    #[must_use]
    pub fn squared_distance(&self, o: Point3<T>, axis: Option<UnitVec3<T>>) -> ConicPoly<T> {
        use geom_core::running::{dot, exact_vec};
        type V3<X> = [Rounded<X>; 3];
        // Each coefficient in running arithmetic, the stored numbers, the
        // stored directions and `o` taken as exact: its bound is its own
        // operations' rounding.
        let perp = |x: V3<T>| -> V3<T> {
            match axis {
                Some(w) => {
                    let w = exact_vec(w.get());
                    let along = dot(w, x);
                    core::array::from_fn(|i| x[i] - w[i] * along)
                }
                None => x,
            }
        };
        let (a, b) = self.semi;
        let d: V3<T> = core::array::from_fn(|i| {
            let (s, o) = ([self.at.x, self.at.y, self.at.z][i], [o.x, o.y, o.z][i]);
            exact(s) - exact(o)
        });
        let e = perp(d);
        let scaled = |v: Vec3<T>, k: T| -> V3<T> {
            let p = perp(exact_vec(v));
            core::array::from_fn(|i| p[i] * exact(k))
        };
        let (up, vp) = (scaled(self.u, a), scaled(self.v, b));
        let (dm, am, bm) = ((self.at - o).norm(), a.abs(), b.abs());
        let two = T::from_f64(2.0);
        let mut c = ConicPoly::zero(self.held);
        let mut put = |i: usize, j: usize, value: Rounded<T>, mag: T| {
            c.c[i][j] = value;
            c.mag[i][j] = mag;
        };
        put(0, 0, dot(e, e), dm.powi(2));
        put(1, 0, dot(e, up).doubled(), two * dm * am);
        put(0, 1, dot(e, vp).doubled(), two * dm * bm);
        put(2, 0, dot(up, up), am.powi(2));
        put(1, 1, dot(up, vp).doubled(), two * am * bm);
        put(0, 2, dot(vp, vp), bm.powi(2));
        c.degree = 2;
        c
    }

    /// The point at `theta`, `S + (U·κ + V·σ)`: an ellipse's
    /// [`super::Conic::point_at`] bit for bit (a circle's groups its sum
    /// as `S + (u·cos + v·sin)·r`, the same point to its rounding).
    #[must_use]
    pub fn point_at(&self, theta: T) -> Point3<T> {
        let (k, s) = kappa_sigma(self.held, theta);
        let (a, b) = self.semi;
        self.at + (self.u * (a * k) + self.v * (b * s))
    }
}

/// A stored number or a constant entered exactly.
fn exact<T: Real>(x: T) -> Rounded<T> {
    Rounded::exact(x)
}

/// A reading `value` with the first-order bound `error` its formation
/// states.
fn charged<T: Real>(value: T, error: T) -> Rounded<T> {
    exact(value).with_charge(error)
}

/// `(κ(θ), σ(θ))` for the placement `held`, as the evaluator forms them.
fn kappa_sigma<T: Real>(held: Held<T>, theta: T) -> (T, T) {
    match held {
        Held::Centre => {
            let (s, c) = theta.sin_cos();
            (c, s)
        }
        Held::Arc { phase } => offsets(theta, phase),
    }
}

/// The jets `(κ, κ′, κ″, κ‴)` and `(σ, σ′, σ″, σ‴)` at `θ`, each sine
/// and cosine charged an ulp and the offsets their own rounding.
fn kappa_sigma_jets<T: Real>(held: Held<T>, theta: T) -> ([Rounded<T>; 4], [Rounded<T>; 4]) {
    let (s, c) = running_sin_cos(theta);
    let (k0, s0) = match held {
        Held::Centre => (c, s),
        Held::Arc { phase } => running_offsets(theta, phase),
    };
    ([k0, -s, -c, s], [s0, c, -s, -c])
}

/// `(sup|κ|, sup|σ|)` over the whole turn: `1` about a centre, `1 + |k|`
/// about an anchor of phase `k`.
fn turn_sups<T: Real>(held: Held<T>) -> (T, T) {
    match held {
        Held::Centre => (T::one(), T::one()),
        Held::Arc { phase: (c0, s0) } => (T::one() + c0.abs(), T::one() + s0.abs()),
    }
}

/// The truncated product of two jets of order three (Leibniz).
fn jet_mul<T: Real>(f: [Rounded<T>; 4], g: [Rounded<T>; 4]) -> [Rounded<T>; 4] {
    let three = |x: Rounded<T>| x.doubled() + x;
    [
        f[0] * g[0],
        f[0] * g[1] + f[1] * g[0],
        f[0] * g[2] + (f[1] * g[1]).doubled() + f[2] * g[0],
        f[0] * g[3] + three(f[1] * g[2]) + three(f[2] * g[1]) + f[3] * g[0],
    ]
}

/// The truncated product of two majorant series of order four, every
/// term a magnitude.
fn major_mul<T: Real>(f: [T; 5], g: [T; 5]) -> [T; 5] {
    let binom: [[u8; 5]; 5] = [
        [1, 0, 0, 0, 0],
        [1, 1, 0, 0, 0],
        [1, 2, 1, 0, 0],
        [1, 3, 3, 1, 0],
        [1, 4, 6, 4, 1],
    ];
    core::array::from_fn(|n| {
        (0..=n).fold(T::zero(), |acc, k| {
            acc + T::integer(binom[n][k]) * f[k] * g[n - k]
        })
    })
}

/// The product of two trigonometric polynomials by their cosine and sine
/// coefficients, truncated at degree four (the factors' degrees sum to at
/// most four).
#[allow(clippy::type_complexity)]
fn trig_product<T: Real>(
    a: &([T; MAX_DEGREE + 1], [T; MAX_DEGREE + 1]),
    b: &([T; MAX_DEGREE + 1], [T; MAX_DEGREE + 1]),
) -> ([T; MAX_DEGREE + 1], [T; MAX_DEGREE + 1]) {
    let half = T::from_f64(0.5);
    let (mut cos, mut sin) = ([T::zero(); MAX_DEGREE + 1], [T::zero(); MAX_DEGREE + 1]);
    for k in 0..=MAX_DEGREE {
        for m in 0..=MAX_DEGREE - k {
            let (ck, sk, cm, sm) = (a.0[k], a.1[k], b.0[m], b.1[m]);
            let (cc, ss) = (ck * cm * half, sk * sm * half);
            let (cs, sc) = (ck * sm * half, sk * cm * half);
            let (sum, diff) = (k + m, k.abs_diff(m));
            cos[sum] = cos[sum] + cc - ss;
            cos[diff] = cos[diff] + cc + ss;
            sin[sum] = sin[sum] + cs + sc;
            match m.cmp(&k) {
                core::cmp::Ordering::Greater => sin[diff] = sin[diff] + cs - sc,
                core::cmp::Ordering::Less => sin[diff] = sin[diff] + sc - cs,
                core::cmp::Ordering::Equal => {}
            }
        }
    }
    (cos, sin)
}

/// **The one polynomial along a conic** ([module docs](self)):
/// `F(θ) = Σ c_ij·κ(θ)^i·σ(θ)^j`, `i + j ≤ degree ≤ 4`, about the point
/// the conic stores. Each coefficient carries a first-order bound on its
/// rounding and the magnitude it was formed from. Opaque: its `Debug`
/// names the type and no field.
#[derive(Clone, Copy)]
pub struct ConicPoly<T: Real> {
    c: Grid<Rounded<T>>,
    mag: Grid<T>,
    degree: u8,
    held: Held<T>,
}

impl<T: Real> core::fmt::Debug for ConicPoly<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ConicPoly").finish_non_exhaustive()
    }
}

/// The monomials `(i, j)` of a polynomial of `degree`.
fn monomials(degree: u8) -> impl Iterator<Item = (usize, usize)> {
    let d = usize::from(degree);
    (0..=d).flat_map(move |i| (0..=d - i).map(move |j| (i, j)))
}

impl<T: Real> ConicPoly<T> {
    fn zero(held: Held<T>) -> Self {
        Self {
            c: [[exact(T::zero()); MAX_DEGREE + 1]; MAX_DEGREE + 1],
            mag: [[T::zero(); MAX_DEGREE + 1]; MAX_DEGREE + 1],
            degree: 0,
            held,
        }
    }

    /// The degree, at most [`MAX_DEGREE`].
    #[must_use]
    pub fn degree(&self) -> u8 {
        self.degree
    }

    /// **This polynomial plus the constant `k`**, carried with its own
    /// bound.
    #[must_use]
    pub fn plus(mut self, k: Rounded<T>) -> Self {
        self.c[0][0] = self.c[0][0] + k;
        self.mag[0][0] = self.mag[0][0] + k.magnitude();
        self
    }

    /// **This polynomial times `k`**, `k` carried with its own bound.
    #[must_use]
    pub fn times(mut self, k: Rounded<T>) -> Self {
        for (i, j) in monomials(self.degree) {
            self.c[i][j] = self.c[i][j] * k;
            self.mag[i][j] = self.mag[i][j] * k.magnitude();
        }
        self
    }

    /// **The square of this polynomial**: [`Self::product`] with itself.
    #[must_use]
    pub fn square(&self) -> Self {
        self.product(self)
    }

    /// **The product of two polynomials along the same conic**, its
    /// degree their sum. A product past [`MAX_DEGREE`] is a reader's
    /// composition error, never an input's.
    #[must_use]
    pub fn product(&self, o: &Self) -> Self {
        let degree = self.degree + o.degree;
        if usize::from(degree) > MAX_DEGREE {
            unreachable!("a polynomial along a conic past degree four");
        }
        let mut out = Self::zero(self.held);
        out.degree = degree;
        for (i, j) in monomials(self.degree) {
            for (k, l) in monomials(o.degree) {
                out.c[i + k][j + l] = out.c[i + k][j + l] + self.c[i][j] * o.c[k][l];
                out.mag[i + k][j + l] = out.mag[i + k][j + l] + self.mag[i][j] * o.mag[k][l];
            }
        }
        out
    }

    /// The termwise combination of two polynomials along one conic.
    fn combine(&self, o: &Self, f: impl Fn(Rounded<T>, Rounded<T>) -> Rounded<T>) -> Self {
        let mut out = Self::zero(self.held);
        out.degree = self.degree.max(o.degree);
        for (i, j) in monomials(out.degree) {
            out.c[i][j] = f(self.c[i][j], o.c[i][j]);
            out.mag[i][j] = self.mag[i][j] + o.mag[i][j];
        }
        out
    }

    /// **The sum of two polynomials along the same conic.**
    #[must_use]
    pub fn sum(&self, o: &Self) -> Self {
        self.combine(o, |x, y| x + y)
    }

    /// **The difference of two polynomials along the same conic.**
    #[must_use]
    pub fn difference(&self, o: &Self) -> Self {
        self.combine(o, |x, y| x - y)
    }

    /// **`F`, `F′`, `F″` and `F‴` at `theta`**, each with a first-order
    /// bound on its distance from the exact polynomial's (the stored
    /// numbers and `theta` taken as exact), read at this point: the
    /// coefficients' bounds and every operation of the evaluation, each
    /// sine and cosine charged an ulp.
    #[must_use]
    pub fn jet_at(&self, theta: T) -> [Rounded<T>; 4] {
        let (kj, sj) = kappa_sigma_jets(self.held, theta);
        let one = [
            exact(T::one()),
            exact(T::zero()),
            exact(T::zero()),
            exact(T::zero()),
        ];
        let d = usize::from(self.degree);
        let mut kp = [one; MAX_DEGREE + 1];
        let mut sp = [one; MAX_DEGREE + 1];
        for i in 1..=d {
            kp[i] = jet_mul(kp[i - 1], kj);
            sp[i] = jet_mul(sp[i - 1], sj);
        }
        let mut f = [exact(T::zero()); 4];
        for (i, j) in monomials(self.degree) {
            let m = jet_mul(kp[i], sp[j]);
            for (fk, mk) in f.iter_mut().zip(m) {
                *fk = *fk + self.c[i][j] * mk;
            }
        }
        f
    }

    /// **`F` at `theta`**, with its bound read there ([`Self::jet_at`]).
    #[must_use]
    pub fn value_at(&self, theta: T) -> Rounded<T> {
        self.jet_at(theta)[0]
    }

    /// The majorant of `F`'s Taylor terms where `|κ| ≤ ks`, `|σ| ≤ ss`
    /// and every derivative of each is at most the matching entry of
    /// `rate`: its `[F, F′, …, F⁗]`, each coefficient at its value's
    /// magnitude plus its bound.
    fn majorant(&self, (ks, ss): (T, T), rate: [T; 4]) -> [T; 5] {
        let one = [T::one(), T::zero(), T::zero(), T::zero(), T::zero()];
        let kj = [ks, rate[0], rate[1], rate[2], rate[3]];
        let sj = [ss, rate[1], rate[0], rate[1], rate[0]];
        let d = usize::from(self.degree);
        let mut kp = [one; MAX_DEGREE + 1];
        let mut sp = [one; MAX_DEGREE + 1];
        for i in 1..=d {
            kp[i] = major_mul(kp[i - 1], kj);
            sp[i] = major_mul(sp[i - 1], sj);
        }
        let mut f = [T::zero(); 5];
        for (i, j) in monomials(self.degree) {
            let m = major_mul(kp[i], sp[j]);
            let c = self.c[i][j].magnitude();
            for (fk, mk) in f.iter_mut().zip(m) {
                *fk = *fk + c * mk;
            }
        }
        f
    }

    /// **A bound on the exact `|F⁗|` at every angle**
    /// ([`Self::derivative_bound`] of order four).
    #[must_use]
    pub fn fourth_bound(&self) -> T {
        self.derivative_bound(4)
    }

    /// **A bound on the exact `|F⁗|` over the window `(t0, t1)`**:
    /// [`Self::derivative_over`] of order four.
    #[must_use]
    pub fn fourth_over(&self, window: (T, T)) -> T {
        self.derivative_over(4, window)
    }

    /// **A bound on the exact `|F⁽ᵏ⁾|` over the window `(t0, t1)`**, `k`
    /// at most four: the coefficients' majorant with `κ`, `σ` and their
    /// derivatives bounded on the window from its middle (each moves by
    /// at most the half-width), so a window beside the stored point reads
    /// its own small offsets.
    #[must_use]
    pub fn derivative_over(&self, order: usize, (t0, t1): (T, T)) -> T {
        let half = T::from_f64(0.5);
        let m = (t0 + t1) * half;
        let w = (t1 - t0).abs() * half;
        let (k, s) = kappa_sigma(self.held, m);
        let (sin, cos) = m.sin_cos();
        let cap = |x: T| x.min(T::one());
        let (turn_k, turn_s) = turn_sups(self.held);
        let sups = ((k.abs() + w).min(turn_k), (s.abs() + w).min(turn_s));
        // κ′, κ‴ are ∓sin; κ″ is −cos; σ′, σ‴ are ±cos; σ″ is −sin.
        let (rs, rc) = (cap(sin.abs() + w), cap(cos.abs() + w));
        self.majorant(sups, [rs, rc, rs, rc])[order.min(4)].min(self.derivative_bound(order))
    }

    /// **The magnitude the coefficients' rounding is metered against**,
    /// over the whole turn: each coefficient's formation magnitude at its
    /// monomial's sup.
    #[must_use]
    pub fn terms(&self) -> T {
        let (ks, ss) = turn_sups(self.held);
        monomials(self.degree).fold(T::zero(), |acc, (i, j)| {
            acc + self.mag[i][j] * ks.powi(i as i32) * ss.powi(j as i32)
        })
    }

    /// **A bound on `|F|` over the whole turn** ([`Self::range_over_turn`]).
    #[must_use]
    pub fn sup(&self) -> T {
        let (lo, hi) = self.range_over_turn();
        lo.abs().max(hi.abs())
    }

    /// **The `(lo, hi)` of the exact `F` over the window `(t0, t1)`**: its
    /// Taylor terms read at the middle, each widened by its bound, and
    /// the fourth's tail at [`Self::fourth_over`].
    #[must_use]
    pub fn range_over(&self, (t0, t1): (T, T)) -> (T, T) {
        let half = T::from_f64(0.5);
        let m = (t0 + t1) * half;
        let w = (t1 - t0).abs() * half;
        let j = self.jet_at(m);
        let spread = j[1].magnitude() * w
            + j[2].magnitude() * w.powi(2) * half
            + j[3].magnitude() * w.powi(3) / T::from_f64(6.0)
            + self.fourth_over((t0, t1)) * w.powi(4) / T::from_f64(24.0);
        (j[0].lower_end() - spread, j[0].upper_end() + spread)
    }

    /// **The half-angle coefficients about `anchor`**: `a₀ … a₂ₙ`, low
    /// first, of `F(anchor + 2·atan t)·(1 + t²)ⁿ`, `n` the degree. Formed
    /// there: `(1 + t²)·κ` is `κ(anchor) − 2·sin(anchor)·t − (cos(anchor) +
    /// k_c)·t²` (and `σ` likewise), its constant the evaluator's own
    /// offset at the anchor, so nothing cancels beside the stored point.
    /// Entries past `2n` are zero.
    #[must_use]
    pub fn half_angle_about(&self, anchor: T) -> [T; 2 * MAX_DEGREE + 1] {
        let two = T::from_f64(2.0);
        let (sa, ca) = anchor.sin_cos();
        let (kc, ks) = match self.held {
            Held::Centre => (T::zero(), T::zero()),
            Held::Arc { phase } => phase,
        };
        let (k0, s0) = kappa_sigma(self.held, anchor);
        type P<X> = [X; 2 * MAX_DEGREE + 1];
        let mul = |f: P<T>, g: P<T>| -> P<T> {
            core::array::from_fn(|n| (0..=n).fold(T::zero(), |acc, k| acc + f[k] * g[n - k]))
        };
        let poly =
            |x: [T; 3]| -> P<T> { core::array::from_fn(|n| if n < 3 { x[n] } else { T::zero() }) };
        let kt = poly([k0, T::zero() - two * sa, T::zero() - (ca + kc)]);
        let st = poly([s0, two * ca, T::zero() - (sa + ks)]);
        let lift = poly([T::one(), T::zero(), T::one()]);
        let unit = poly([T::one(), T::zero(), T::zero()]);
        let d = usize::from(self.degree);
        let pow = |base: P<T>, e: usize| (0..e).fold(unit, |acc, _| mul(acc, base));
        monomials(self.degree).fold([T::zero(); 2 * MAX_DEGREE + 1], |acc, (i, j)| {
            let term = mul(mul(pow(kt, i), pow(st, j)), pow(lift, d - i - j));
            core::array::from_fn(|n| acc[n] + self.c[i][j].value * term[n])
        })
    }

    /// **This polynomial over the exact `d`**, each coefficient divided
    /// and charged its quotient's rounding.
    #[must_use]
    pub fn divided(mut self, d: T) -> Self {
        for (i, j) in monomials(self.degree) {
            self.c[i][j] = self.c[i][j].div_exact(d);
            self.mag[i][j] = self.mag[i][j] / d.abs();
        }
        self
    }

    /// **A bound on the distance of the computed `F` from the exact one
    /// at any angle**: the coefficients' bounds at their monomials' sups
    /// (each carries its own formation), and an evaluation's rounding
    /// charged against the coefficients' values at those sups.
    #[must_use]
    pub fn noise(&self) -> T {
        let (ks, ss) = turn_sups(self.held);
        let (errors, values) =
            monomials(self.degree).fold((T::zero(), T::zero()), |(e, v), (i, j)| {
                let sup = ks.powi(i as i32) * ss.powi(j as i32);
                (
                    e + self.c[i][j].error * sup,
                    v + self.c[i][j].value.abs() * sup,
                )
            });
        errors + rounding_charge(values)
    }

    /// **The polynomial's harmonics**: `F = Σₖ cos[k]·cos kθ + sin[k]·sin kθ`,
    /// expanded from `(κ, σ)` in the reals with `κ = cos θ − k_c`,
    /// `σ = sin θ − k_s`. A whole-turn statement: about an anchor its
    /// constant gathers terms of the semi-axes' size, so it is read only
    /// for bounds over the turn, each charged [`Self::noise`].
    fn harmonics(&self) -> ([T; MAX_DEGREE + 1], [T; MAX_DEGREE + 1]) {
        type H<X> = ([X; MAX_DEGREE + 1], [X; MAX_DEGREE + 1]);
        let (kc, ks) = match self.held {
            Held::Centre => (T::zero(), T::zero()),
            Held::Arc { phase } => phase,
        };
        let z = T::zero();
        let one: H<T> = ([T::one(), z, z, z, z], [z; 5]);
        let kappa: H<T> = ([T::zero() - kc, T::one(), z, z, z], [z; 5]);
        let sigma: H<T> = ([T::zero() - ks, z, z, z, z], [z, T::one(), z, z, z]);
        let d = usize::from(self.degree);
        let mut kp = [one; MAX_DEGREE + 1];
        let mut sp = [one; MAX_DEGREE + 1];
        for i in 1..=d {
            kp[i] = trig_product(&kp[i - 1], &kappa);
            sp[i] = trig_product(&sp[i - 1], &sigma);
        }
        monomials(self.degree).fold(([z; 5], [z; 5]), |(mut cos, mut sin), (i, j)| {
            let (mc, ms) = trig_product(&kp[i], &sp[j]);
            let c = self.c[i][j].value;
            for k in 0..=MAX_DEGREE {
                cos[k] = cos[k] + c * mc[k];
                sin[k] = sin[k] + c * ms[k];
            }
            (cos, sin)
        })
    }

    /// The harmonics' amplitudes `Aₖ = |(cos[k], sin[k])|`, `k ≥ 1`, and
    /// the constant.
    pub(super) fn amplitudes(&self) -> (T, [T; MAX_DEGREE + 1]) {
        let (cos, sin) = self.harmonics();
        let amp = core::array::from_fn(|k| {
            if k == 0 {
                T::zero()
            } else {
                (cos[k].powi(2) + sin[k].powi(2)).sqrt()
            }
        });
        (cos[0], amp)
    }

    /// **The `(lo, hi)` of the exact `F` over the whole turn**: the
    /// constant less and plus every harmonic's amplitude, widened by
    /// [`Self::noise`], whose chain charge covers the expansion's own
    /// rounding (halvings and sums of the coefficients at their
    /// magnitudes).
    #[must_use]
    pub fn range_over_turn(&self) -> (T, T) {
        let (c0, amp) = self.amplitudes();
        let swing = amp.iter().fold(T::zero(), |acc, &a| acc + a);
        let slack = self.noise();
        (c0 - swing - slack, c0 + swing + slack)
    }

    /// **A bound on the exact `|F⁽ⁿ⁾|` at every angle**, `n ≤ 4`: `Σ kⁿ·Aₖ`
    /// over the harmonics, and the whole-turn slack of
    /// [`Self::range_over_turn`] at `Nⁿ` (Bernstein's inequality at the
    /// degree `N`).
    #[must_use]
    pub fn derivative_bound(&self, n: usize) -> T {
        let (c0, amp) = self.amplitudes();
        let order = i32::try_from(n.min(4)).unwrap_or(4);
        let slack = self.noise();
        let top = T::integer(self.degree).powi(order);
        let base = if n == 0 { c0.abs() } else { T::zero() };
        amp.iter()
            .enumerate()
            .fold(base + top * slack, |acc, (k, &a)| {
                acc + T::integer(u8::try_from(k).unwrap_or(u8::MAX)).powi(order) * a
            })
    }

    /// **A degree-two polynomial split into its first degree and its
    /// second harmonic**: `F = F₁ + A·(κ² − σ²)/2 + B·κσ`, `A = c₂₀ − c₀₂`,
    /// `B = c₁₁`, with `F₁` of degree one about the same stored point. The
    /// part `m·(κ² + σ²)`, `m = (c₂₀ + c₀₂)/2`, is first-degree exactly:
    /// `m` about a centre, `−2m·(k_c·κ + k_s·σ)` about an anchor of phase
    /// `k`, so nothing is re-based. Returned with the second harmonic's
    /// amplitude `|(A/2, B/2)|` and a bound on the exact remainder's `|·|`
    /// over the turn, the bounds of its own coefficients included.
    #[must_use]
    pub fn split_second(&self) -> (Self, T, T) {
        let half = T::from_f64(0.5);
        let two = T::from_f64(2.0);
        let c = |i: usize, j: usize| self.c[i][j];
        let m = (c(2, 0) + c(0, 2)).div_exact(two);
        let mut first = Self::zero(self.held);
        first.degree = 1;
        let (k_c, k_s) = match self.held {
            Held::Centre => (T::zero(), T::zero()),
            Held::Arc { phase } => phase,
        };
        let shift = |k: T| (m * exact(k)).doubled();
        first.c[0][0] = match self.held {
            Held::Centre => c(0, 0) + m,
            Held::Arc { .. } => c(0, 0),
        };
        first.c[1][0] = c(1, 0) - shift(k_c);
        first.c[0][1] = c(0, 1) - shift(k_s);
        let m_mag = (self.mag[2][0] + self.mag[0][2]) * half;
        first.mag[0][0] = self.mag[0][0] + m_mag;
        first.mag[1][0] = self.mag[1][0] + two * m_mag * k_c.abs();
        first.mag[0][1] = self.mag[0][1] + two * m_mag * k_s.abs();
        let (a, b) = ((c(2, 0) - c(0, 2)).value * half, c(1, 1).value);
        let amp = (a.powi(2) + (b * half).powi(2)).sqrt();
        let (ks, ss) = turn_sups(self.held);
        // About a centre the remainder is the second harmonic itself, of
        // amplitude `amp`; about an anchor it is bounded term by term. The
        // bounds of its coefficients the first degree does not carry
        // (`c₂₀ − c₀₂` and `c₁₁`) are charged with it.
        // `|κ² − σ²|` reaches the larger square's sup, not their mean
        // (`(ks² + ss²)/2` holds only of `|κσ|`).
        let wider = ks.powi(2).max(ss.powi(2));
        let errors = (c(2, 0).error + c(0, 2).error) * half * wider + c(1, 1).error * ks * ss;
        let rest = match self.held {
            Held::Centre => amp,
            Held::Arc { .. } => a.abs() * wider + b.abs() * ks * ss,
        } + errors;
        (first, amp, rest)
    }

    /// The first-degree coefficients `(c₀, p, q)`.
    pub(super) fn first(&self) -> (T, T, T) {
        (self.c[0][0].value, self.c[1][0].value, self.c[0][1].value)
    }
}

/// **A first-degree polynomial along a conic** (a height above a plane,
/// [`Position::height`]): its readings posed per placement. About a
/// centre it is `c₀ + p·cos θ + q·sin θ`; about an anchor
/// `h + p·(cos θ − cos θ₀) + q·(sin θ − sin θ₀)`, read through the
/// evaluator's offsets. These read the first-degree coefficients and
/// nothing past them.
impl<T: Real> ConicPoly<T> {
    /// The height at `theta`.
    #[must_use]
    pub fn at(&self, theta: T) -> T {
        let (h, p, q) = self.first();
        let (k, s) = kappa_sigma(self.held, theta);
        match self.held {
            Held::Centre => h + p * k + q * s,
            Held::Arc { .. } => h + (p * k + q * s),
        }
    }

    /// **The first degree's pair `(p, q)`**: the cosine and sine parts of
    /// its harmonic, the same about either placement (the placement moves
    /// only the constant), so its crest lies at `atan2(q, p)`.
    #[must_use]
    pub fn pair(&self) -> (T, T) {
        let (_, p, q) = self.first();
        (p, q)
    }

    /// `dH/dθ` at `theta`, `q·cos θ − p·sin θ`: no position enters it.
    #[must_use]
    pub fn slope(&self, theta: T) -> T {
        let (_, p, q) = self.first();
        let (s, c) = theta.sin_cos();
        q * c - p * s
    }

    /// The swing `√(p² + q²)`: half the height's range over a turn.
    #[must_use]
    pub fn swing(&self) -> T {
        let (_, p, q) = self.first();
        (p.powi(2) + q.powi(2)).sqrt()
    }

    /// **The least and the greatest height over the whole conic**: about
    /// the centre its height less and plus the swing, about the anchor its
    /// height plus the trough's and the crest's offsets, each formed with
    /// no cancellation.
    #[must_use]
    pub fn extremes(&self) -> (T, T) {
        let (h, p, q) = self.first();
        match self.held {
            Held::Centre => {
                let swing = self.swing();
                (h - swing, h + swing)
            }
            Held::Arc { phase } => {
                let (trough, crest) = offset_crests(p, q, phase);
                (h + trough, h + crest)
            }
        }
    }

    /// **[`Self::extremes`] with a first-order bound on each**: the bounds
    /// of the three coefficients they are read from, and the reading's own
    /// rounding at its magnitude (a hypotenuse and a sum about a centre;
    /// about an anchor the offsets, each at most `1 + |k|` of the pair, and
    /// [`offset_crests`]' few operations).
    #[must_use]
    pub fn extremes_rounded(&self) -> (Rounded<T>, Rounded<T>) {
        let (lo, hi) = self.extremes();
        let error = self.first_error(turn_sups(self.held));
        (charged(lo, error), charged(hi, error))
    }

    /// **[`Self::extent`] with a first-order bound on each end**, read
    /// over `window`: the bounds of the three coefficients and the
    /// reading's own rounding, each at `κ`'s and `σ`'s sups over the
    /// window rather than the turn, so a window beside the stored point
    /// carries its own small offsets' rounding.
    ///
    /// Short of half a turn the window holds at most one crest or trough,
    /// and holds it where the slope ([`Self::slope`], which no position
    /// enters) runs from one sign to the other across it; a sign misread
    /// at an end is a crest at that end, where the end reads it. Wider,
    /// the window's own test decides ([`ArcWindow::crest_outside`]),
    /// which cancels to a few ulps of the swing, and is charged what a
    /// misjudged one costs: an end read for a crest, within `4u` of the
    /// swing.
    #[must_use]
    pub fn extent_rounded(&self, window: &ArcWindow<T>) -> (Rounded<T>, Rounded<T>) {
        let (ta, tb) = window.span();
        let (t0, t1) = (ta.min(tb), ta.max(tb));
        let (r0, r1) = (self.at(t0), self.at(t1));
        let (s0, s1) = (self.slope(t0), self.slope(t1));
        let (trough, crest) = self.extremes();
        let ends = (r0.min(r1), r0.max(r1));
        // Rising into a fall holds the crest; falling into a rise, the trough.
        let hi = (T::zero() - s0).max(s1).select_le_zero(crest, ends.1);
        let lo = s0.max(T::zero() - s1).select_le_zero(trough, ends.0);
        let (wide_lo, wide_hi) = self.extent(window);
        let swing = self.swing();
        let misjudged = T::from_f64(4.0 * geom_core::UNIT_ROUNDOFF) * swing;
        let wide = (t1 - t0) - T::pi();
        let (lo, hi, charge) = (
            wide.select_le_zero(lo, wide_lo),
            wide.select_le_zero(hi, wide_hi),
            wide.select_le_zero(T::zero(), misjudged),
        );
        let sup = |p: T, q: T| {
            let (lo, hi) = match self.held {
                Held::Centre => window.extent(T::zero(), p, q),
                Held::Arc { phase } => offset_extent(window, p, q, phase),
            };
            lo.abs().max(hi.abs())
        };
        let error = self.first_error((sup(T::one(), T::zero()), sup(T::zero(), T::one()))) + charge;
        (charged(lo, error), charged(hi, error))
    }

    /// The first-order bound on a first-degree reading where `|κ| ≤ ks`
    /// and `|σ| ≤ ss`: the coefficients' bounds there, and a few
    /// operations' rounding at the terms' magnitude.
    fn first_error(&self, (ks, ss): (T, T)) -> T {
        let (h, p, q) = (self.c[0][0], self.c[1][0], self.c[0][1]);
        let unit = T::from_f64(geom_core::UNIT_ROUNDOFF);
        let ops = T::from_f64(8.0);
        h.error
            + p.error * ks
            + q.error * ss
            + ops * unit * (h.value.abs() + self.swing() * (ks + ss))
    }

    /// **The `(lo, hi)` of the height over `window`**: an end reads as
    /// [`Self::at`] does, and a crest or trough inside the window as
    /// [`Self::extremes`] does.
    #[must_use]
    pub fn extent(&self, window: &ArcWindow<T>) -> (T, T) {
        let (h, p, q) = self.first();
        match self.held {
            Held::Centre => window.extent(h, p, q),
            Held::Arc { phase } => {
                let (lo, hi) = offset_extent(window, p, q, phase);
                (h + lo, h + hi)
            }
        }
    }
}

impl<T: Decide> ConicPoly<T> {
    /// The angle of the height's crest, in the angle window
    /// ([`Azimuth::principal_as`]).
    #[must_use]
    pub fn crest(&self) -> T {
        let (_, p, q) = self.first();
        Azimuth::of(q, p).principal_as(CREST_ROW, geom_core::Band::least())
    }

    /// **Where the height equals `level`**: `[falling, rising]`, the root
    /// past the crest and the one before it, posed per placement. About
    /// the centre each is read from the extreme that has crossed `level`
    /// the less, the crest's angle plus and less the half-chord. About the
    /// anchor the roots solve the evaluator's own form in `t = tan(φ/2)`,
    /// `φ = θ − θ₀` the angle from the anchor, by the pair that cancels
    /// nothing where the slope at the anchor is decided (ledger row F49).
    /// Where the height does not reach `level`, both are its extreme
    /// nearer it.
    #[must_use]
    pub fn roots(&self, level: T) -> [T; 2] {
        let (h, p, q) = self.first();
        let h = h - level;
        match self.held {
            Held::Centre => centred_roots(h, p, q),
            Held::Arc { phase } => anchored_roots(h, p, q, phase),
        }
    }

    /// **[`Self::roots`] with the extremes as the caller read them**:
    /// `(lo, hi)`, the height's least and greatest less `level`, the one
    /// nearer zero read to its own digits (through
    /// [`super::Conic::belly_along`]). About the centre the half-chord is
    /// read from the extreme that has crossed the less, as a fraction of
    /// the swing ([`crest_roots`]); about the anchor the roots are
    /// [`Self::roots`]', the extremes unread.
    #[must_use]
    pub fn roots_from(&self, level: T, (lo, hi): (T, T)) -> [T; 2] {
        let (h, p, q) = self.first();
        match self.held {
            Held::Centre => {
                let two = self.swing() + self.swing();
                crest_roots(self.crest(), ((T::zero() - lo) / two, hi / two))
            }
            Held::Arc { phase } => anchored_roots(h - level, p, q, phase),
        }
    }
}
