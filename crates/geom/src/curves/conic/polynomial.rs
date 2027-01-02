//! **A conic's position, and the one polynomial along a conic.**
//!
//! A conic states where it is as one opaque [`Position`],
//! `P(t) = S + U·κ(t) + V·σ(t)`: `S` the point it stores, `U` and `V` its
//! conjugate semi-diameters there, and `κ`, `σ` the placement's two
//! functions of the parameter: `cos t`, `sin t` about a centre, `U` and
//! `V` its semi-axis vectors; `cos t − 1` (formed as `−2·sin²(t/2)`, so
//! nothing cancels at the anchor) and `sin t` about a point of the arc,
//! `U` and `V` the semi-axis vectors turned by the anchor's anomaly
//! ([`super::Turn::back`]), so every polynomial about an anchor is
//! written in the parameter from it whatever its phase.
//! No reader sees `S`, the phase or the placement.
//!
//! A reader builds a [`ConicPoly`] from it: a polynomial in `(κ, σ)` of
//! degree at most four, about the same stored point. A height above a
//! plane is of degree one ([`Position::height`]), a squared distance
//! from a point or an axis of degree two ([`Position::squared_distance`]),
//! and a reader forms what it needs past these (a cone's form) with this
//! type's sums and products, up to degree four. Each coefficient
//! carries a first-order bound on its own rounding, so a value read at a
//! parameter carries the bound that holds THERE ([`ConicPoly::jet_at`]),
//! not one whole-turn noise.
//!
//! The polynomial states numbers: values and derivatives with their
//! bound, a range over a window, a bound on its fourth derivative, a
//! whole-turn meter of its rounding, its half-angle
//! coefficients about an anchor the caller names, and at degree one its
//! extremes and roots, posed by the placement's own rule. Every band,
//! sign, meter and refusal is the caller's.

use geom_core::canonical_form::{Constants, FormTerm};
use geom_core::running::rounding_charge;
use geom_core::{Decide, Point3, Real, Rounded, UnitVec3, Vec3};

use super::{
    ConicRead, Held, Turn, anchored_roots, anomaly_offsets, centred_roots, crest_roots,
    offset_crests, offset_extent, running_anomaly_offsets, running_sin_cos,
};
use crate::Frame;
use crate::azimuth::{Azimuth, Quarter};
use crate::curves::boxes::ArcWindow;

mod norm;

/// **A compensated dot's second-order term, per unit of its products**:
/// `Dot2`'s `γ²` over its few error-free steps (Ogita, Rump and Oishi),
/// held by a short chain's charge squared, `(16u)² = 256u²`.
// bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
const COMPENSATED: f64 = (geom_core::SHORT_CHAIN_ULPS * geom_core::UNIT_ROUNDOFF)
    * (geom_core::SHORT_CHAIN_ULPS * geom_core::UNIT_ROUNDOFF);

/// The highest degree a [`ConicPoly`] holds: a torus's implicit.
// work-bound: unspendable — no loop: a degree, and no constructor makes a higher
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
    /// The principal directions `û` and `axis × û`, as the evaluator
    /// reads them; turned by [`Self::turn`] where a polynomial is formed.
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
    /// that is) with principal directions `u`, `v = axis × u` and
    /// semi-axes `semi`.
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

    /// The position of the conic of semi-axes `semi` centred on `frame`.
    pub(crate) fn centred(frame: &Frame<T>, semi: (T, T)) -> Self {
        Self::new(
            frame.origin(),
            (frame.u_ref(), frame.v_ref(), frame.axis()),
            semi,
            Held::Centre,
        )
    }

    /// The form every polynomial along this conic is written in: about a
    /// centre `(cos θ, sin θ)`; about an anchor `(cos t − 1, sin t)`, `t`
    /// the parameter from it, its two vectors the anchor's conjugate pair
    /// ([`Self::turn`]).
    fn form(&self) -> Held<T> {
        match self.held {
            Held::Centre => Held::Centre,
            Held::Arc { .. } => Held::Arc {
                phase: (T::one(), T::zero()),
            },
        }
    }

    /// The turn into the polynomial's form ([`Self::form`]): about an
    /// anchor, [`super::Turn::back`], the principal pair read along the
    /// anchor's conjugate pair `U·cos θ₀ + V·sin θ₀` and
    /// `V·cos θ₀ − U·sin θ₀`, in which
    /// `U·(cos(θ₀ + t) − cos θ₀) + V·(sin(θ₀ + t) − sin θ₀)` is
    /// `·(cos t − 1) + ·sin t`.
    const fn turn(&self) -> Turn<T> {
        Turn::of(self.held)
    }

    /// **What `v` is off the second principal direction `axis × û`**, which
    /// it stores rounded: `axis × û − v`, each component compensated
    /// ([`Real::difference_dot`]), so good to second order. The conic that
    /// the stored numbers state turns by the exact product
    /// ([`super::Conic::running_point`]): that one is the conic, and `v` is
    /// how a point of it is evaluated. A bound on a reading holds of both.
    fn second_off(&self) -> Vec3<T> {
        let (a, u, v) = (self.axis, self.u, self.v);
        let origin = [T::zero(); 3];
        let less = -T::one();
        Vec3::new(
            T::difference_dot([a.y, -a.z, v.x], origin, [u.z, u.y, less]),
            T::difference_dot([a.z, -a.x, v.y], origin, [u.x, u.z, less]),
            T::difference_dot([a.x, -a.y, v.z], origin, [u.y, u.x, less]),
        )
    }

    /// **The height along `n`**, `(a·(u·n), b·(v·n))` turned to the
    /// polynomial's form ([`Self::turn`]), read off `n`'s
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
        self.turn().back((a * self.u.dot(d), b * self.v.dot(d)))
    }

    /// **The conic's height along `n` from `o`**, `(P(θ) − o)·n`, of
    /// degree one: the stored point's height ([`crate::plane_offset`])
    /// plus [`Self::along`]'s pair, bit for bit. `n` need not be unit.
    ///
    /// The constant is compensated ([`Real::difference_dot`]), so it is
    /// charged a rounding of itself and its compensation's second-order
    /// term ([`COMPENSATED`] of its products). [`Self::along`] reads the frame as square, which keeps
    /// the pair's phase where the conic turns parallel to `n`'s plane;
    /// each of the pair is charged its distance from the stated curve's,
    /// `a·(u·n)` and `b·(v·n)` formed compensated, and that one's own
    /// bound. So the bound holds of the curve the stored numbers state on
    /// any admitted frame, and is the frame's own skew where it has one.
    #[must_use]
    pub fn height(&self, o: Point3<T>, n: Vec3<T>) -> ConicPoly<T> {
        let (p, q) = self.along(n);
        let (a, b) = self.semi;
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let unit = T::from_f64(geom_core::UNIT_ROUNDOFF);
        let products =
            |x: Vec3<T>, y: Vec3<T>| (x.x * y.x).abs() + (x.y * y.y).abs() + (x.z * y.z).abs();
        let compensated =
            |value: T, products: T| unit * value.abs() + T::from_f64(COMPENSATED) * products;
        // The stated pair `(a·(u·n), b·(v·n))`, each to its own bound,
        // turned to the polynomial's form with the turn's rounding.
        // It is formed twice, off `v` and off `axis × û`, whose difference
        // goes into the one dot: `off` below measures both, and nothing
        // charges `v`'s own rounding. Here the pair is read along one
        // direction, so the difference is taken along it, where it may
        // cancel; [`Self::squared_distance`] reads `v` across two and
        // carries the difference in each component.
        let stated = |w: Vec3<T>, (off, terms): (Vec3<T>, Vec3<T>), k: T| {
            let dot = T::difference_dot([w.x, w.y, w.z], [-off.x, -off.y, -off.z], [n.x, n.y, n.z]);
            let value = k * dot;
            // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
            Rounded {
                value,
                error: unit * value.abs() + k.abs() * compensated(dot, products(terms, n)),
            }
        };
        let zero = Vec3::new(T::zero(), T::zero(), T::zero());
        // The products that `v` is formed of, which it may cancel.
        let (x, y) = (self.axis, self.u);
        let pair = |p: T, q: T| p.abs() + q.abs();
        let formed = Vec3::new(
            pair(x.y * y.z, x.z * y.y),
            pair(x.z * y.x, x.x * y.z),
            pair(x.x * y.y, x.y * y.x),
        );
        let along_u = stated(self.u, (zero, self.u), a);
        let turned = |second| self.turn().back_rounded((along_u, second));
        let (sp, sq) = turned(stated(self.v, (zero, self.v), b));
        let (xp, xq) = turned(stated(self.v, (self.second_off(), formed), b));
        let off = |plain: T, (run, crossed): (Rounded<T>, Rounded<T>)| {
            let apart = (plain - run.value).abs().max((plain - crossed.value).abs());
            let error = run.error.max(crossed.error);
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            exact(plain).with_charge(apart + rounding_charge(apart) + error)
        };
        let d = self.at - o;
        let h = crate::frame::plane_offset(o, n, self.at);
        let (am, bm) = self.turn().magnitudes((a.abs(), b.abs()));
        let mut c = ConicPoly::zero(self.form());
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        c.c[0][0] = exact(h).with_charge(compensated(h, products(d, n)));
        c.c[1][0] = off(p, (sp, xp));
        c.c[0][1] = off(q, (sq, xq));
        let reach = n.norm();
        c.mag[0][0] = products(d, n);
        c.mag[1][0] = am * reach;
        c.mag[0][1] = bm * reach;
        c.degree = 1;
        c
    }

    /// **The squared distance from `o`, or from the axis through `o`
    /// along the unit `axis`**, `|⊥(P(θ) − o)|²` with `⊥` the identity or
    /// the part across `axis`: `|e + U′·κ + V′·σ|²`, `e = ⊥(S − o)`,
    /// `U′ = a·⊥u`, `V′ = b·⊥v`. Of degree two, its constant the stored
    /// point's own squared distance, so beside the stored point every
    /// reading holds at the arc's scale however far the centre lies.
    ///
    /// Each coefficient's bound is to first order. A coefficient that is
    /// itself of second order, or nothing but rounding, can pass its own by
    /// that order; a value read at a parameter carries its evaluation's
    /// charge too ([`ConicPoly::jet_at`]), which covers it.
    #[must_use]
    pub fn squared_distance(&self, o: Point3<T>, axis: Option<UnitVec3<T>>) -> ConicPoly<T> {
        use geom_core::running::{dot, exact_vec};
        type V3<X> = [Rounded<X>; 3];
        // Each coefficient in running arithmetic, the stored numbers, the
        // stored directions and `o` taken as exact, and the second direction
        // within what it is off ([`Self::second_off`]): its bound is its own
        // operations' rounding.
        let perp = |x: V3<T>| -> V3<T> {
            match axis {
                Some(w) => {
                    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                    let w = exact_vec(w.get());
                    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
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
        let scaled = |v: V3<T>, k: T| -> V3<T> {
            let p = perp(v);
            core::array::from_fn(|i| p[i] * exact(k))
        };
        // A direction's components, each within what it is off.
        let stored = |w: Vec3<T>, off: Vec3<T>| -> V3<T> {
            let parts = [(w.x, off.x), (w.y, off.y), (w.z, off.z)];
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            parts.map(|(w, off)| exact(w).with_charge(off.abs()))
        };
        let zero = Vec3::new(T::zero(), T::zero(), T::zero());
        let (up, vp) = (
            scaled(stored(self.u, zero), a),
            scaled(stored(self.v, self.second_off()), b),
        );
        // Turned to the polynomial's form ([`Self::turn`]), the stored
        // phase exact.
        let turned: [(Rounded<T>, Rounded<T>); 3] =
            core::array::from_fn(|i| self.turn().back_rounded((up[i], vp[i])));
        let (up, vp): (V3<T>, V3<T>) = (
            core::array::from_fn(|i| turned[i].0),
            core::array::from_fn(|i| turned[i].1),
        );
        let (am, bm) = self.turn().magnitudes((a.abs(), b.abs()));
        let dm = (self.at - o).norm();
        let two = T::from_f64(2.0);
        let mut c = ConicPoly::zero(self.form());
        let mut put = |i: usize, j: usize, value: Rounded<T>, mag: T| {
            c.c[i][j] = value;
            c.mag[i][j] = mag;
        };
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        put(0, 0, dot(e, e), dm.powi(2));
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        put(1, 0, dot(e, up).doubled(), two * dm * am);
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        put(0, 1, dot(e, vp).doubled(), two * dm * bm);
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        put(2, 0, dot(up, up), am.powi(2));
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        put(1, 1, dot(up, vp).doubled(), two * am * bm);
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        put(0, 2, dot(vp, vp), bm.powi(2));
        c.degree = 2;
        c
    }

    /// The point at `theta`, `S + (U·κ + V·σ)`: an ellipse's
    /// [`super::Conic::point_at`] bit for bit (a circle's groups its sum
    /// as `S + (u·cos + v·sin)·r`, the same point to its rounding).
    #[must_use]
    pub fn point_at(&self, theta: T) -> Point3<T> {
        self.at + self.past_stored(theta)
    }

    /// **The point at `theta` less `o`**, `(S − o) + (U·κ + V·σ)`: each
    /// term at its own size, so it rounds by the conic's reach from `o`
    /// however far both stand from the world's origin, where
    /// [`Self::point_at`] less `o` rounds by that distance.
    #[must_use]
    pub fn offset_at(&self, theta: T, o: Point3<T>) -> Vec3<T> {
        (self.at - o) + self.past_stored(theta)
    }

    /// `U·κ + V·σ` at `theta`, the point there less the stored one.
    fn past_stored(&self, theta: T) -> Vec3<T> {
        let (k, s) = match self.held {
            Held::Centre => kappa_sigma(self.held, theta),
            Held::Arc { phase } => super::offsets(theta, phase),
        };
        let (a, b) = self.semi;
        self.u * (a * k) + self.v * (b * s)
    }
}

/// A stored number or a constant entered exactly.
fn exact<T: Real>(x: T) -> Rounded<T> {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    Rounded::exact(x)
}

/// `(κ(θ), σ(θ))` for the placement `held`, as the evaluator forms them.
fn kappa_sigma<T: Real>(held: Held<T>, theta: T) -> (T, T) {
    match held {
        Held::Centre => {
            let (s, c) = theta.sin_cos();
            (c, s)
        }
        Held::Arc { phase } => anomaly_offsets(theta, phase),
    }
}

/// The jets `(κ, κ′, κ″, κ‴)` and `(σ, σ′, σ″, σ‴)` at `θ`, each sine
/// and cosine charged an ulp and the offsets their own rounding.
fn kappa_sigma_jets<T: Real>(held: Held<T>, theta: T) -> ([Rounded<T>; 4], [Rounded<T>; 4]) {
    let (s, c) = running_sin_cos(theta);
    let (k0, s0) = match held {
        Held::Centre => (c, s),
        Held::Arc { phase } => running_anomaly_offsets(theta, phase),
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

/// **The truncated product of two jets of order three** (Leibniz):
/// `[f, f′, f″, f‴]` times `[g, g′, g″, g‴]`, each term carried with its
/// bound. The one spelling of a jet's product, which
/// [`ConicPoly::jet_at`] and every reader composing jets at a point read.
#[must_use]
pub fn jet_product<T: Real>(f: [Rounded<T>; 4], g: [Rounded<T>; 4]) -> [Rounded<T>; 4] {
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

/// **The product of two trigonometric polynomials**, each by its
/// harmonics' coefficients `(cos, sin)` from the constant up, added into
/// `out`, zero to begin with. `cos a·cos b = ½(cos(a − b) + cos(a + b))` and its
/// three siblings give harmonics `k` and `m` the harmonics `k + m` and
/// `|k − m|`. A pair whose sum is past `out` is not read, so `out` holds
/// the whole product where it is as long as the factors together less one,
/// or where what is past it is zero.
///
/// The two products a harmonic takes from a pair are joined before they
/// enter its sum: on a curve that lies on a surface its form's harmonics
/// cancel, and joined they cancel at the pair's size and not the sum's.
pub fn trig_product<T: Real>(a: &[(T, T)], b: &[(T, T)], out: &mut [(T, T)]) {
    let half = T::from_f64(0.5);
    for (k, &(ck, sk)) in a.iter().enumerate() {
        for (m, &(cm, sm)) in b.iter().enumerate().take(out.len().saturating_sub(k)) {
            let (sum, diff) = (k + m, k.abs_diff(m));
            out[sum].0 = out[sum].0 + (ck * cm - sk * sm) * half;
            out[sum].1 = out[sum].1 + (sk * cm + ck * sm) * half;
            out[diff].0 = out[diff].0 + (ck * cm + sk * sm) * half;
            // sin(−d) = −sin d: the difference's sine turns with its order.
            let turned = (sk * cm - ck * sm) * half;
            match m.cmp(&k) {
                core::cmp::Ordering::Greater => out[diff].1 = out[diff].1 - turned,
                core::cmp::Ordering::Less => out[diff].1 = out[diff].1 + turned,
                core::cmp::Ordering::Equal => {}
            }
        }
    }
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

/// A polynomial in a record map: its own walk.
impl<T: Real> geom_core::scalar_map::MapScalar<T> for ConicPoly<T> {
    type At<U: Real> = ConicPoly<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> ConicPoly<W::To> {
        self.walk_by(walk)
    }
}

impl<T: Real> core::fmt::Debug for ConicPoly<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ConicPoly").finish_non_exhaustive()
    }
}

/// A polynomial along a conic, its coefficients carried with their
/// rounding: a form over it encloses the form's value along the conic in
/// that bound. Operands about two placements refuse
/// ([`ConicPoly::one_placement`]).
impl<T: Real> FormTerm<Rounded<T>> for ConicPoly<T> {
    fn plus(&self, other: &Self) -> Self {
        self.sum(other)
    }

    fn minus(&self, other: &Self) -> Self {
        self.difference(other)
    }

    fn times(&self, other: &Self) -> Self {
        self.product(other)
    }

    fn squared(&self) -> Self {
        self.square()
    }

    fn scaled(&self, c: Rounded<T>) -> Self {
        ConicPoly::times(*self, c)
    }
}

impl<T: Real> Constants<Rounded<T>> for ConicPoly<T> {
    fn raised(&self, c: Rounded<T>) -> Self {
        ConicPoly::plus(*self, c)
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

    /// **A test's fixture polynomial built at `U`**, every stored number
    /// through `lift` ([`Self::walk_by`]): test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, lift: &impl geom_core::lift::Lift<T, U>) -> ConicPoly<U> {
        self.walk_by(lift)
    }

    /// **This polynomial at another scalar** (its record map's walk):
    /// each stored coefficient, its bound and its magnitude through the
    /// sealed `lift`, the placement's phase with them, the degree kept.
    /// The image of a polynomial as it is stated, as a carrier's walk is.
    fn walk_by<U: Real>(&self, lift: &impl geom_core::lift::Lift<T, U>) -> ConicPoly<U> {
        let mut out = ConicPoly::zero(self.held.with_phase(|(c0, s0)| (lift.of(c0), lift.of(s0))));
        out.degree = self.degree;
        for (i, j) in monomials(self.degree) {
            out.c[i][j] = exact(lift.of(self.c[i][j].value));
            out.c[i][j].error = lift.of(self.c[i][j].error);
            out.mag[i][j] = lift.of(self.mag[i][j]);
        }
        out
    }

    /// **This polynomial plus the number `k`, entered exact**: a chart's
    /// translation.
    #[must_use]
    pub fn shifted(self, k: T) -> Self {
        self.plus(exact(k))
    }

    /// **This polynomial times the number `k`, entered exact**: a stored
    /// number, or a sign.
    #[must_use]
    pub fn scaled(self, k: T) -> Self {
        self.times(exact(k))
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
        self.one_placement(o);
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

    /// Refuses two polynomials read about different placements: the
    /// coefficients of `κ`, `σ` about a centre, and about anchors of two
    /// phases, are of different functions, so combining them is a
    /// reader's composition error. The phases are compared on their value
    /// channel ([`Real::without_tangent`]), where a value scalar compares
    /// bits ([`Real::same_value`]). A scalar whose value channel cannot say
    /// two values are one (the symbolic tier, a recording scalar) carries
    /// the phase its construction minted and no other: a phase is one of
    /// a conic's stored numbers, never a reading, so two polynomials at
    /// such a scalar differ in phase only by reading two conics, which the
    /// placement's kind cannot tell either. (A polynomial carries its
    /// placement, not its conic.)
    fn one_placement(&self, o: &Self) {
        let one = |x: T, y: T| {
            let (x, y) = (x.without_tangent(), y.without_tangent());
            !x.same_value(x) || x.same_value(y)
        };
        let same = match (self.held, o.held) {
            (Held::Centre, Held::Centre) => true,
            (Held::Arc { phase: p }, Held::Arc { phase: q }) => one(p.0, q.0) && one(p.1, q.1),
            _ => false,
        };
        assert!(
            same,
            "two polynomials along a conic about different placements"
        );
    }

    /// The termwise combination of two polynomials along one conic.
    fn combine(&self, o: &Self, f: impl Fn(Rounded<T>, Rounded<T>) -> Rounded<T>) -> Self {
        self.one_placement(o);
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
            kp[i] = jet_product(kp[i - 1], kj);
            sp[i] = jet_product(sp[i - 1], sj);
        }
        let mut f = [exact(T::zero()); 4];
        for (i, j) in monomials(self.degree) {
            let m = jet_product(kp[i], sp[j]);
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
        assert!(order <= 4, "a derivative of order {order} past the fourth");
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
        self.majorant(sups, [rs, rc, rs, rc])[order].min(self.derivative_bound(order))
    }

    /// **The size of the terms the coefficients were formed from**, over
    /// the whole turn: each coefficient's formation magnitude at its
    /// monomial's sup. A scale for a reader; no bound here reads it.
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
    /// Entries past `2n` are zero. [`Self::half_angle_rounded`]'s values.
    #[must_use]
    pub fn half_angle_about(&self, anchor: T) -> [T; 2 * MAX_DEGREE + 1] {
        self.half_angle_rounded(anchor).map(|a| a.value)
    }

    /// **[`Self::half_angle_about`] with a first-order bound on each
    /// coefficient**: its distance from the exact polynomial's at the
    /// exact `anchor`, the coefficients' bounds and every operation of
    /// the expansion, each sine and cosine charged an ulp.
    #[must_use]
    pub fn half_angle_rounded(&self, anchor: T) -> [Rounded<T>; 2 * MAX_DEGREE + 1] {
        type P<X> = [X; 2 * MAX_DEGREE + 1];
        let zero = exact(T::zero());
        let (sa, ca) = running_sin_cos(anchor);
        let (kc, ks) = match self.held {
            Held::Centre => (zero, zero),
            Held::Arc { phase } => (exact(phase.0), exact(phase.1)),
        };
        let (kj, sj) = kappa_sigma_jets(self.held, anchor);
        let mul = |f: P<Rounded<T>>, g: P<Rounded<T>>| -> P<Rounded<T>> {
            core::array::from_fn(|n| (0..=n).fold(zero, |acc, k| acc + f[k] * g[n - k]))
        };
        let poly = |x: [Rounded<T>; 3]| -> P<Rounded<T>> {
            core::array::from_fn(|n| if n < 3 { x[n] } else { zero })
        };
        let kt = poly([kj[0], zero - sa.doubled(), zero - (ca + kc)]);
        let st = poly([sj[0], ca.doubled(), zero - (sa + ks)]);
        let one = exact(T::one());
        let lift = poly([one, zero, one]);
        let unit = poly([one, zero, zero]);
        let d = usize::from(self.degree);
        let pow = |base: P<Rounded<T>>, e: usize| (0..e).fold(unit, |acc, _| mul(acc, base));
        monomials(self.degree).fold([zero; 2 * MAX_DEGREE + 1], |acc, (i, j)| {
            let term = mul(mul(pow(kt, i), pow(st, j)), pow(lift, d - i - j));
            core::array::from_fn(|n| acc[n] + self.c[i][j] * term[n])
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

    /// **The whole-turn meter of `F`'s rounding**: the coefficients'
    /// bounds at their monomials' sups (each carries its own formation),
    /// and a short chain's rounding charged against the coefficients'
    /// values at those sups. A meter and the whole-turn readings' slack
    /// ([`Self::range_over_turn`], [`Self::derivative_bound`]), not a
    /// cover of a reading at a point: the bound [`Self::jet_at`] or
    /// [`Self::half_angle_rounded`] carries is its own chain's, and can
    /// stand past this one.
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
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        errors + rounding_charge(values)
    }

    /// **The polynomial's harmonics**: `F = Σₖ cos[k]·cos kθ + sin[k]·sin kθ`,
    /// expanded from `(κ, σ)` in the reals with `κ = cos θ − k_c`,
    /// `σ = sin θ − k_s`. A whole-turn statement: about an anchor its
    /// constant gathers terms of the semi-axes' size, so it is read only
    /// for bounds over the turn, each charged [`Self::noise`].
    fn harmonics(&self) -> [(T, T); MAX_DEGREE + 1] {
        type H<X> = [(X, X); MAX_DEGREE + 1];
        let (kc, ks) = match self.held {
            Held::Centre => (T::zero(), T::zero()),
            Held::Arc { phase } => phase,
        };
        let z = T::zero();
        let none: H<T> = [(z, z); MAX_DEGREE + 1];
        let product = |a: &[(T, T)], b: &[(T, T)]| {
            let mut out = none;
            trig_product(a, b, &mut out);
            out
        };
        let mut one = none;
        one[0].0 = T::one();
        let kappa = [(z - kc, z), (T::one(), z)];
        let sigma = [(z - ks, z), (z, T::one())];
        let d = usize::from(self.degree);
        let mut kp = [one; MAX_DEGREE + 1];
        let mut sp = [one; MAX_DEGREE + 1];
        for i in 1..=d {
            kp[i] = product(&kp[i - 1], &kappa);
            sp[i] = product(&sp[i - 1], &sigma);
        }
        monomials(self.degree).fold(none, |mut sum, (i, j)| {
            let c = self.c[i][j].value;
            for ((cos, sin), (mc, ms)) in sum.iter_mut().zip(product(&kp[i], &sp[j])) {
                *cos = *cos + c * mc;
                *sin = *sin + c * ms;
            }
            sum
        })
    }

    /// The harmonics' amplitudes `Aₖ = |(cos[k], sin[k])|`, `k ≥ 1`, and
    /// the constant.
    pub(super) fn amplitudes(&self) -> (T, [T; MAX_DEGREE + 1]) {
        let harmonics = self.harmonics();
        let amp = core::array::from_fn(|k| {
            if k == 0 {
                T::zero()
            } else {
                (harmonics[k].0.powi(2) + harmonics[k].1.powi(2)).sqrt()
            }
        });
        (harmonics[0].0, amp)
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
        assert!(n <= 4, "a derivative of order {n} past the fourth");
        let (c0, amp) = self.amplitudes();
        let order = i32::try_from(n).unwrap_or(4);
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
    /// second harmonic**: `F = F₁ + A·cos 2θ + (B/2)·sin 2θ`,
    /// `A = (c₂₀ − c₀₂)/2`, `B = c₁₁`, with `F₁` of degree one about the
    /// same stored point. With `κ = cos θ − k_c`, `σ = sin θ − k_s` (`k`
    /// zero about a centre, the phase about an anchor), the quadratic
    /// part's first degree is exactly
    /// `κ·(−2k_c·c₂₀ − k_s·c₁₁) + σ·(−2k_s·c₀₂ − k_c·c₁₁)` and its constant
    /// `−A·(k_c² − k_s²) − c₁₁·k_c·k_s + ((c₂₀ + c₀₂)/2)·(1 − |k|²)`, at any
    /// phase, formed from small terms (the stored point's own constant
    /// is never summed with the semi-axes' squares; it carries `A`'s
    /// rounding, which on a frame not square to the bit is the semi-axes'
    /// squares' formation, `u·a²`), so the remainder is the second
    /// harmonic alone. Returned with that harmonic's amplitude `|(A, B/2)|` and a
    /// bound on the exact remainder's `|·|` over the turn: the amplitude
    /// with the bounds of `c₂₀ − c₀₂` and `c₁₁` and its own rounding. The
    /// fold's rounding is in `F₁`'s coefficients' bounds.
    #[must_use]
    pub fn split_second(&self) -> (Self, T, T) {
        assert!(
            self.degree <= 2,
            "a second harmonic split off a polynomial of degree {}",
            self.degree
        );
        let two = T::from_f64(2.0);
        let c = |i: usize, j: usize| self.c[i][j];
        let (k_c, k_s) = match self.held {
            Held::Centre => (T::zero(), T::zero()),
            Held::Arc { phase } => phase,
        };
        let (kc, ks) = (exact(k_c), exact(k_s));
        let m = (c(2, 0) + c(0, 2)).div_exact(two);
        let mut first = Self::zero(self.held);
        first.degree = 1;
        // The constant from small terms only, `c₀₀` never summed with
        // `m`: `m − c₂₀k_c² − c₀₂k_s² = −A·(k_c² − k_s²) + m·(1 − |k|²)`,
        // whose last term is exactly zero at a unit phase.
        let a = (c(2, 0) - c(0, 2)).div_exact(two);
        let defect = exact(T::one()) - kc.square() - ks.square();
        first.c[0][0] =
            c(0, 0) - a * (kc.square() - ks.square()) - c(1, 1) * (kc * ks) + m * defect;
        first.c[1][0] = c(1, 0) - (c(2, 0) * kc).doubled() - c(1, 1) * ks;
        first.c[0][1] = c(0, 1) - (c(0, 2) * ks).doubled() - c(1, 1) * kc;
        let mag = |i: usize, j: usize| self.mag[i][j];
        let (ac, as_) = (k_c.abs(), k_s.abs());
        first.mag[0][0] = mag(0, 0)
            + (mag(2, 0) + mag(0, 2)) / two
            + mag(2, 0) * ac.powi(2)
            + mag(0, 2) * as_.powi(2)
            + mag(1, 1) * ac * as_;
        first.mag[1][0] = mag(1, 0) + two * mag(2, 0) * ac + mag(1, 1) * as_;
        first.mag[0][1] = mag(0, 1) + two * mag(0, 2) * as_ + mag(1, 1) * ac;
        let amp = (c(2, 0) - c(0, 2))
            .div_exact(two)
            .hypot(c(1, 1).div_exact(two));
        let rest = amp.magnitude();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let rest = rest + T::from_f64(geom_core::UNIT_ROUNDOFF) * rest;
        (first, amp.value, rest)
    }

    /// The first-degree coefficients `(c₀, p, q)` ([`Self::first_rounded`]'s
    /// values).
    pub(super) fn first(&self) -> (T, T, T) {
        let [h, p, q] = self.first_rounded();
        (h.value, p.value, q.value)
    }

    /// **The first-degree coefficients `[c₀, p, q]` with their bounds**:
    /// the one door every first-degree reading reads them through, which
    /// refuses a polynomial past degree one, whose further terms such a
    /// reading would drop.
    fn first_rounded(&self) -> [Rounded<T>; 3] {
        assert!(
            self.degree <= 1,
            "a first-degree reading of a polynomial of degree {}",
            self.degree
        );
        [self.c[0][0], self.c[1][0], self.c[0][1]]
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

    /// **The first degree's constant restated about the centre**: about
    /// the centre `h` itself, the stored centre's height as formed; about
    /// an anchor `h − p·cos θ₀ − q·sin θ₀`, derived and so rounded at the
    /// semi-axes' scale. A datum of the whole conic for a reporter or a
    /// mint, never a decision's.
    #[must_use]
    pub fn centre_constant(&self) -> T {
        let (h, p, q) = self.first();
        match self.held {
            Held::Centre => h,
            Held::Arc { phase: (kc, ks) } => h - (p * kc + q * ks),
        }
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

    /// **[`Self::extremes`] with a first-order bound on each**: the
    /// bounds of the three coefficients they are read from (the pair's at
    /// the offsets' sups over the turn), and the reading's own rounding,
    /// in running arithmetic: about a centre the swing's and the sum's,
    /// about an anchor [`offset_crests`]' own operations, the distance of
    /// the phase from unit (its crest form holds exactly of a unit phase)
    /// and the sum's.
    #[must_use]
    pub fn extremes_rounded(&self) -> (Rounded<T>, Rounded<T>) {
        self.extremes_at(turn_sups(self.held))
    }

    /// [`Self::extremes_rounded`] with the coefficients' bounds read where
    /// `|κ| ≤ ks` and `|σ| ≤ ss`: a crest the caller knows lies there.
    fn extremes_at(&self, (ks, ss): (T, T)) -> (Rounded<T>, Rounded<T>) {
        let [h, p, q] = self.first_rounded();
        let inputs = h.error + p.error * ks + q.error * ss;
        let (h, pv, qv) = (exact(h.value), p.value, q.value);
        let (lo, hi) = match self.held {
            Held::Centre => {
                let swing = exact(pv).hypot(exact(qv));
                (h - swing, h + swing)
            }
            Held::Arc { phase: (c0, s0) } => {
                let (trough, crest) = offset_crests_rounded(pv, qv, (c0, s0));
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                let unit = Rounded::exact(T::one()) - exact(c0).square() - exact(s0).square();
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                let off = |x: Rounded<T>| x.with_charge(self.swing() * unit.magnitude());
                (h + off(trough), h + off(crest))
            }
        };
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        (lo.with_charge(inputs), hi.with_charge(inputs))
    }

    /// **[`Self::extent`] with a first-order bound on each end**, read
    /// over `window`: the coefficients' bounds at `κ`'s and `σ`'s sups
    /// over the window, not the turn, so a window beside the stored point
    /// carries its own small offsets' rounding; an end's own reading
    /// (the jet's bound there, and [`Self::at`]'s distance from it); a
    /// crest or trough inside it read where it stands.
    ///
    /// Short of half a turn the window holds at most one crest or trough,
    /// and holds it where the slope ([`Self::slope`], which no position
    /// enters) runs from one sign to the other across it; a sign misread
    /// at an end is a crest at that end, where the end reads it. Wider,
    /// the window's own test decides ([`ArcWindow::at_crest`]),
    /// which cancels to a few ulps of the swing, and is charged what a
    /// misjudged one costs, an end read for a crest: a short chain's
    /// charge of the swing.
    ///
    /// The trough and the crest are each read at their parameter: the
    /// direction `(−p, −q)` or `(p, q)` (the crest about either placement,
    /// the placement moving only the constant) turned back by the
    /// window's middle, read through [`Azimuth::about`], and turned
    /// forward. That copy is the one within half a turn of the middle,
    /// and an extreme a window short of half a turn holds lies within a
    /// quarter turn of it, clear of the read's cut. The height there is
    /// read through [`Self::at`], so about an anchor its operands are the
    /// evaluator's offsets there, not the whole swing. Its bound is the
    /// jet's at that parameter ([`Self::jet_at`]) and [`Self::at`]'s
    /// distance from it, plus the parameter's own error at second order:
    /// the slope vanishes at an extreme, so `δθ` off it moves the height
    /// by at most `swing·(1 − cos δθ) ≤ swing·δθ²/2`. `δθ` is read
    /// off the slope there ([`Self::jet_at`]'s, with its bound), which
    /// within a quarter turn of the extreme is `swing·sin δθ`, at least
    /// `2·swing·|δθ|/π`. The coefficients' bounds hold the parameter
    /// within that quarter turn while they stay within half the swing.
    /// Past that, `δθ` is any half turn. With no swing, the middle stands
    /// in for the parameter.
    #[must_use]
    pub fn extent_rounded(&self, window: &ArcWindow<T>) -> (Rounded<T>, Rounded<T>) {
        let (ta, tb) = window.span();
        let (t0, t1) = (ta.min(tb), ta.max(tb));
        // A reading at `t`, charged `beyond` past its own.
        let read = |t: T, beyond: T| {
            let (v, j) = (self.at(t), self.jet_at(t)[0]);
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            exact(v).with_charge(j.error + (v - j.value).abs() + beyond)
        };
        let (r0, r1) = (read(t0, T::zero()), read(t1, T::zero()));
        let (s0, s1) = (self.slope(t0), self.slope(t1));
        let [_, p, q] = self.first_rounded();
        let swing = self.swing();
        let middle = crate::mid_param(t0, t1);
        let (cm, sm) = (middle.cos(), middle.sin());
        let extreme = |(y, x): (T, T)| {
            let (along, across) = (x * cm + y * sm, y * cm - x * sm);
            let theta = middle + Azimuth::of(across, along).about(Quarter(0));
            let theta = Real::select_le_zero(swing, middle, theta);
            // How far the extreme lies: within half a turn of it the slope
            // is `swing·sin δθ` and `|sin δθ| ≥ 2|δθ|/π` short of a quarter
            // turn, which the coefficients' bounds hold it to while they
            // stay within half the swing; past that, any half turn.
            let tiny = swing.max(T::from_f64(f64::MIN_POSITIVE));
            let slope = self.jet_at(theta)[1];
            let near = T::pi() * T::from_f64(0.5) * (slope.value.abs() + slope.error) / tiny;
            let loose = (p.error + q.error) / tiny - T::from_f64(0.5);
            let off = Real::select_le_zero(loose, near, T::pi()).min(T::pi());
            read(theta, swing * off.powi(2) * T::from_f64(0.5))
        };
        let zero = T::zero();
        let trough = extreme((zero - q.value, zero - p.value));
        let crest = extreme((q.value, p.value));
        let wider = r0.error.max(r1.error);
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let ends = (
            exact(r0.value.min(r1.value)).with_charge(wider),
            exact(r0.value.max(r1.value)).with_charge(wider),
        );
        // Rising into a fall holds the crest; falling into a rise, the trough.
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let hi = Rounded::select_le_zero((T::zero() - s0).max(s1), crest, ends.1);
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let lo = Rounded::select_le_zero(s0.max(T::zero() - s1), trough, ends.0);
        let (wide_lo, wide_hi) = self.extent(window);
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let all = wider.max(crest.error).max(trough.error) + rounding_charge(self.swing());
        let wide = (t1 - t0) - T::pi();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        (
            Rounded::select_le_zero(wide, lo, exact(wide_lo).with_charge(all)),
            Rounded::select_le_zero(wide, hi, exact(wide_hi).with_charge(all)),
        )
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

    /// **[`Self::extent`] with the extremes as the caller read them**: `(lo, hi)`
    /// over the whole conic, the one nearer zero read to its own digits (through
    /// [`super::Conic::belly_along`]). A crest or trough inside the window is that
    /// reading, and an end is [`Self::at`]'s.
    #[must_use]
    pub fn extent_from(&self, window: &ArcWindow<T>, (lo, hi): (T, T)) -> (T, T) {
        let (p, q) = self.pair();
        let (t0, t1) = window.span();
        let (first, last) = (self.at(t0), self.at(t1));
        let (end_lo, end_hi) = (first.min(last), first.max(last));
        (
            end_lo.min(window.at_crest(-p, -q, lo, end_lo)),
            end_hi.max(window.at_crest(p, q, hi, end_hi)),
        )
    }
}

impl<T: Decide> ConicPoly<T> {
    /// The angle of the height's crest, in the angle window
    /// ([`Azimuth::principal_as`]).
    #[must_use]
    pub fn crest(&self) -> T {
        let (_, p, q) = self.first();
        Azimuth::of(q, p).principal_as(ConicRead::HarmonicCrest, geom_core::Band::least())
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

/// [`offset_crests`] in running arithmetic, `p` and `q` and the phase
/// exact: each value its own bit for bit, each bound its operations'.
fn offset_crests_rounded<T: Real>(p: T, q: T, (c0, s0): (T, T)) -> (Rounded<T>, Rounded<T>) {
    let (p, q, c0, s0) = (exact(p), exact(q), exact(c0), exact(s0));
    let amp = p.hypot(q);
    let k = p * c0 + q * s0;
    let cross = p * s0 - q * c0;
    let over = |k: Rounded<T>| {
        let sum = amp + k;
        let den = sum.value.max(T::from_f64(f64::MIN_POSITIVE));
        let num = cross.square();
        let ratio = num.value / den;
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let ratio = Rounded {
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            value: ratio,
            error: (num.error + ratio.abs() * sum.error) / den
                + T::from_f64(geom_core::UNIT_ROUNDOFF) * ratio.abs(),
        };
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let pick = Rounded::select_le_zero(k.value, amp - k, ratio);
        let cap = amp + k.abs();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        Rounded {
            value: pick.value.min(cap.value),
            error: pick.error.max(cap.error),
        }
    };
    (-over(-k), over(k))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp, clippy::panic)]
#[path = "polynomial_rows.rs"]
mod polynomial_rows;
