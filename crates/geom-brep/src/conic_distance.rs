//! **A conic's distance from a torus, a sphere or a wall**, read at the
//! conic's point, with the rates that bound its fourth derivative over a
//! cell of the conic's parameter: what the certified subdivision walks
//! along a circle or an ellipse against those surfaces
//! ([`crate::half_angle::Local`]).
//!
//! # The function
//!
//! With `q(θ) = C(θ) − o` the conic's offset from the surface's anchor
//! `o`, `X = ⊥q` its part off the axis (`⊥` the identity on a sphere),
//! `ρ = |X|` and `z = q·â` its height along the axis:
//!
//! - torus `(o, â, R, r)`: `δ = hypot(ρ − R, z) − r`, `g = hypot(ρ − R, z)`
//!   the distance from the core circle;
//! - sphere `(o, r)` and wall `(o, â, r)`: `δ = ρ − r`.
//!
//! `δ` is the signed distance from the surface in metres, so a sign, a
//! root's place and a clear margin are read off it directly.
//!
//! # The jet at a point
//!
//! `q`, `q′ = C′`, `q″ = C″` and `q‴ = −C′` are the conic's own readings
//! at `θ`. `P = X·X` has `P′ = 2X·X′`, `P″ = 2(X′·X′ + X·X″)` and
//! `P‴ = 2(3X′·X″ + X·X‴)`, and `ρ² = P` gives `ρρ′ = X·X′`,
//! `ρρ″ = X′·X′ + X·X″ − ρ′²`, `ρρ‴ = 3X′·X″ + X·X‴ − 3ρ′ρ″`. On a torus
//! `g² = (ρ − R)² + z²` gives `g′`, `g″`, `g‴` the same way from
//! `y = (ρ − R, z)` and its derivatives. Each is a short chain on the
//! point's offset and the conic's derivatives, divided by `ρ` or `g`.
//!
//! # The fourth derivative over a cell
//!
//! The rates come from the amplitudes of two simple forms along the conic.
//! `X = e + α cos θ + β sin θ` (`e = ⊥(C₀ − o)`, read off the point at
//! `θ = 0` as `⊥(C(0) − o − a·û)`; `α = ⊥(a·û)`,
//! `β = ⊥(b·v̂)`), so `P` is a trigonometric polynomial of degree two with
//! first-harmonic amplitude `A₁ = 2·|(e·α, e·β)|` and second
//! `A₂ = |((|α| − |β|)(|α| + |β|)/2, α·β)|`, and `z` is a first harmonic
//! of amplitude `Z = |(â·a·û, â·b·v̂)|`. So `|P⁽ᵏ⁾| ≤ Pₖ = A₁ + 2ᵏA₂` and
//! `|z⁽ᵏ⁾| ≤ Z` everywhere. Over a cell where `ρ ≥ ρ̲ > 0`, Faà di Bruno
//! on `ρ = P^{1/2}` (its derivatives `½, −¼, ⅜, −15/16` times
//! `ρ^{1−2m}`) bounds
//!
//! - `ρ₁ = P₁/2ρ̲`,
//! - `ρ₂ = P₂/2ρ̲ + P₁²/4ρ̲³`,
//! - `ρ₃ = P₃/2ρ̲ + 3P₁P₂/4ρ̲³ + 3P₁³/8ρ̲⁵`,
//! - `ρ₄ = P₄/2ρ̲ + (4P₁P₃ + 3P₂²)/4ρ̲³ + 9P₁²P₂/4ρ̲⁵ + 15P₁⁴/16ρ̲⁷`.
//!
//! Each is also bounded through `ρ = |X|` itself: `X⁽ᵏ⁾` is `±X′` or
//! `∓(X − e)` for `k ≥ 1`, at most `σ`, the root of the larger eigenvalue
//! of the Gram matrix of `α` and `β`, `(|α|² + |β|²)/2 + A₂`; and a
//! length's `k`-th derivative, a symmetric form, is bounded by
//! `1, 1/ρ, (2/√3)/ρ², 3/ρ³` (`k = 1..4`: the largest of its values on
//! one direction, `|∂ₜᵏ|y + t·h||` at angle `φ` to `y`, `sin²φ/ρ`,
//! `3 sin²φ |cos φ|/ρ²`, `3 sin²φ |5 sin²φ − 4|/ρ³`, a symmetric form's
//! norm being its largest value on one direction). So `ρ₁ ≤ σ`,
//! `ρ₂ ≤ σ + σ²/ρ̲`, `ρ₃ ≤ σ + 3σ²/ρ̲ + (2/√3)σ³/ρ̲²` and
//! `ρ₄ ≤ σ + 7σ²/ρ̲ + 6(2/√3)σ³/ρ̲² + 3σ⁴/ρ̲³`, and each rate is the lesser
//! of its two bounds: the amplitudes' is the small one where the conic
//! hugs a surface of revolution (a carrier along a tube), the length's
//! where the conic is large against its distance from the axis.
//!
//! On a sphere or a wall `δ⁗ = ρ⁗`, bounded by `ρ₄`. On a torus
//! `δ = g(w) − r` with `w = (ρ, z)` the conic's image in the half-plane
//! through the axis and `g` the distance from the core point `(R, 0)`,
//! a length, its derivatives bounded as above. With
//! `Wₖ = |(ρₖ, Z)|` bounding `|w⁽ᵏ⁾|` and `g̲` the least `g` over the cell,
//! Faà di Bruno gives
//!
//! `|δ⁗| ≤ W₄ + (4W₁W₃ + 3W₂²)/g̲ + 6·(2/√3)·W₁²W₂/g̲² + 3W₁⁴/g̲³`.
//!
//! `W₁` is also at most the conic's top speed, since the half-plane image
//! moves no faster than the point. The cell's least `ρ` is the larger of
//! `ρ(m) − σ·w` and `√(P(m) − P₁·w)`, and its least `g` is
//! `g(m) − W₁·w` (`m` its middle, `w` its half-width).
//!
//! A cell whose least `ρ` (or, on a torus, `g`) is not definitely
//! positive may reach the axis, the sphere's centre or the core circle,
//! where `δ` is not smooth: it has no fourth-derivative bound, and is
//! decided on its value alone, `|δ|` moving at most the conic's top speed
//! per radian (`δ` is 1-Lipschitz in space).
//!
//! `δ`'s zero set along the conic is the surface's implicit's, a
//! trigonometric polynomial of degree two (a quadric, or a circle against
//! a torus) or four (an ellipse against a torus): the degree a door
//! hands the walk with it bounds the roots round the turn.

use crate::half_angle::{
    Fourth, Local, ReadPast, RootSlack, SubdivisionFrame, SubdivisionRows, Terms,
    certified_subdivision_past,
};
use crate::roots::RootRefusal;
use geom::Conic;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Rounded, Sign, UnitVec3, Vec3};

/// The row a cell's least distance from the spine (the axis, the centre,
/// the core circle) is decided positive under, so that its fourth
/// derivative is bounded there (module docs).
const OFF_SPINE: &str = "conic_distance_off_spine";

std::thread_local! {
    /// Probe only: the cells `fourth` read, as strings.
    pub static TRACE: core::cell::RefCell<Vec<Vec<String>>> = const { core::cell::RefCell::new(Vec::new()) };
}

/// Probe only: the largest `|δ⁗|` sampled (65 points) over `[m − w, m + w]`
/// by a double-double Taylor series.
#[cfg(feature = "test-support")]
pub fn true_fourth(conic: &dyn Conic<f64>, surface: Surface<f64>, m: f64, w: f64) -> f64 {
    use crate::curve_face::conic_oracle::exact::Dd;
    #[derive(Clone, Copy)]
    struct S([Dd; 5]);
    impl S {
        fn c(x: f64) -> Self { let mut s = [Dd::of(0.0); 5]; s[0] = Dd::of(x); Self(s) }
        fn add(self, o: Self) -> Self { Self(core::array::from_fn(|k| self.0[k].add(o.0[k]))) }
        fn sub(self, o: Self) -> Self { Self(core::array::from_fn(|k| self.0[k].sub(o.0[k]))) }
        fn mul(self, o: Self) -> Self { Self(core::array::from_fn(|k| (0..=k).fold(Dd::of(0.0), |a, j| a.add(self.0[j].mul(o.0[k - j]))))) }
        fn sqrt(self) -> Self {
            let mut s = [Dd::of(0.0); 5]; s[0] = self.0[0].sqrt(); let t = s[0].add(s[0]);
            for k in 1..5 { let c = (1..k).fold(Dd::of(0.0), |a, j| a.add(s[j].mul(s[k - j]))); s[k] = self.0[k].sub(c).div(t); }
            Self(s)
        }
    }
    let dot = |a: [S; 3], b: [S; 3]| a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]));
    let (a, b) = conic.semi_axis_vectors();
    let o = surface.anchor();
    let c = conic.point_at(0.0) - o - a;
    (0..=64).map(|i| {
        let th = m - w + 2.0 * w * f64::from(i) / 64.0;
        let (sn, k) = geom_core::Real::sin_cos(th);
        let even = [1.0, 0.0, -0.5, 0.0, 1.0 / 24.0];
        let odd = [0.0, 1.0, 0.0, -1.0 / 6.0, 0.0];
        let cs = S(core::array::from_fn(|j| Dd::of(k * even[j] - sn * odd[j])));
        let sns = S(core::array::from_fn(|j| Dd::of(sn * even[j] + k * odd[j])));
        let q: [S; 3] = core::array::from_fn(|j| S::c(c.to_array()[j]).add(cs.mul(S::c(a.to_array()[j]))).add(sns.mul(S::c(b.to_array()[j]))));
        let Surface::Torus(l, big, r) = surface else { return 0.0 };
        let ax = l.dir.get().to_array().map(S::c);
        let z = dot(q, ax);
        let x: [S; 3] = core::array::from_fn(|j| q[j].sub(z.mul(ax[j])));
        let rho = dot(x, x).sqrt();
        let y = rho.sub(S::c(big));
        let d = y.mul(y).add(z.mul(z)).sqrt().sub(S::c(r));
        (d.0[4].to_f64() * 24.0).abs()
    }).fold(0.0, f64::max)
}

std::thread_local! {
    /// Probe: per placed root, the check's margin ratio; and the count of
    /// roots the check sent to the window that the plain arm would place.
    pub static DD_STATS: core::cell::RefCell<(Vec<f64>, u32)> = const { core::cell::RefCell::new((Vec::new(), 0)) };
}

/// Probe: LD's double-double arm at root ± ε/2 of arc, with the F check
/// (CDW_DDF: each |δ| past 16·u²·box) or the P check (CDW_DDP: a pose at
/// the rounding reach over u, slope in double-double).
fn dd_arm<T: Decide>(d: &ConicDistance<'_, T>, theta: T, eps: T, reach: T, big: T) -> bool {
    let f = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
    let speed = d.conic.derivative_at(theta).norm();
    let h = eps / (T::from_f64(2.0) * speed);
    let (a, b) = (d.dd_delta(theta - h), d.dd_delta(theta + h));
    let sg = |x: T| decide("probe_dd_side", Margin::sign_of(x), Band::enclosure_sign());
    let plain = matches!((sg(a), sg(b)), (Ok(Sign::Positive), Ok(Sign::Negative)) | (Ok(Sign::Negative), Ok(Sign::Positive)));
    if !plain {
        return false;
    }
    let floor_dd = geom_core::tolerance::ADMISSION_FLOOR * geom_core::UNIT_ROUNDOFF;
    let check = if std::env::var("CDW_DDF").is_ok() {
        let m = f(a).abs().min(f(b).abs()) / floor_dd;
        Some(m)
    } else if std::env::var("CDW_DDP").is_ok() {
        let (_, slope) = d.dd_delta_slope(theta);
        let reach_dd = f(reach) / geom_core::UNIT_ROUNDOFF;
        #[allow(clippy::disallowed_methods)]
        let lever = f((d.conic.center() - d.surface.anchor()).norm() + d.conic.speed_hi() + big);
        let margin = reach_dd * f(slope).abs() / f(speed) - lever;
        Some(margin / lever + 1.0)
    } else {
        None
    };
    match check {
        None => true,
        Some(m) if m > 1.0 => {
            DD_STATS.with(|s| s.borrow_mut().0.push(m));
            true
        }
        Some(_) => {
            DD_STATS.with(|s| s.borrow_mut().1 += 1);
            false
        }
    }
}

/// Probe (W2): the narrowest bracket about `theta` whose two ends read
/// definite, opposite signs of δ at `Interval`, doubling from ε/2 of arc.
fn w2_window<T: Decide>(d: &ConicDistance<'_, T>, theta: T, eps: T) -> Option<(T, T)> {
    let f = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
    let speed = f(d.conic.derivative_at(theta).norm());
    let th = f(theta);
    let mut h = f(eps) / (2.0 * speed);
    for _ in 0..80 {
        let (a, b) = (d.interval_delta(th - h), d.interval_delta(th + h));
        if (a.0 > 0.0 && b.1 < 0.0) || (a.1 < 0.0 && b.0 > 0.0) {
            return Some((theta - T::from_f64(h), theta + T::from_f64(h)));
        }
        h *= 2.0;
        if h > 1.0 { return None; }
    }
    None
}

/// Probe (W2d): as `w2_window`, the ends read in double-double, a sign
/// "definite" where the rounded double-double value is nonzero.
fn w2d_window<T: Decide>(d: &ConicDistance<'_, T>, theta: T, eps: T) -> Option<(T, T)> {
    let speed = d.conic.derivative_at(theta).norm();
    let mut h = eps / (T::from_f64(2.0) * speed);
    let sg = |x: T| decide("probe_dd_side", Margin::sign_of(x), Band::enclosure_sign());
    for _ in 0..80 {
        let (a, b) = (d.dd_delta(theta - h), d.dd_delta(theta + h));
        if matches!((sg(a), sg(b)), (Ok(Sign::Positive), Ok(Sign::Negative)) | (Ok(Sign::Negative), Ok(Sign::Positive))) {
            return Some((theta - h, theta + h));
        }
        h = h * T::from_f64(2.0);
        if matches!(sg(h - T::one()), Ok(Sign::Positive)) { return None; }
    }
    None
}

/// Probe: sine and cosine of an f64 angle in double-double.
#[cfg(feature = "test-support")]
fn dd_sin_cos(th: f64) -> (crate::curve_face::conic_oracle::exact::Dd, crate::curve_face::conic_oracle::exact::Dd) {
    use crate::curve_face::conic_oracle::exact::Dd;
    let zero = Dd::of(0.0);
    let pi8 = Dd::of(0.392_699_081_698_724_14).add(Dd::of(1.530_808_498_934_191_5e-17));
    let k = (th / 0.392_699_081_698_724_14).round();
    let t = Dd::of(th).sub(Dd::of(k).mul(pi8));
    let t2 = t.mul(t);
    let (mut sn, mut cs) = (t, Dd::of(1.0));
    let (mut term_s, mut term_c) = (t, Dd::of(1.0));
    for n in 1..12 {
        let n = n as f64;
        term_s = zero.sub(term_s.mul(t2).div(Dd::of((2.0 * n) * (2.0 * n + 1.0))));
        term_c = zero.sub(term_c.mul(t2).div(Dd::of((2.0 * n - 1.0) * (2.0 * n))));
        sn = sn.add(term_s);
        cs = cs.add(term_c);
    }
    let half = Dd::of(0.5);
    let r2 = Dd::of(2.0).sqrt();
    let c1 = Dd::of(2.0).add(r2).sqrt().mul(half);
    let s1 = Dd::of(2.0).sub(r2).sqrt().mul(half);
    let c2 = r2.mul(half);
    let j = (k as i64).rem_euclid(16) as usize;
    let (c, s) = match j % 4 { 0 => (Dd::of(1.0), zero), 1 => (c1, s1), 2 => (c2, c2), _ => (s1, c1) };
    let (ck, sk) = match j / 4 { 0 => (c, s), 1 => (zero.sub(s), c), 2 => (zero.sub(c), zero.sub(s)), _ => (s, zero.sub(c)) };
    (sk.mul(cs).add(ck.mul(sn)), ck.mul(cs).sub(sk.mul(sn)))
}

/// `2/√3`, the third derivative's bound on a length (module docs).
const NORM_THIRD: f64 = 1.154_700_538_379_251_6;

/// The surface a [`ConicDistance`] is read against.
#[derive(Clone, Copy, Debug)]
pub enum Surface<T: geom_core::Real> {
    /// A sphere: its centre and radius.
    Sphere(Point3<T>, T),
    /// A cylinder's wall: its axis and radius.
    Wall(geom::Line<T>, T),
    /// A torus: its axis (through its centre), major and minor radius.
    Torus(geom::Line<T>, T, T),
}

impl<T: geom_core::Real> Surface<T> {
    /// The anchor offsets are read from.
    fn anchor(&self) -> Point3<T> {
        match *self {
            Self::Sphere(o, _) => o,
            Self::Wall(l, _) | Self::Torus(l, _, _) => l.origin,
        }
    }

    /// The axis, where the surface has one.
    fn axis(&self) -> Option<UnitVec3<T>> {
        match *self {
            Self::Sphere(..) => None,
            Self::Wall(l, _) | Self::Torus(l, _, _) => Some(l.dir),
        }
    }
}

/// **A conic's distance from a surface**, its jet at a parameter and its
/// fourth-derivative bound over a cell (module docs).
pub struct ConicDistance<'a, T: geom_core::Real> {
    conic: &'a dyn Conic<T>,
    surface: Surface<T>,
    /// `P`'s first and second harmonics' amplitudes.
    a1: T,
    a2: T,
    /// `z`'s amplitude (zero off a torus).
    z1: T,
    /// A bound on `|X⁽ᵏ⁾|`, `k ≥ 1`: the speed of the point's part off
    /// the axis.
    sigma: T,
    s1: T,
    s2: T,
    f4: T,
    famp: [T; 5],
    /// Probe: read the point about the surface's anchor (CDW_LOCALREAD).
    pub local_read: bool,
    /// Probe: the cofactor's ceiling from its middle value (CDW_CEILMID).
    pub ceil_mid: bool,
    /// Probe: the centre read off the stored point (CDW_ANCHORED).
    pub anchored: bool,
}

impl<'a, T: Decide> ConicDistance<'a, T> {
    /// `conic`'s distance from `surface`, with its amplitudes.
    #[must_use]
    pub fn new(conic: &'a dyn Conic<T>, surface: Surface<T>) -> Self {
        let axis = surface.axis();
        let perp = |x: Vec3<T>| axis.map_or(x, |a| x - a.get() * x.dot(a.get()));
        let (big_a, big_b) = conic.semi_axis_vectors();
        // The centre's offset, read off the conic's point at `θ = 0`,
        // `C₀ + a·û`.
        let e = perp(conic.point_at(T::zero()) - surface.anchor() - big_a);
        let (alpha, beta) = (perp(big_a), perp(big_b));
        let hypot = |x: T, y: T| (x.powi(2) + y.powi(2)).sqrt();
        let (na, nb) = (alpha.norm(), beta.norm());
        let half = T::from_f64(0.5);
        let a1 = T::from_f64(2.0) * hypot(e.dot(alpha), e.dot(beta));
        let a2 = hypot((na - nb) * (na + nb) * half, alpha.dot(beta));
        // `X′`'s and `X″`'s top length: the larger eigenvalue of the Gram
        // matrix of `α` and `β`, `(|α|² + |β|²)/2 + A₂`.
        let sigma = ((na.powi(2) + nb.powi(2)) * half + a2).sqrt();
        let ef = conic.point_at(T::zero()) - surface.anchor() - big_a;
        let (fa, fb) = (big_a.norm(), big_b.norm());
        let s1 = T::from_f64(2.0) * hypot(ef.dot(big_a), ef.dot(big_b));
        let s2 = hypot((fa - fb) * (fa + fb) * half, big_a.dot(big_b));
        let famp: [T; 5] = match surface {
            Surface::Torus(l, big, r) => {
                let h = crate::conic_torus_harmonics(conic, l, big, r);
                core::array::from_fn(|k| if k == 0 { h.cos[0].abs() } else { hypot(h.cos[k], h.sin[k]) })
            }
            _ => [T::zero(); 5],
        };
        let f4 = match surface {
            Surface::Torus(l, big, r) => {
                let h = crate::conic_torus_harmonics(conic, l, big, r);
                (1..5).fold(T::zero(), |acc, k| {
                    acc + T::from_f64(f64::from(k as u32).powi(4))
                        * hypot(h.cos[k], h.sin[k])
                })
            }
            _ => T::zero(),
        };
        let z1 = match surface {
            Surface::Torus(l, _, _) => hypot(big_a.dot(l.dir.get()), big_b.dot(l.dir.get())),
            _ => T::zero(),
        };
        Self {
            conic,
            surface,
            a1,
            a2,
            z1,
            sigma,
            s1,
            s2,
            f4,
            famp,
            local_read: std::env::var("CDW_LOCALREAD").is_ok(),
            ceil_mid: std::env::var("CDW_CEILMID").is_ok(),
            anchored: std::env::var("CDW_ANCHORED").is_ok(),
        }
    }

    /// A bound on `|δ′|` everywhere: the conic's top speed.
    #[must_use]
    pub(crate) fn slope_hi(&self) -> T {
        self.conic.speed_hi()
    }

    /// The point's offset split off the axis: `(X, z)`.
    /// Probe: the offset from the anchor and its two derivatives at `theta`.
    #[allow(clippy::disallowed_methods)]
    pub fn q3(&self, theta: T) -> (Vec3<T>, Vec3<T>, Vec3<T>) {
        if self.local_read {
            let (a, b) = self.conic.semi_axis_vectors();
            let (s, c) = theta.sin_cos();
            let e = if self.anchored { self.conic.point_at(T::zero()) - a - self.surface.anchor() } else { self.conic.center() - self.surface.anchor() };
            let ac = a * c + b * s;
            (e + ac, b * c - a * s, ac * (T::zero() - T::one()))
        } else {
            (
                self.conic.point_at(theta) - self.surface.anchor(),
                self.conic.derivative_at(theta),
                self.conic.second_derivative_at(theta),
            )
        }
    }

    fn split(&self, q: Vec3<T>) -> (Vec3<T>, T) {
        self.surface.axis().map_or((q, T::zero()), |a| {
            let z = q.dot(a.get());
            (q - a.get() * z, z)
        })
    }

    /// `δ` at `theta`.
    #[must_use]
    pub fn value(&self, theta: T) -> T {
        let (x, z) = self.split(self.q3(theta).0);
        let rho = x.norm();
        match self.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => rho - r,
            Surface::Torus(_, big, r) => ((rho - big).powi(2) + z.powi(2)).sqrt() - r,
        }
    }

    /// `δ`, `δ′`, `δ″` and `δ‴` at `theta` (module docs, "The jet at a
    /// point"). Off the spine only: at the axis or the core circle the
    /// derivatives divide by zero.
    #[must_use]
    pub(crate) fn jet(&self, theta: T) -> [T; 4] {
        self.jets(theta).0
    }

    /// Probe: `δ`'s jet and `ρ`'s.
    pub fn jets(&self, theta: T) -> ([T; 4], [T; 4]) {
        let three = T::from_f64(3.0);
        let (q0, q1, q2) = self.q3(theta);
        let (x0, z0) = self.split(q0);
        let (x1, z1) = self.split(q1);
        let (x2, z2) = self.split(q2);
        let (x3, z3) = (x1 * (T::zero() - T::one()), T::zero() - z1);
        let rho = x0.norm();
        let rho1 = x0.dot(x1) / rho;
        let rho2 = (x1.dot(x1) + x0.dot(x2) - rho1.powi(2)) / rho;
        let rho3 = (three * x1.dot(x2) + x0.dot(x3) - three * rho1 * rho2) / rho;
        match self.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => ([rho - r, rho1, rho2, rho3], [rho, rho1, rho2, rho3]),
            Surface::Torus(_, big, r) => {
                let y = rho - big;
                let g = (y.powi(2) + z0.powi(2)).sqrt();
                let g1 = (y * rho1 + z0 * z1) / g;
                let g2 = (rho1.powi(2) + z1.powi(2) + y * rho2 + z0 * z2 - g1.powi(2)) / g;
                let g3 =
                    (three * (rho1 * rho2 + z1 * z2) + y * rho3 + z0 * z3 - three * g1 * g2) / g;
                ([g - r, g1, g2, g3], [rho, rho1, rho2, rho3])
            }
        }
    }

    /// Probe (remedy two): `F = G(G + 4Rρ)`, `G = δ(δ + 2r)`, and its jet,
    /// from the distance's jet and `ρ`'s.
    pub fn poly_jet(&self, theta: T) -> [T; 4] {
        let Surface::Torus(_, big, r) = self.surface else { return [T::zero(); 4] };
        let (d, rho) = self.jets(theta);
        let two = T::from_f64(2.0);
        let three = T::from_f64(3.0);
        let u = [d[0] + r, d[1], d[2], d[3]];
        let g = [
            (u[0] - r) * (u[0] + r),
            two * u[0] * u[1],
            two * (u[1].powi(2) + u[0] * u[2]),
            two * (three * u[1] * u[2] + u[0] * u[3]),
        ];
        let four_r = T::from_f64(4.0) * big;
        let h: [T; 4] = core::array::from_fn(|k| g[k] + four_r * rho[k]);
        let b = [[1.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0], [1.0, 2.0, 1.0, 0.0], [1.0, 3.0, 3.0, 1.0]];
        core::array::from_fn(|k| (0..=k).fold(T::zero(), |acc, i| acc + T::from_f64(b[k][i]) * g[i] * h[k - i]))
    }

    /// Probe: `Q = (ρ + R)² + z² − r²` at `theta`.
    pub fn q_at(&self, theta: T) -> T {
        let Surface::Torus(_, big, r) = self.surface else { return T::one() };
        let (x, z) = self.split(self.q3(theta).0);
        (x.norm() + big).powi(2) + z.powi(2) - r * r
    }

    /// Probe (remedy two): `F` at `theta` from the point.
    pub fn poly_value(&self, theta: T) -> T {
        let Surface::Torus(_, big, r) = self.surface else { return T::zero() };
        let (x, z) = self.split(self.q3(theta).0);
        let rho = x.norm();
        let g = ((rho - big).powi(2) + z.powi(2)).sqrt();
        let gg = (g - r) * (g + r);
        gg * (gg + T::from_f64(4.0) * big * rho)
    }

    /// Probe (remedy two): `Σ k⁴Aₖ` up to `degree`, the amplitudes
    /// interpolated from 16 point values of `F` round the turn.
    pub fn poly_fourth(&self, degree: u8) -> T {
        let n = 16;
        let vals: Vec<(T, T)> = (0..n)
            .map(|j| {
                let th = T::tau() * T::integer(j as u32) / T::integer(n as u32);
                (th, self.poly_value(th))
            })
            .collect();
        (1..=u32::from(degree)).fold(T::zero(), |acc, k| {
            let (mut c, mut sn) = (T::zero(), T::zero());
            for &(th, f) in &vals {
                let (s_, c_) = (T::integer(k) * th).sin_cos();
                c = c + f * c_;
                sn = sn + f * s_;
            }
            let scale = T::from_f64(2.0) / T::integer(n as u32);
            let amp = ((c * scale).powi(2) + (sn * scale).powi(2)).sqrt();
            acc + T::integer(k.pow(4)) * amp
        })
    }

    /// Probe: the stored data as f64 (centre − anchor, a·û, b·v̂, axis).
    #[allow(clippy::disallowed_methods)]
    fn stored(&self) -> ([f64; 3], [f64; 3], [f64; 3], [f64; 3], [f64; 3], f64, f64) {
        let f = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
        let v3 = |v: Vec3<T>| [f(v.x), f(v.y), f(v.z)];
        let c = self.conic.center();
        let o = self.surface.anchor();
        let (sa, sb) = self.conic.semi_axes();
        let ax = self.surface.axis().map_or(Vec3::new(T::zero(), T::zero(), T::one()), |a| a.get());
        let (big, r) = match self.surface { Surface::Torus(_, big, r) => (f(big), f(r)), Surface::Sphere(_, r) | Surface::Wall(_, r) => (0.0, f(r)) };
        let _ = (sa, sb);
        let (a, b) = (self.conic.u_ref(), self.conic.v_ref());
        let scale = |v: Vec3<T>, k: T| [f(v.x) * 0.0 + f(v.x * T::one()), f(v.y), f(v.z)].map(|x| x * f(k));
        let _ = scale;
        (
            [f(c.x) - 0.0, f(c.y), f(c.z)],
            [f(o.x), f(o.y), f(o.z)],
            [f(a.x) * f(sa), f(a.y) * f(sa), f(a.z) * f(sa)],
            [f(b.x) * f(sb), f(b.y) * f(sb), f(b.z) * f(sb)],
            v3(ax),
            big,
            r,
        )
    }

    /// Probe: δ at `theta` read in double-double (centre and anchor
    /// differenced, sine and cosine, every step), rounded once.
    pub fn dd_delta(&self, theta: T) -> T {
        self.dd_delta_slope(theta).0
    }

    /// Probe: δ and δ′ at `theta`, read in double-double, rounded once.
    pub fn dd_delta_slope(&self, theta: T) -> (T, T) {
        #[cfg(feature = "test-support")]
        {
            use crate::curve_face::conic_oracle::exact::Dd;
            let th = format!("{theta:?}").parse::<f64>().unwrap_or(f64::NAN);
            let (c, o, a, b, ax, big, r) = self.stored();
            let (s, k) = dd_sin_cos(th);
            // v̂ = n̂ × û read exactly from the stored n̂ and û (CDW_DDCROSS).
            let b: [Dd; 3] = if std::env::var("CDW_DDCROSS").is_ok() {
                let fv = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
                let (n, u) = (self.conic.axis(), self.conic.u_ref());
                let (n, u) = ([fv(n.x), fv(n.y), fv(n.z)].map(Dd::of), [fv(u.x), fv(u.y), fv(u.z)].map(Dd::of));
                let sb = Dd::of(fv(self.conic.semi_axes().1));
                [n[1].mul(u[2]).sub(n[2].mul(u[1])).mul(sb), n[2].mul(u[0]).sub(n[0].mul(u[2])).mul(sb), n[0].mul(u[1]).sub(n[1].mul(u[0])).mul(sb)]
            } else {
                let fv = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
                let v = self.conic.v_ref();
                let sb = Dd::of(fv(self.conic.semi_axes().1));
                let _ = b;
                [Dd::of(fv(v.x)).mul(sb), Dd::of(fv(v.y)).mul(sb), Dd::of(fv(v.z)).mul(sb)]
            };
            let a: [Dd; 3] = {
                let fv = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
                let u = self.conic.u_ref();
                let sa = Dd::of(fv(self.conic.semi_axes().0));
                let _ = a;
                [Dd::of(fv(u.x)).mul(sa), Dd::of(fv(u.y)).mul(sa), Dd::of(fv(u.z)).mul(sa)]
            };
            let q: [Dd; 3] = core::array::from_fn(|i| Dd::of(c[i]).sub(Dd::of(o[i])).add(k.mul(a[i])).add(s.mul(b[i])));
            let z = q[0].mul(Dd::of(ax[0])).add(q[1].mul(Dd::of(ax[1]))).add(q[2].mul(Dd::of(ax[2])));
            let x: [Dd; 3] = core::array::from_fn(|i| q[i].sub(z.mul(Dd::of(ax[i]))));
            let rho = x[0].mul(x[0]).add(x[1].mul(x[1])).add(x[2].mul(x[2])).sqrt();
            let zero = Dd::of(0.0);
            let q1: [Dd; 3] = core::array::from_fn(|i| zero.sub(s.mul(a[i])).add(k.mul(b[i])));
            let z1 = q1[0].mul(Dd::of(ax[0])).add(q1[1].mul(Dd::of(ax[1]))).add(q1[2].mul(Dd::of(ax[2])));
            let x1: [Dd; 3] = core::array::from_fn(|i| q1[i].sub(z1.mul(Dd::of(ax[i]))));
            let dot = |u: &[Dd; 3], v: &[Dd; 3]| u[0].mul(v[0]).add(u[1].mul(v[1])).add(u[2].mul(v[2]));
            let (d, d1) = match self.surface {
                Surface::Sphere(..) => {
                    let n = dot(&q, &q).sqrt();
                    (n.sub(Dd::of(r)), dot(&q, &q1).div(n))
                }
                Surface::Wall(..) => (rho.sub(Dd::of(r)), dot(&x, &x1).div(rho)),
                Surface::Torus(..) => {
                    let y = rho.sub(Dd::of(big));
                    let g = y.mul(y).add(z.mul(z)).sqrt();
                    let rho1 = dot(&x, &x1).div(rho);
                    (g.sub(Dd::of(r)), y.mul(rho1).add(z.mul(z1)).div(g))
                }
            };
            (T::from_f64(d.to_f64()), T::from_f64(d1.to_f64()))
        }
        #[cfg(not(feature = "test-support"))]
        {
            (self.value(theta), self.jet(theta)[1])
        }
    }

    /// Probe: δ at `theta` (an f64 point) at `Interval`, as (lo, hi).
    pub fn interval_delta(&self, theta: f64) -> (f64, f64) {
        use geom_core::{Bounds, Interval, Real};
        let (c, o, a, b, ax, big, r) = self.stored();
        let iv = Interval::from_f64;
        let th = iv(theta);
        let (s, k) = th.sin_cos();
        let q: [Interval; 3] = core::array::from_fn(|i| (iv(c[i]) - iv(o[i])) + k * iv(a[i]) + s * iv(b[i]));
        let z = q[0] * iv(ax[0]) + q[1] * iv(ax[1]) + q[2] * iv(ax[2]);
        let x: [Interval; 3] = core::array::from_fn(|i| q[i] - z * iv(ax[i]));
        let d = match self.surface {
            Surface::Sphere(..) => (q[0].powi(2) + q[1].powi(2) + q[2].powi(2)).sqrt() - iv(r),
            Surface::Wall(..) => (x[0].powi(2) + x[1].powi(2) + x[2].powi(2)).sqrt() - iv(r),
            Surface::Torus(..) => {
                let rho = (x[0].powi(2) + x[1].powi(2) + x[2].powi(2)).sqrt();
                ((rho - iv(big)).powi(2) + z.powi(2)).sqrt() - iv(r)
            }
        };
        (d.lo(), d.hi())
    }

    /// Probe (remedy two, (i)): `Σ k⁴Aₖ` with `F`'s 16 point values and
    /// the transform in double-double, rounded once at the end.
    pub fn poly_fourth_dd(&self, degree: u8) -> T {
        #[cfg(feature = "test-support")]
        {
            use crate::curve_face::conic_oracle::exact::Dd;
            let Surface::Torus(l, big, r) = self.surface else { return T::zero() };
            let f = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
            let (a, b) = self.conic.semi_axis_vectors();
            let e = self.conic.point_at(T::zero()) - l.origin - a;
            let ax = l.dir.get();
            let v3 = |v: Vec3<T>| [f(v.x), f(v.y), f(v.z)];
            let (a, b, e, ax) = (v3(a), v3(b), v3(e), v3(ax));
            let (big, r) = (f(big), f(r));
            let half = Dd::of(0.5);
            let r2 = Dd::of(2.0).sqrt();
            let c1 = Dd::of(2.0).add(r2).sqrt().mul(half);
            let s1 = Dd::of(2.0).sub(r2).sqrt().mul(half);
            let c2 = r2.mul(half);
            let zero = Dd::of(0.0);
            let table = |j: usize| -> (Dd, Dd) {
                let j = j % 16;
                let (c, s) = match j % 4 { 0 => (Dd::of(1.0), zero), 1 => (c1, s1), 2 => (c2, c2), _ => (s1, c1) };
                match j / 4 { 0 => (c, s), 1 => (zero.sub(s), c), 2 => (zero.sub(c), zero.sub(s)), _ => (s, zero.sub(c)) }
            };
            let fv: Vec<Dd> = (0..16).map(|j| {
                let (cj, sj) = table(j);
                let q: [Dd; 3] = core::array::from_fn(|i| Dd::of(e[i]).add(cj.mul(Dd::of(a[i]))).add(sj.mul(Dd::of(b[i]))));
                let z = q[0].mul(Dd::of(ax[0])).add(q[1].mul(Dd::of(ax[1]))).add(q[2].mul(Dd::of(ax[2])));
                let x: [Dd; 3] = core::array::from_fn(|i| q[i].sub(z.mul(Dd::of(ax[i]))));
                let rho = x[0].mul(x[0]).add(x[1].mul(x[1])).add(x[2].mul(x[2])).sqrt();
                let y = rho.sub(Dd::of(big));
                let gg = y.mul(y).add(z.mul(z)).sub(Dd::of(r).mul(Dd::of(r)));
                gg.mul(gg.add(Dd::of(4.0 * big).mul(rho)))
            }).collect();
            let mut sum = 0.0f64;
            for k in 1..=usize::from(degree) {
                let (mut cc, mut ss) = (zero, zero);
                for (j, v) in fv.iter().enumerate() { let (cj, sj) = table(j * k); cc = cc.add(v.mul(cj)); ss = ss.add(v.mul(sj)); }
                let (cc, ss) = (cc.mul(Dd::of(0.125)), ss.mul(Dd::of(0.125)));
                let amp = cc.mul(cc).add(ss.mul(ss)).sqrt();
                sum += (k as f64).powi(4) * amp.to_f64();
            }
            T::from_f64(sum)
        }
        #[cfg(not(feature = "test-support"))]
        {
            self.poly_fourth(degree)
        }
    }

    /// Probe (remedy two): a ceiling on the cofactor `F/δ =
    /// (δ + 2r)(G + 4Rρ)` over `[m − w, m + w]`.
    pub fn cofactor_hi(&self, m: T, w: T) -> T {
        let Surface::Torus(_, big, r) = self.surface else { return T::one() };
        let (x, z) = self.split(self.conic.point_at(m) - self.surface.anchor());
        let speed = self.conic.speed_hi();
        let rho_hi = x.norm() + self.sigma * w;
        let z_hi = z.abs() + self.z1 * w;
        let d_hi = self.value(m).abs() + speed * w;
        // G + 4Rρ = (ρ + R)² + z² − r².
        let two = T::from_f64(2.0);
        if self.ceil_mid {
            // The value at the middle plus its rate's bound times w.
            let rho_m = x.norm();
            let d_m = self.value(m).abs();
            let q_m = (rho_m + big).powi(2) + z.powi(2) - r * r;
            let q_hi = (rho_hi + big).powi(2) + z_hi.powi(2) - r * r;
            let q_rate = two * (rho_hi + big) * self.sigma + two * z_hi * self.z1;
            let k_rate = speed * q_hi + (d_hi + two * r) * q_rate;
            return (d_m + two * r) * q_m + k_rate * w;
        }
        (d_hi + two * r) * ((rho_hi + big).powi(2) + z_hi.powi(2) - r * r)
    }

    /// **A bound on `|δ⁗|` over the cell `[m − w, m + w]`**, or `None`
    /// where the cell may reach the spine and is decided on its value
    /// alone (module docs, "The fourth derivative over a cell").
    #[must_use]
    pub(crate) fn fourth(&self, m: T, w: T) -> Option<T> {
        let positive = |x: T| {
            matches!(
                decide(OFF_SPINE, Margin::sign_of(x), Band::enclosure_sign()),
                Ok(Sign::Positive)
            )
        };
        let hypot = |x: T, y: T| (x.powi(2) + y.powi(2)).sqrt();
        let speed = self.conic.speed_hi();
        let (x, z) = self.split(self.conic.point_at(m) - self.surface.anchor());
        let p = x.norm_squared();
        let pk = |k: i32| self.a1 + T::from_f64(2f64.powi(k)) * self.a2;
        let (p1, p2, p3, p4) = (pk(1), pk(2), pk(3), pk(4));
        let rho_lo = (x.norm() - self.sigma * w).max((p - p1 * w).max(T::zero()).sqrt());
        if !positive(rho_lo) {
            return None;
        }
        let (r1, r3, r5, r7) = (rho_lo, rho_lo.powi(3), rho_lo.powi(5), rho_lo.powi(7));
        let (two, three, four) = (T::from_f64(2.0), T::from_f64(3.0), T::from_f64(4.0));
        // Through `P`'s amplitudes, Faà di Bruno on `√P`.
        let rho1 = p1 / (two * r1);
        let rho2 = p2 / (two * r1) + p1.powi(2) / (four * r3);
        let rho3 = p3 / (two * r1)
            + three * p1 * p2 / (four * r3)
            + three * p1.powi(3) / (T::from_f64(8.0) * r5);
        let rho4 = p4 / (two * r1)
            + (four * p1 * p3 + three * p2.powi(2)) / (four * r3)
            + T::from_f64(9.0) * p1.powi(2) * p2 / (four * r5)
            + T::from_f64(15.0) * p1.powi(4) / (T::from_f64(16.0) * r7);
        // Through `X`'s rates, Faà di Bruno on `|X|`.
        let (c3, six) = (T::from_f64(NORM_THIRD), T::from_f64(6.0));
        let sg = self.sigma;
        let norm2 = sg + sg.powi(2) / r1;
        let norm3 = sg + three * sg.powi(2) / r1 + c3 * sg.powi(3) / r1.powi(2);
        let norm4 = sg
            + T::from_f64(7.0) * sg.powi(2) / r1
            + six * c3 * sg.powi(3) / r1.powi(2)
            + three * sg.powi(4) / r3;
        let (rho1, rho2, rho3, rho4) = (
            rho1.min(sg),
            rho2.min(norm2),
            rho3.min(norm3),
            rho4.min(norm4),
        );
        let Surface::Torus(_, big, _) = self.surface else {
            return Some(rho4);
        };
        let w1 = hypot(rho1, self.z1).min(speed);
        let (w2, w3, w4) = (
            hypot(rho2, self.z1),
            hypot(rho3, self.z1),
            hypot(rho4, self.z1),
        );
        let g_lo = hypot(x.norm() - big, z) - w1 * w;
        if !positive(g_lo) {
            return None;
        }
        let crude = w4
            + (four * w1 * w3 + three * w2.powi(2)) / g_lo
            + six * c3 * w1.powi(2) * w2 / g_lo.powi(2)
            + three * w1.powi(4) / g_lo.powi(3);
        let crude_terms = [
            w4,
            (four * w1 * w3 + three * w2.powi(2)) / g_lo,
            six * c3 * w1.powi(2) * w2 / g_lo.powi(2),
            three * w1.powi(4) / g_lo.powi(3),
        ];
        let trace = |alt: [T; 6]| {
            if std::env::var("CDW_TRACE").is_ok() {
                let f = |x: T| format!("{x:?}");
                let mut v = vec![f(m), f(w), f(g_lo), f(w1), f(w2), f(w3), f(w4)];
                v.extend(crude_terms.iter().map(|&x| f(x)));
                v.extend(alt.iter().map(|&x| f(x)));
                TRACE.with(|t| t.borrow_mut().push(v));
            }
        };
        if std::env::var("CDW_ALT").is_err() {
            trace([T::zero(); 6]);
            return Some(crude);
        }
        // g's rates over the cell, k = 1..4.
        let gk = [
            w1,
            w2 + w1.powi(2) / g_lo,
            w3 + three * w1 * w2 / g_lo + c3 * w1.powi(3) / g_lo.powi(2),
            crude,
        ];
        let rk = [rho1, rho2, rho3, rho4];
        let sk = |k: i32| self.s1 + T::from_f64(2f64.powi(k)) * self.s2;
        let r_small = match self.surface { Surface::Torus(_, _, r) => r, _ => T::zero() };
        // Q = S + R² − r² + 2Rρ, D = Q·(g + r).
        let qm = (self.conic.point_at(m) - self.surface.anchor()).norm_squared() + big * big - r_small * r_small + two * big * x.norm();
        let qk: Vec<T> = (1..=4).map(|k| sk(k) + two * big * rk[(k - 1) as usize]).collect();
        let q_lo = qm - qk[0] * w;
        let gm = hypot(x.norm() - big, z);
        let e_lo = gm + r_small - w1 * w;
        let d_lo = q_lo * e_lo;
        if !positive(d_lo) { trace([self.f4, T::zero(), T::zero(), d_lo, T::zero(), T::zero()]); return Some(crude); }
        let q_hi = qm + qk[0] * w;
        let e_hi = gm + r_small + w1 * w;
        // D^(k) by Leibniz on Q·E: Σ C(k,i) Q^(i) E^(k−i), Q^(0) ≤ q_hi, E^(0) ≤ e_hi.
        let binom = |n: usize, k: usize| -> f64 { [[1.,0.,0.,0.,0.],[1.,1.,0.,0.,0.],[1.,2.,1.,0.,0.],[1.,3.,3.,1.,0.],[1.,4.,6.,4.,1.]][n][k] };
        let qa = |i: usize| if i == 0 { q_hi } else { qk[i - 1] };
        let ea = |i: usize| if i == 0 { e_hi } else { gk[i - 1] };
        let dk: Vec<T> = (0..=4).map(|k| (0..=k).fold(T::zero(), |acc, i| acc + T::from_f64(binom(k, i)) * qa(i) * ea(k - i))).collect();
        let jet = self.jet(m);
        let fact = [1.0, 1.0, 2.0, 6.0, 24.0];
        // |δ^(j)| over the cell: Taylor from m, the fourth at M.
        let tj = |j: usize| (j..4).fold(T::zero(), |acc, i| acc + jet[i].abs() * w.powi((i - j) as i32) / T::from_f64(fact[i - j]));
        let mut lin = T::zero();
        let mut cst = self.f4;
        for j in 0..4 {
            let c = T::from_f64(binom(4, j)) * dk[4 - j];
            cst = cst + c * tj(j);
            lin = lin + c * w.powi((4 - j) as i32) / T::from_f64(fact[4 - j]);
        }
        if std::env::var("CDW_R1").is_ok() {
            // Remedy one: δ = F·(1/D), Leibniz, F⁽ʲ⁾ ≤ Σ kʲAₖ, 1/D's rates by Faà di Bruno.
            let fj = |j: i32| (0..5).fold(T::zero(), |acc, k| acc + T::from_f64(f64::from(k as u32).powi(j)) * self.famp[k]);
            let (k1, k2, k3, k4) = (dk[1], dk[2], dk[3], dk[4]);
            let x = d_lo;
            let rec = [
                T::one() / x,
                k1 / x.powi(2),
                k2 / x.powi(2) + two * k1.powi(2) / x.powi(3),
                k3 / x.powi(2) + six * k1 * k2 / x.powi(3) + six * k1.powi(3) / x.powi(4),
                k4 / x.powi(2) + (T::from_f64(8.0) * k1 * k3 + six * k2.powi(2)) / x.powi(3)
                    + T::from_f64(36.0) * k1.powi(2) * k2 / x.powi(4) + T::from_f64(24.0) * k1.powi(4) / x.powi(5),
            ];
            let r1 = (0..=4).fold(T::zero(), |acc, j| acc + T::from_f64(binom(4, j)) * fj(j as i32) * rec[4 - j]);
            return Some(crude.min(r1));
        }
        let room = d_lo - lin;
        let alt = cst / room;
        trace([self.f4, cst - self.f4, lin, d_lo, room, alt]);
        if !positive(room) { return Some(crude); }
        Some(crude.min(alt))
    }
}

/// A root-slack meter's row and the surface's residual it reads, with its
/// running bound ([`walk`]).
pub(crate) type Meter<'a, T> = (&'static str, &'a dyn Fn(T) -> Rounded<T>);

/// **The certified subdivision on a conic's distance from `surface`**
/// over the whole turn, read past what it refuses
/// ([`crate::half_angle::certified_subdivision_past`]): `δ` read at the
/// point, its fourth derivative bounded per piece, its zero set of
/// `degree`, under `rows`. Each root is metered under `meter`'s row on
/// the surface's residual `res = (D² − r²)/2r` (`D` the distance from the
/// spine: the centre, the axis or the core circle), carried with its
/// running bound. With `D = r + δ`, `|δ|(2r − |δ|) ≤ |δ|(D + r) = 2r·|res|`,
/// so wherever `|res| ≤ c`, `|δ| ≤ 2r·|res|/(r + √(r(r − 2c)))`: a root
/// the meter reads is ON the surface, its `|res|` within the escalation
/// band `c`; on a surface too thin for that, `|δ| ≤ 2|res|`.
///
/// # Errors
///
/// What [`crate::half_angle::certified_subdivision_past`] refuses for the
/// turn as a whole.
pub(crate) fn walk<T: Decide>(
    conic: &dyn Conic<T>,
    surface: Surface<T>,
    (t0, t1): (T, T),
    (degree, rows): (u8, &SubdivisionRows),
    meter: Option<Meter<'_, T>>,
    band: Band,
) -> Result<ReadPast<T>, RootRefusal> {
    let distance = ConicDistance::new(conic, surface);
    let r = match surface {
        Surface::Sphere(_, r) | Surface::Wall(_, r) | Surface::Torus(_, _, r) => r,
    };
    let two = T::from_f64(2.0);
    let thin = r - two * T::from_f64(band.escalate());
    let ceiling = (two * r / (r + (r * thin.max(T::zero())).sqrt())).min(two);
    let meter = meter.map(|(row, residual)| RootSlack {
        row,
        residual,
        f_per_metre_hi: ceiling,
        pose: None,
        window: None,
    });
    if std::env::var("CDW_R2").is_ok() && matches!(surface, Surface::Torus(..)) {
        let Surface::Torus(l, big, r) = surface else { unreachable!() };
        let pj = |theta: T| distance.poly_jet(theta);
        let m4 = if std::env::var("CDW_F64SUM").is_ok() { distance.poly_fourth(degree) } else { distance.poly_fourth_dd(degree) };
        let closed = (big + r) / (big - r);
        let start32 = std::env::var("CDW_START32").ok().and_then(|v| v.parse::<f64>().ok());
        if let Some(th) = start32
            && matches!(decide("probe_start32", Margin::sign_of(closed - T::from_f64(th)), Band::enclosure_sign()), Ok(Sign::Positive))
        {
            crate::half_angle::START.with(|c| c.set(32));
        }
        let ceil = |m: T, w: T| distance.cofactor_hi(m, w);
        // The meter reads F at the root: res·2r·Q, Q = (ρ + R)² + z² − r²
        // read at the point, its bound scaled alike; ceiling 1.
        let _ = l;
        let two_r = T::from_f64(2.0) * r;
        let dref = &distance;
        let scaled = meter.as_ref().map(|m| {
            let res = m.residual;
            move |theta: T| {
                let q = dref.q_at(theta) * two_r;
                let x = res(theta);
                let e = if std::env::var("CDW_NOCHARGE").is_ok() { T::zero() } else { x.error * q };
                Rounded { value: x.value * q, error: e }
            }
        });
        let _ = big;
        let meter = match (&meter, &scaled) {
            (Some(m), Some(f)) => Some(RootSlack { row: m.row, residual: f as &dyn Fn(T) -> Rounded<T>, f_per_metre_hi: T::one(), pose: None, window: None }),
            _ => None,
        };
        // The near-tangent pose (CDW_POSE): a crossing whose sine,
        // |δ′|/|C′| at the root, does not clear L/R_reach — L the length
        // its rounding is a short chain at (the point's and the anchor's
        // distance from the world origin), R_reach the run's rounding
        // reach — is a tangency; otherwise the slack reads the value
        // alone, no charge.
        let reach = T::from_f64(geom_core::tolerance::rounding_reach(band.zero(), band.k()));
        let anchor_far = {
            let o = l.origin;
            (o - geom_core::Point3::new(T::zero(), T::zero(), T::zero())).norm()
        };
        let pose = |theta: T| -> bool {
            let jet = dref.jet(theta);
            let speed = dref.conic.derivative_at(theta).norm();
            let at = (dref.conic.point_at(theta) - geom_core::Point3::new(T::zero(), T::zero(), T::zero())).norm();
            let lever = if std::env::var("CDW_POSE_LOCAL").is_ok() {
                (dref.conic.point_at(theta) - l.origin).norm() + big
            } else {
                at + anchor_far + big
            };
            let margin = reach * jet[1].abs() / speed - lever;
            matches!(decide("conic_distance_near_tangent", Margin::sign_of(margin), Band::enclosure_sign()), Ok(Sign::Positive))
        };
        let plain = |theta: T| {
            let q = dref.q_at(theta) * two_r;
            let v = dref.value(theta);
            let _ = q;
            // F at the root from the point, no bound.
            Rounded::exact(dref.poly_value(theta))
                .with_charge(T::zero() * v)
        };
        let mode = std::env::var("CDW_MODE").unwrap_or_default();
        if std::env::var("CDW_POSEWIN").is_ok() {
            crate::half_angle::POSE_WINDOW.with(|c| c.set(band.escalate()));
            crate::half_angle::POSE_SOUND.with(|c| c.set(std::env::var("CDW_POSEWIN").as_deref() == Ok("sound")));
        }
        let eps = T::from_f64(band.zero());
        // I1: δ at Interval at root ± ε/2 of arc: definite, opposite signs.
        let i1 = |theta: T| -> bool {
            let speed = dref.conic.derivative_at(theta).norm();
            let h = eps / (T::from_f64(2.0) * speed);
            let f = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
            let (a, b) = (dref.interval_delta(f(theta - h)), dref.interval_delta(f(theta + h)));
            (a.0 > 0.0 && b.1 < 0.0) || (a.1 < 0.0 && b.0 > 0.0)
        };
        let pose_local = |theta: T| -> bool {
            let jet = dref.jet(theta);
            let speed = dref.conic.derivative_at(theta).norm();
            #[allow(clippy::disallowed_methods)]
            let c0 = if dref.anchored { dref.conic.point_at(T::zero()) - dref.conic.semi_axis_vectors().0 - l.origin } else { dref.conic.center() - l.origin };
            let lever = c0.norm() + dref.conic.speed_hi() + big;
            let margin = reach * jet[1].abs() / speed - lever;
            matches!(decide("conic_distance_near_tangent", Margin::sign_of(margin), Band::enclosure_sign()), Ok(Sign::Positive))
        };
        let w2d_on = std::env::var("CDW_W2D").is_ok();
        let w2 = move |theta: T| -> Option<(T, T)> { if w2d_on { w2d_window(dref, theta, eps) } else { w2_window(dref, theta, eps) } };
        let w2_on = std::env::var("CDW_W2").is_ok() || w2d_on;
        let p2 = |theta: T| pose(theta) || i1(theta);
        let l2 = |theta: T| pose_local(theta) || i1(theta);
        // LD: the undecided arm read in double-double at root ± ε/2 of arc.
        let dd1 = |theta: T| -> bool { dd_arm(dref, theta, eps, reach, big) };
        let ld = |theta: T| pose_local(theta) || dd1(theta);
        let zero_res = |_: T| Rounded::exact(T::zero());
        let hook: Option<(&dyn Fn(T) -> bool, &dyn Fn(T) -> Rounded<T>)> = match mode.as_str() {
            "pose" => Some((&pose, &plain)),
            "L" => Some((&pose_local, &plain)),
            "I1" => Some((&i1, &zero_res)),
            "P2" => Some((&p2, &plain)),
            "L2" => Some((&l2, &plain)),
            "LD" => Some((&ld, &plain)),
            _ => None,
        };
        let meter = match (mode.as_str(), hook) {
            ("D", _) => None,
            (_, Some((h, res))) => meter.map(|m| RootSlack { row: m.row, residual: res, f_per_metre_hi: T::one(), pose: Some(h), window: if w2_on { Some(&w2) } else { None } }),
            _ => meter,
        };
        let dd_res = |theta: T| dref.dd_delta(theta);
        let val_res = |theta: T| dref.value(theta);
        let residual: &dyn Fn(T) -> T = if mode == "D" { &dd_res } else { &val_res };
        let out = certified_subdivision_past(
            Terms::Local(Local {
                at: &pj,
                fourth: Fourth::Everywhere(m4),
                degree,
                ceiling: Some(&ceil),
            }),
            &|theta| residual(theta),
            &SubdivisionFrame {
                t0,
                t1,
                speed_hi: conic.speed_hi(),
                noise: T::zero(),
                f_per_metre: T::one(),
                f_per_metre_hi: T::one(),
                residual_reach: None,
            },
            rows,
            meter.as_ref(),
            band,
        );
        crate::half_angle::START.with(|c| c.set(16));
        return out;
    }
    // Probe (CDW_SWSTEP): the sphere's and the wall's root step, L + I2
    // with the W2 window, in place of the charged slack.
    let dref = &distance;
    let eps = T::from_f64(band.zero());
    let reach = T::from_f64(geom_core::tolerance::rounding_reach(band.zero(), band.k()));
    let i1 = |theta: T| -> bool {
        let speed = dref.conic.derivative_at(theta).norm();
        let h = eps / (T::from_f64(2.0) * speed);
        let f = |x: T| format!("{x:?}").parse::<f64>().unwrap_or(f64::NAN);
        let (a, b) = (dref.interval_delta(f(theta - h)), dref.interval_delta(f(theta + h)));
        (a.0 > 0.0 && b.1 < 0.0) || (a.1 < 0.0 && b.0 > 0.0)
    };
    let l2 = |theta: T| -> bool {
        let jet = dref.jet(theta);
        let speed = dref.conic.derivative_at(theta).norm();
        #[allow(clippy::disallowed_methods)]
        let c0 = if dref.anchored { dref.conic.point_at(T::zero()) - dref.conic.semi_axis_vectors().0 - surface.anchor() } else { dref.conic.center() - surface.anchor() };
        let lever = c0.norm() + dref.conic.speed_hi();
        let margin = reach * jet[1].abs() / speed - lever;
        let undecided_arm = if std::env::var("CDW_SWLD").is_ok() {
            dd_arm(dref, theta, eps, reach, T::zero())
        } else {
            i1(theta)
        };
        matches!(decide("conic_distance_near_tangent", Margin::sign_of(margin), Band::enclosure_sign()), Ok(Sign::Positive)) || undecided_arm
    };
    let w2d_on = std::env::var("CDW_W2D").is_ok();
    let w2 = |theta: T| -> Option<(T, T)> { if w2d_on { w2d_window(dref, theta, eps) } else { w2_window(dref, theta, eps) } };
    let zero_res = |_: T| Rounded::exact(T::zero());
    let meter = if std::env::var("CDW_SWSTEP").is_ok() && !matches!(surface, Surface::Torus(..)) {
        meter.map(|m| RootSlack { row: m.row, residual: &zero_res, f_per_metre_hi: T::one(), pose: Some(&l2), window: Some(&w2) })
    } else {
        meter
    };
    let jet = |theta: T| distance.jet(theta);
    let over = |m: T, w: T| distance.fourth(m, w);
    certified_subdivision_past(
        Terms::Local(Local {
            at: &jet,
            fourth: Fourth::PerCell {
                over: &over,
                slope_hi: distance.slope_hi(),
            },
            degree,
            ceiling: None,
        }),
        &|theta| distance.value(theta),
        &SubdivisionFrame {
            t0,
            t1,
            speed_hi: conic.speed_hi(),
            noise: T::zero(),
            f_per_metre: T::one(),
            f_per_metre_hi: T::one(),
            residual_reach: None,
        },
        rows,
        meter.as_ref(),
        band,
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    //! The distance, its jet and its fourth-derivative bound against a
    //! double-double Taylor series of the same function along the conic.

    use super::*;
    use crate::curve_face::conic_oracle::exact::Dd;
    use geom_core::Vec3;

    /// A truncated Taylor series in `t`, five terms, in double-double.
    #[derive(Clone, Copy)]
    struct S([Dd; 5]);

    impl S {
        fn c(x: f64) -> Self {
            let mut s = [Dd::of(0.0); 5];
            s[0] = Dd::of(x);
            Self(s)
        }
        fn add(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| self.0[k].add(o.0[k])))
        }
        fn sub(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| self.0[k].sub(o.0[k])))
        }
        fn mul(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| {
                (0..=k).fold(Dd::of(0.0), |acc, j| acc.add(self.0[j].mul(o.0[k - j])))
            }))
        }
        fn sqrt(self) -> Self {
            let mut s = [Dd::of(0.0); 5];
            s[0] = self.0[0].sqrt();
            let two_s0 = s[0].add(s[0]);
            for k in 1..5 {
                let cross = (1..k).fold(Dd::of(0.0), |acc, j| acc.add(s[j].mul(s[k - j])));
                s[k] = self.0[k].sub(cross).div(two_s0);
            }
            Self(s)
        }
        /// The `k`-th derivative at `t = 0`.
        fn derivative(self, k: usize) -> f64 {
            let fact = [1.0, 1.0, 2.0, 6.0, 24.0][k];
            self.0[k].to_f64() * fact
        }
    }

    type V = [S; 3];

    fn dot(a: V, b: V) -> S {
        a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]))
    }

    /// The conic's offset from `o` along `θ₀ + t`, as series.
    #[expect(
        clippy::disallowed_methods,
        reason = "the oracle reads the conic's stored centre"
    )]
    fn offset(conic: &dyn Conic<f64>, o: Point3<f64>, theta: f64) -> V {
        let (a, b) = conic.semi_axis_vectors();
        let c = conic.center() - o;
        let (s, k) = theta.sin_cos();
        let even = [1.0, 0.0, -0.5, 0.0, 1.0 / 24.0];
        let odd = [0.0, 1.0, 0.0, -1.0 / 6.0, 0.0];
        let series = |f: [f64; 5]| S(f.map(Dd::of));
        let cos = series(core::array::from_fn(|i| k * even[i] - s * odd[i]));
        let sin = series(core::array::from_fn(|i| s * even[i] + k * odd[i]));
        core::array::from_fn(|i| {
            S::c(c.to_array()[i])
                .add(cos.mul(S::c(a.to_array()[i])))
                .add(sin.mul(S::c(b.to_array()[i])))
        })
    }

    /// `δ` along `θ₀ + t`, as a series.
    fn delta(d: &ConicDistance<'_, f64>, theta: f64) -> S {
        let q = offset(d.conic, d.surface.anchor(), theta);
        let (x, z) = match d.surface.axis() {
            None => (q, S::c(0.0)),
            Some(a) => {
                let a = a.get().to_array().map(S::c);
                let z = dot(q, a);
                (core::array::from_fn(|i| q[i].sub(z.mul(a[i]))), z)
            }
        };
        let rho = dot(x, x).sqrt();
        match d.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => rho.sub(S::c(r)),
            Surface::Torus(_, big, r) => {
                let y = rho.sub(S::c(big));
                y.mul(y).add(z.mul(z)).sqrt().sub(S::c(r))
            }
        }
    }

    fn circle(c: [f64; 3], n: [f64; 3], radius: f64) -> geom::Curve3<f64> {
        let n = Vec3::from_array(n);
        let frame = geom::Frame::new(Point3::from_array(c), n, n.orthonormal_basis().0);
        geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(radius)))
    }

    fn torus(big: f64, r: f64) -> Surface<f64> {
        Surface::Torus(
            geom::Line {
                origin: Point3::new(0.1, -0.2, 0.3),
                dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
            },
            big,
            r,
        )
    }

    /// The carriers of every kind against tori about `(0.1, −0.2, 0.3)`
    /// (`R = 1` with `r = 0.25` and `0.9`, and the thin `R = 100`,
    /// `r = 0.01`), a unit sphere and walls there.
    fn rows() -> Vec<(&'static str, geom::Curve3<f64>, Surface<f64>)> {
        let o = [0.1, -0.2, 0.3];
        let at = |x: f64, y: f64, z: f64| [o[0] + x, o[1] + y, o[2] + z];
        vec![
            (
                "along the tube, tilted 1e-3",
                circle(at(0.0, 0.0, 0.25 + 1e-6), [1e-3, 0.0, 1.0], 1.0),
                torus(1.0, 0.25),
            ),
            (
                "along the tube, off the axis",
                circle(at(1e-2, 0.0, 0.0), [0.0, 0.0, 1.0], 1.25 + 1e-6),
                torus(1.0, 0.25),
            ),
            (
                "winding round the tube",
                circle(at(1.0, 0.0, 0.0), [0.0, 1.0, 0.0], 0.25 + 1e-6),
                torus(1.0, 0.25),
            ),
            (
                "winding round the tube, tilted",
                circle(at(1.0, 0.0, 0.0), [1e-3, 1.0, 0.0], 0.25 - 1e-7),
                torus(1.0, 0.25),
            ),
            (
                "a Villarceau-like circle",
                circle(
                    at(0.25, 0.0, 0.0),
                    [0.0, -0.968_245_836_551_854_2, 0.25],
                    1.0,
                ),
                torus(1.0, 0.25),
            ),
            (
                "a large circle crossing",
                circle(at(30.0, 0.0, 0.0), [0.3, 0.1, 1.0], 29.0),
                torus(1.0, 0.25),
            ),
            (
                "through the hole, near the axis",
                circle(at(0.0, 0.02, 0.0), [1.0, 0.0, 0.0], 0.5),
                torus(1.0, 0.25),
            ),
            (
                "an ellipse, tilted",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.2, 0.1, 0.05),
                    [0.3, -0.2, 1.0],
                    [1.0, 1.0, 0.0],
                    1.3,
                    0.6,
                ),
                torus(1.0, 0.25),
            ),
            (
                "a thin ring, winding",
                circle(at(100.0, 0.0, 0.0), [0.0, 1.0, 0.0], 0.01 + 1e-7),
                torus(100.0, 0.01),
            ),
            (
                "winding round the tube, its centre off the core",
                circle(at(1.0 + 1e-3, 0.0, 2e-3), [0.05, 1.0, 0.0], 0.25 - 1e-6),
                torus(1.0, 0.25),
            ),
            (
                "a thin ring, winding off the core",
                circle(at(100.0 - 2e-3, 0.0, 1e-3), [0.0, 1.0, 0.02], 0.01),
                torus(100.0, 0.01),
            ),
            (
                "a large circle past the core, in a meridian plane",
                circle(at(1.0, 0.0, 5.02), [0.0, 1.0, 0.0], 5.0),
                torus(1.0, 0.25),
            ),
            (
                "a small circle round the core, off it",
                circle(at(1.06, 0.0, 0.0), [0.0, 1.0, 0.0], 0.1),
                torus(1.0, 0.25),
            ),
            (
                "a small circle round the core, near it",
                circle(at(1.09, 0.0, 0.01), [0.0, 1.0, 0.3], 0.1),
                torus(1.0, 0.25),
            ),
            (
                "a fat ring, winding",
                circle(at(1.0, 0.0, 0.0), [0.0, 1.0, 1e-3], 0.9 - 1e-6),
                torus(1.0, 0.9),
            ),
            (
                "a sphere's small circle, tilted",
                circle(at(0.3, 0.1, 0.8), [0.2, 0.1, 1.0], 0.6),
                Surface::Sphere(Point3::from_array(o), 1.0),
            ),
            (
                "an ellipse through a sphere's centre",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.05, 0.0, 0.0),
                    [0.0, 0.3, 1.0],
                    [1.0, 0.0, 0.0],
                    2.0,
                    0.7,
                ),
                Surface::Sphere(Point3::from_array(o), 1.0),
            ),
            (
                "a circle round a wall, tilted",
                circle(at(0.01, 0.0, 0.0), [0.1, 0.0, 1.0], 2.0),
                Surface::Wall(
                    geom::Line {
                        origin: Point3::from_array(o),
                        dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                    },
                    2.0,
                ),
            ),
            (
                "an ellipse across a wall",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.5, -0.3, 0.2),
                    [1.0, 0.2, 0.4],
                    [0.0, 1.0, 0.0],
                    3.0,
                    1.1,
                ),
                Surface::Wall(
                    geom::Line {
                        origin: Point3::from_array(o),
                        dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                    },
                    1.5,
                ),
            ),
        ]
    }

    /// The largest `|δ⁗|` sampled over `[m − w, m + w]` over the bound, or
    /// `None` where the cell is read on its value alone.
    fn worst(d: &ConicDistance<'_, f64>, m: f64, w: f64) -> Option<f64> {
        let bound = d.fourth(m, w)?;
        let n = 24;
        let most = (0..=n)
            .map(|i| {
                delta(d, m - w + 2.0 * w * f64::from(i) / f64::from(n))
                    .derivative(4)
                    .abs()
            })
            .fold(0.0, f64::max);
        Some(most / bound)
    }

    /// **The fourth-derivative bound holds over every cell, and the jet is
    /// the function's**: on each carrier kind (along the tube, winding
    /// round it, Villarceau-like, a large circle, near the axis, an
    /// ellipse, thin and fat rings; on a sphere and a wall, circles and
    /// ellipses, one through the centre), cells of half-width `1e-3` to `0.4` at 12
    /// places round the turn. A cell read on its value alone is counted,
    /// never sampled. The jet at each cell's middle agrees with the series
    /// to `1e-6` of its scale.
    #[test]
    fn the_fourth_bound_holds_against_the_series_on_every_kind() {
        let mut report = String::new();
        for (label, carrier, surface) in rows() {
            let conic = carrier.conic().unwrap();
            let d = ConicDistance::new(&conic, surface);
            let (mut most, mut alone, mut read) = (0.0_f64, 0, 0);
            for i in 0..12 {
                let m = f64::from(i) * core::f64::consts::TAU / 12.0 + 0.0123;
                let series = delta(&d, m);
                if d.fourth(m, 0.0).is_some() {
                    let jet = d.jet(m);
                    for (k, &got) in jet.iter().enumerate() {
                        let want = series.derivative(k);
                        let scale = 1.0 + want.abs();
                        assert!(
                            (got - want).abs() <= 1e-6 * scale,
                            "{label} at {m}: δ^({k}) read {got}, the series {want}"
                        );
                    }
                }
                for w in [1e-3, 0.05, 0.4] {
                    match worst(&d, m, w) {
                        Some(ratio) => {
                            read += 1;
                            most = most.max(ratio);
                            assert!(
                                ratio <= 1.0,
                                "{label}: |δ⁗| at {ratio} of its bound over ({m} ± {w})"
                            );
                        }
                        None => alone += 1,
                    }
                }
            }
            let _ = core::fmt::Write::write_fmt(
                &mut report,
                format_args!("{label}: worst {most:.3}, {read} bounded, {alone} on the value\n"),
            );
        }
        eprintln!("{report}");
    }
}
