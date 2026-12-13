//! Reviewer probe for PR 9167 (not part of the PR): the torus form, its
//! jet and its bounds against the exact polynomial of the stored numbers
//! at the exact parameter (sine and cosine by Taylor in 400-bit fixed
//! point).
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]

use core::f64::consts::TAU;
use std::collections::BTreeMap;

use geom::Conic;
use geom_core::{Bounds, Interval, Point3, Real, Rounded, Vec3};
use num_bigint::BigInt;

const FRAC: usize = 400;

/// An exact dyadic `m·2^e`.
#[derive(Clone, Debug)]
struct Dy {
    m: BigInt,
    e: i64,
}

impl Dy {
    fn of(x: f64) -> Self {
        assert!(x.is_finite(), "dyadic of {x}");
        let bits = x.to_bits();
        let sign: i64 = if bits >> 63 == 1 { -1 } else { 1 };
        let exp = ((bits >> 52) & 0x7ff) as i64;
        let frac = (bits & ((1 << 52) - 1)) as i64;
        let (m, e) = if exp == 0 {
            (frac, -1074)
        } else {
            (frac | (1 << 52), exp - 1075)
        };
        Self {
            m: BigInt::from(sign * m),
            e,
        }
    }
    fn int(n: i64) -> Self {
        Self {
            m: BigInt::from(n),
            e: 0,
        }
    }
    fn add(&self, o: &Self) -> Self {
        let e = self.e.min(o.e);
        Self {
            m: (&self.m << (self.e - e) as usize) + (&o.m << (o.e - e) as usize),
            e,
        }
    }
    fn neg(&self) -> Self {
        Self {
            m: -&self.m,
            e: self.e,
        }
    }
    fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }
    fn mul(&self, o: &Self) -> Self {
        Self {
            m: &self.m * &o.m,
            e: self.e + o.e,
        }
    }
    fn to_f64(&self) -> f64 {
        let bits = self.m.bits() as i64;
        let shift = (bits - 64).max(0);
        let (sign, digits) = (&self.m >> shift as usize).to_u64_digits();
        let v = digits.first().copied().unwrap_or(0) as f64;
        let v = if sign == num_bigint::Sign::Minus { -v } else { v };
        v * 2f64.powi(i32::try_from(shift + self.e).unwrap().max(-1070))
    }
}

/// `(sin x, cos x)` to within `2^-380`, `|x| ≤ 8`.
fn sin_cos(x: f64) -> (Dy, Dy) {
    assert!(x.abs() <= 8.0);
    let xd = Dy::of(x);
    // x in fixed point at 2^-FRAC, exactly.
    let fx: BigInt = &xd.m << (FRAC as i64 + xd.e) as usize;
    let one: BigInt = BigInt::from(1) << FRAC;
    let (mut sin, mut cos) = (BigInt::from(0), BigInt::from(0));
    let mut term = one.clone();
    for n in 0..160u32 {
        match n % 4 {
            0 => cos += &term,
            1 => sin += &term,
            2 => cos -= &term,
            _ => sin -= &term,
        }
        term = (&term * &fx) >> FRAC;
        term /= BigInt::from(n + 1);
    }
    let fixed = |m: BigInt| Dy {
        m,
        e: -(FRAC as i64),
    };
    (fixed(sin), fixed(cos))
}

type D3 = [Dy; 3];
fn d3(v: Vec3<f64>) -> D3 {
    [Dy::of(v.x), Dy::of(v.y), Dy::of(v.z)]
}
fn dot(a: &D3, b: &D3) -> Dy {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}
fn lin(a: &D3, x: &Dy, b: &D3, y: &Dy) -> D3 {
    core::array::from_fn(|i| a[i].mul(x).add(&b[i].mul(y)))
}
fn vadd(a: &D3, b: &D3) -> D3 {
    core::array::from_fn(|i| a[i].add(&b[i]))
}

/// The stored numbers of a conic and a torus.
struct Stored {
    /// `S − c`, exactly.
    d: D3,
    /// `a·u`, `b·v` with `u`, `v` as the evaluator reads them.
    uu: D3,
    vv: D3,
    /// The placement's phase `(c0, s0)`; zero at a centre.
    phase: (f64, f64),
    axis: D3,
    big: f64,
    small: f64,
}

impl Stored {
    /// `F, F′, …, F⁗` at the exact `theta`, and `(S, h)`.
    fn jets(&self, theta: f64) -> ([Dy; 5], Dy, Dy) {
        let (s, c) = sin_cos(theta);
        let (k, g) = (
            c.sub(&Dy::of(self.phase.0)),
            s.sub(&Dy::of(self.phase.1)),
        );
        let q0 = vadd(&self.d, &lin(&self.uu, &k, &self.vv, &g));
        let q1 = lin(&self.uu, &s.neg(), &self.vv, &c);
        let q2 = lin(&self.uu, &c.neg(), &self.vv, &s.neg());
        let q3: D3 = core::array::from_fn(|i| q1[i].neg());
        let q4: D3 = core::array::from_fn(|i| q2[i].neg());
        let q = [q0, q1, q2, q3, q4];
        let binom = [
            vec![1],
            vec![1, 1],
            vec![1, 2, 1],
            vec![1, 3, 3, 1],
            vec![1, 4, 6, 4, 1],
        ];
        let leib = |f: &dyn Fn(usize, usize) -> Dy, n: usize| {
            (0..=n).fold(Dy::int(0), |acc, j| {
                acc.add(&Dy::int(binom[n][j]).mul(&f(j, n - j)))
            })
        };
        let sj: Vec<Dy> = (0..5).map(|n| leib(&|i, j| dot(&q[i], &q[j]), n)).collect();
        let hj: Vec<Dy> = (0..5).map(|n| dot(&q[n], &self.axis)).collect();
        let (bb, rr) = (Dy::of(self.big), Dy::of(self.small));
        let kk = bb.mul(&bb).sub(&rr.mul(&rr));
        let four = Dy::int(4).mul(&bb).mul(&bb);
        let mut pj = sj.clone();
        pj[0] = pj[0].add(&kk);
        let f: [Dy; 5] = core::array::from_fn(|n| {
            let pp = leib(&|i, j| pj[i].mul(&pj[j]), n);
            let hh = leib(&|i, j| hj[i].mul(&hj[j]), n);
            pp.sub(&four.mul(&sj[n].sub(&hh)))
        });
        (f, sj[0].clone(), hj[0].clone())
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let n = v.norm();
            if n > 0.2 && n < 1.0 {
                return v.normalize();
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Circle,
    EllipseCentre,
    EllipseArc,
    /// An arc-held ellipse of equal semi-axes.
    RoundArc,
}

fn seed() -> u64 {
    std::env::var("PROBE_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x9167_0001_dead_beef)
}

#[derive(Default, Clone, Copy, Debug)]
struct Worst {
    value: f64,
    form_jet: f64,
    jet: f64,
    rest: f64,
    ladder_noise: f64,
    fourth: f64,
    per_metre: f64,
    turn_noise: f64,
    jet_err_over_form_err: f64,
    jet_err_metres: f64,
    interval_miss: f64,
    interval_jet_miss: f64,
    n: usize,
}

fn up(slot: &mut f64, x: f64) {
    if x.is_nan() || x > *slot {
        *slot = x;
    }
}

struct Pose {
    kind: Kind,
    curve: geom::Curve3<f64>,
    stored_at: Point3<f64>,
    surface: geom::Surface<f64>,
    a: f64,
    far: bool,
}

fn pose(rng: &mut Rng, kind: Kind, a: f64, far: bool) -> Pose {
    let n = rng.unit();
    let toward = rng.unit();
    let out = if rng.next() < 0.5 { 0.0 } else { 1e3 * a.max(1.0) };
    let at = Point3::new(
        out * rng.range(-1.0, 1.0),
        out * rng.range(-1.0, 1.0),
        out * rng.range(-1.0, 1.0),
    );
    let b = match kind {
        Kind::Circle | Kind::RoundArc => a,
        _ => a * rng.range(0.05, 1.0),
    };
    let size = geom_core::Size::fixture;
    let curve = match kind {
        Kind::Circle => geom::Curve3::circle(at, n, size(a), toward),
        Kind::EllipseCentre => {
            geom::Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(at, n, toward), size(a), size(b)))
        }
        Kind::EllipseArc | Kind::RoundArc => {
            geom::Curve3::Ellipse(geom::Ellipse::anchored(at, n, toward, size(a), size(b)))
        }
    };
    // The torus: crossing the carrier beside a point of it (near), or
    // standing some carrier sizes off (far).
    let big = a.min(1.0) * rng.range(0.5, 2.0);
    let small = big * rng.range(0.02, 0.9);
    let t = if matches!(kind, Kind::EllipseArc | Kind::RoundArc) {
        rng.range(-1e-3, 1e-3) / a.max(1.0)
    } else {
        rng.range(0.0, TAU)
    };
    let on = curve.eval(t);
    let dir = rng.unit();
    let off = if far {
        rng.range(2.0, 50.0) * a
    } else {
        big + small * rng.range(-0.5, 0.5)
    };
    let center = on + dir * off;
    let surface =
        crate::curve_face::conic_oracle::torus(center, rng.unit(), big, small, geom_core::Tol::witness());
    Pose {
        kind,
        curve,
        stored_at: at,
        surface,
        a,
        far,
    }
}

fn conic_of<T: Real>(c: &geom::Curve3<T>) -> &dyn Conic<T> {
    match c {
        geom::Curve3::Circle(c) => c,
        geom::Curve3::Ellipse(e) => e,
        _ => unreachable!(),
    }
}

fn torus_of<T: Real>(s: &geom::Surface<T>) -> (geom::Line<T>, T, T) {
    let geom::Surface::Torus { frame, ring, .. } = *s else {
        unreachable!()
    };
    (
        geom::Line {
            origin: frame.origin(),
            dir: frame.axis_unit(),
        },
        ring.major_radius(),
        ring.minor_radius(),
    )
}

fn thetas(kind: Kind) -> Vec<f64> {
    let mut v: Vec<f64> = (0..64).map(|i| f64::from(i) * TAU / 64.0).collect();
    if matches!(kind, Kind::EllipseArc | Kind::RoundArc) {
        v.extend([1e-12, -1e-9, 3e-7, -2e-5, 1e-3, -0.04, 0.3]);
    }
    v
}

#[test]
fn review_9167_form_and_jet_against_the_exact_polynomial() {
    let mut rng = Rng(seed());
    let mut table: BTreeMap<(Kind, bool, i32), Worst> = BTreeMap::new();
    let mut fails: Vec<String> = Vec::new();
    let per: usize = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    for kind in [Kind::Circle, Kind::EllipseCentre, Kind::EllipseArc, Kind::RoundArc] {
        for decade in -2..=9 {
            for far in [false, true] {
                for _ in 0..per {
                    let a = 10f64.powi(decade) * rng.range(1.0, 3.0);
                    let p = pose(&mut rng, kind, a, far);
                    let conic = conic_of(&p.curve);
                    let (line, big, small) = torus_of(&p.surface);
                    let (sa, sb) = conic.semi_axes();
                    let phase = if matches!(kind, Kind::EllipseArc | Kind::RoundArc) {
                        (1.0, 0.0)
                    } else {
                        (0.0, 0.0)
                    };
                    let (u, v) = (d3(conic.u_ref()), d3(conic.v_ref()));
                    let stored = Stored {
                        d: core::array::from_fn(|i| {
                            Dy::of([p.stored_at.x, p.stored_at.y, p.stored_at.z][i])
                                .sub(&Dy::of([line.origin.x, line.origin.y, line.origin.z][i]))
                        }),
                        uu: core::array::from_fn(|i| u[i].mul(&Dy::of(sa))),
                        vv: core::array::from_fn(|i| v[i].mul(&Dy::of(sb))),
                        phase,
                        axis: d3(line.dir.get()),
                        big,
                        small,
                    };
                    let form = crate::conic_torus_form(conic, line, big, small);
                    let floor = 2.0 * small * (big - small) * (big + small);
                    let (second, rest) = form.degree_two();
                    let fi = Interval::from_f64;
                    let curve_i = p.curve.map_scalar(geom_core::lift::Stated(fi));
                    let surface_i = p.surface.map_scalar(geom_core::lift::Stated(&fi));
                    let conic_i = conic_of(&curve_i);
                    let (line_i, big_i, small_i) = torus_of(&surface_i);
                    let form_i = crate::conic_torus_form(conic_i, line_i, big_i, small_i);
                    let w = table.entry((kind, far, decade)).or_default();
                    w.n += 1;
                    let what = format!("{kind:?} a={a:.3e} far={far} R={big:.3e} r={small:.3e}");
                    for t in thetas(kind) {
                        let (truth, s0, h0) = stored.jets(t);
                        let ratio = |got: Rounded<f64>, want: &Dy| {
                            let miss = Dy::of(got.value).sub(want).to_f64().abs();
                            if miss == 0.0 { 0.0 } else { miss / got.error }
                        };
                        let fj = form.f.jet_at(t);
                        let r = ratio(form.f.value_at(t), &truth[0]);
                        up(&mut w.value, r);
                        if !(r <= 1.0) {
                            fails.push(format!("{what} t={t}: value_at spends {r}"));
                        }
                        // The whole-turn noise the ellipse door meters by.
                        let miss = Dy::of(fj[0].value).sub(&truth[0]).to_f64().abs();
                        up(&mut w.turn_noise, miss / form.f.noise());
                        let jet = crate::conic_torus_jet(conic, line, big, small, t);
                        for k in 0..4 {
                            let (rf, rj) = (ratio(fj[k], &truth[k]), ratio(jet[k], &truth[k]));
                            up(&mut w.form_jet, rf);
                            up(&mut w.jet, rj);
                            if !(rf <= 1.0) {
                                fails.push(format!("{what} t={t}: F.jet_at[{k}] spends {rf}"));
                            }
                            if !(rj <= 1.0) {
                                fails.push(format!(
                                    "{what} t={t}: conic_torus_jet[{k}] spends {rj} (value {} ± {}, truth {})",
                                    jet[k].value, jet[k].error, truth[k].to_f64()
                                ));
                            }
                        }
                        up(&mut w.jet_err_over_form_err, jet[0].error / fj[0].error);
                        up(&mut w.jet_err_metres, jet[0].error / floor);
                        if kind == Kind::Circle {
                            let v2 = second.value_at(t);
                            let miss = Dy::of(v2.value).sub(&truth[0]).to_f64().abs();
                            up(&mut w.rest, miss / (rest + v2.error));
                            up(&mut w.ladder_noise, miss / (second.noise() + rest));
                            let f4 = truth[4].to_f64().abs();
                            up(&mut w.fourth, f4 / (second.fourth_bound() + 256.0 * rest));
                            if !(miss <= rest + v2.error) {
                                fails.push(format!("{what} t={t}: |F − F₂| {miss:e} past rest {rest:e} + {:e}", v2.error));
                            }
                            if !(miss <= second.noise() + rest) {
                                fails.push(format!("{what} t={t}: |F − F₂| {miss:e} past the ladder noise"));
                            }
                            if !(f4 <= second.fourth_bound() + 256.0 * rest) {
                                fails.push(format!("{what} t={t}: |F⁗| {f4:e} past its bound"));
                            }
                        } else {
                            let f4 = truth[4].to_f64().abs();
                            up(&mut w.fourth, f4 / form.f.fourth_bound());
                            if !(f4 <= form.f.fourth_bound()) {
                                fails.push(format!("{what} t={t}: |F⁗| {f4:e} past fourth_bound"));
                            }
                        }
                        // 2r·Q ≤ f_per_metre_hi, Q = S + R² − r² + 2Rρ.
                        let (s0, h0) = (s0.to_f64(), h0.to_f64());
                        let rho = (s0 - h0 * h0).max(0.0).sqrt();
                        let q = s0 + big * big - small * small + 2.0 * big * rho;
                        up(&mut w.per_metre, 2.0 * small * q / form.f_per_metre_hi);
                        if !(2.0 * small * q <= form.f_per_metre_hi) {
                            fails.push(format!("{what} t={t}: 2rQ {:e} past f_per_metre_hi {:e}", 2.0 * small * q, form.f_per_metre_hi));
                        }
                        // Interval: the enclosure holds the exact value.
                        let ti = fi(t);
                        let vi = form_i.f.value_at(ti);
                        let (lo, hi) = (vi.lower_end().lo(), vi.upper_end().hi());
                        let out = Dy::of(lo).sub(&truth[0]).to_f64().max(truth[0].sub(&Dy::of(hi)).to_f64());
                        up(&mut w.interval_miss, out / (hi - lo).max(f64::MIN_POSITIVE));
                        if out > 0.0 {
                            fails.push(format!("{what} t={t}: Interval value_at [{lo:e}, {hi:e}] misses the truth by {out:e}"));
                        }
                        let ji = crate::conic_torus_jet(conic_i, line_i, big_i, small_i, ti);
                        for k in 0..4 {
                            let (lo, hi) = (ji[k].lower_end().lo(), ji[k].upper_end().hi());
                            let out = Dy::of(lo).sub(&truth[k]).to_f64().max(truth[k].sub(&Dy::of(hi)).to_f64());
                            up(&mut w.interval_jet_miss, out / (hi - lo).max(f64::MIN_POSITIVE));
                            if out > 0.0 {
                                fails.push(format!("{what} t={t}: Interval jet[{k}] [{lo:e}, {hi:e}] misses the truth by {out:e}"));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("kind far decade n | value formjet jet | rest ladder fourth permetre turnnoise | jeterr/formerr jeterr[m] | ivl ivljet");
    for ((kind, far, decade), w) in &table {
        println!(
            "{kind:?} {far} 1e{decade} {} | {:.3} {:.3} {:.3} | {:.3} {:.3} {:.3e} {:.3} {:.3} | {:.2e} {:.2e} | {:.2e} {:.2e}",
            w.n, w.value, w.form_jet, w.jet, w.rest, w.ladder_noise, w.fourth, w.per_metre, w.turn_noise,
            w.jet_err_over_form_err, w.jet_err_metres, w.interval_miss, w.interval_jet_miss
        );
    }
    println!("{} failures", fails.len());
    for f in fails.iter().take(60) {
        println!("FAIL {f}");
    }
    assert!(fails.is_empty());
}
