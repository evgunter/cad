//! Review harness: leaning pairs of ARCS, band-sized circles, and boxes about
//! circles through each other's centres. Not for merging.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::test_support::RawEnds;
use geom_core::{Band, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz;

use super::{Span, meet};

const Z: f64 = 1e-9;
const E: f64 = 1e-8;

#[derive(Clone, Copy, Debug)]
struct Conic {
    at: [f64; 3],
    half: (f64, f64),
    lean: f64,
    to: f64,
}

impl Conic {
    fn axes(&self) -> [Vec3<f64>; 3] {
        let out = Vec3::new(self.to.cos(), self.to.sin(), 0.0);
        let up = Vec3::new(0.0, 0.0, 1.0);
        let (s, c) = self.lean.sin_cos();
        let (axis, x) = (out * s + up * c, out * c - up * s);
        [axis, x, axis.cross(x)]
    }
    fn point(&self, t: f64) -> Point3<f64> {
        let [_, x, y] = self.axes();
        Point3::new(self.at[0], self.at[1], self.at[2])
            + x * (self.half.0 * t.cos())
            + y * (self.half.1 * t.sin())
    }
    fn curve<T: Real>(&self) -> Curve3<T> {
        let k = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let [axis, x, _] = self.axes();
        let at = Point3::new(k(self.at[0]), k(self.at[1]), k(self.at[2]));
        let frame = Frame::new(at, v(axis), v(x));
        let (a, b) = self.half;
        if a == b {
            Curve3::Circle(Circle::new(frame, Size::fixture(k(a))))
        } else {
            Curve3::Ellipse(Ellipse::new(
                frame,
                Size::fixture(k(a)),
                Size::fixture(k(b)),
            ))
        }
    }
}

type Arc = (f64, f64);
type Read = Option<(usize, Vec<Point3<f64>>)>;

fn both<T: StoresFoot>(l: (&Conic, Arc), s: (&Conic, Arc), mid: fn(T) -> f64) -> [Read; 2] {
    let (a, b) = (l.0.curve::<T>(), s.0.curve::<T>());
    let k = |(x, y): Arc| (T::from_f64(x), T::from_f64(y));
    let (a, b) = (Span::new(&a, k(l.1)), Span::new(&b, k(s.1)));
    let band = Band::new(Z, E).unwrap();
    [(&a, &b), (&b, &a)].map(|(a, b)| {
        let m = meet(a, b, band).ok()?;
        if m.shared.is_some() {
            return None;
        }
        let p = m
            .points
            .iter()
            .map(|m| Point3::new(mid(m.point.x), mid(m.point.y), mid(m.point.z)));
        Some((m.points.len(), p.collect()))
    })
}

/// A draw: the large conic, the small one near its rim at a place `kind` picks.
fn draw(rng: &mut fuzz::Rng) -> (Conic, Conic) {
    let r = 10f64.powf(rng.range(-1.0, 1.0));
    let q = 10f64.powf(rng.range(-6.5, -1.0)) * r;
    let half = |rng: &mut fuzz::Rng, a: f64| match rng.below(3) {
        0 => (a, a),
        1 => (a, a * rng.range(0.3, 0.99)),
        _ => (a, a * 10f64.powf(rng.range(-2.0, -0.5))),
    };
    let lh = if rng.below(2) == 0 {
        (r, r)
    } else {
        half(rng, r)
    };
    let sh = if rng.below(2) == 0 {
        (q, q)
    } else {
        half(rng, q)
    };
    let phi = match rng.below(4) {
        0 => 0.0,
        1 => PI / 2.0,
        2 => PI,
        _ => rng.range(0.0, TAU),
    };
    let (x, y) = (lh.0 * phi.cos(), lh.1 * phi.sin());
    let n = (x / lh.0.powi(2), y / lh.1.powi(2));
    let l = n.0.hypot(n.1);
    let off = rng.range(-1.2, 1.2) * if rng.below(2) == 0 { sh.0 } else { sh.1 };
    let large = Conic {
        at: [0.0; 3],
        half: lh,
        lean: 0.0,
        to: 0.0,
    };
    let small = Conic {
        at: [x + off * n.0 / l, y + off * n.1 / l, 0.0],
        half: sh,
        lean: (rng.range(-0.95, 0.95) * Z / q).clamp(-0.1, 0.1),
        to: rng.range(0.0, TAU),
    };
    (large, small)
}

/// The rim's signed distance to first order.
fn off(large: &Conic, p: Point3<f64>) -> f64 {
    let (a, b) = large.half;
    let (x, y) = (p.x / a, p.y / b);
    0.5 * (x.hypot(y) - 1.0) * (x.hypot(y) + 1.0) / (x / a).hypot(y / b)
}

/// The crossings, `(t on small, t on large, point)`, where each side of the
/// rim between them is reached past `1.5 E`; `None` where that is not so.
fn crossings(large: &Conic, small: &Conic) -> Option<Vec<(f64, f64, Point3<f64>)>> {
    const N: u32 = 720;
    let at = |i: u32| f64::from(i) * TAU / f64::from(N);
    let f: Vec<f64> = (0..=N).map(|i| off(large, small.point(at(i)))).collect();
    let roots: Vec<u32> = (0..N)
        .filter(|&i| (f[i as usize] < 0.0) != (f[i as usize + 1] < 0.0))
        .collect();
    if roots.is_empty() {
        return None;
    }
    // Each run of one sign reaches past the escalation.
    let k = roots.len();
    for j in 0..k {
        let (from, to) = (
            roots[j] + 1,
            roots[(j + 1) % k] + if j + 1 == k { N } else { 0 },
        );
        let most = (from..=to)
            .map(|i| f[(i % N) as usize].abs())
            .fold(0.0, f64::max);
        if most < 1.5 * E {
            return None;
        }
    }
    let out: Vec<_> = roots
        .iter()
        .map(|&i| {
            let (mut lo, mut hi) = (at(i), at(i + 1));
            let neg = f[i as usize] < 0.0;
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if (off(large, small.point(m)) < 0.0) == neg {
                    lo = m
                } else {
                    hi = m
                }
            }
            let p = small.point(lo);
            (lo, (p.y / large.half.1).atan2(p.x / large.half.0), p)
        })
        .collect();
    // Two nearer than the escalation ring as one meeting.
    let apart = |j: usize| (out[j].2 - out[(j + 1) % k].2).norm() > 3.0 * E;
    (0..k).all(apart).then_some(out)
}

/// An arc with an end about `d` metres from the crossing at `t`, or whole.
fn arc(rng: &mut fuzz::Rng, k: &Conic, t: f64) -> Arc {
    if rng.below(5) == 0 {
        return (0.0, TAU);
    }
    let speed = (k.half.0 * t.sin()).hypot(k.half.1 * t.cos());
    let sign = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let d = match rng.below(4) {
        0 => 0.0,
        1 => 0.04 * Z * sign,
        _ => sign * 10f64.powf(rng.range(-8.5, -4.0)).min(0.3 * k.half.1),
    };
    let end = t + d / speed;
    let long = if rng.below(2) == 0 {
        rng.range(0.05, 0.99 * TAU)
    } else {
        (10f64.powf(rng.range(-7.0, 0.0)) / speed).clamp(1e-7, 0.99 * TAU)
    };
    if rng.below(2) == 0 {
        (end, end + long)
    } else {
        (end - long, end)
    }
}

/// Whether the crossing at `t` is surely a meeting of `k` over `arc`: past two
/// escalations inside it, or an end within `0.05 Z` of it.
fn surely(k: &Conic, arc: Arc, t: f64, p: Point3<f64>) -> bool {
    if arc.1 - arc.0 >= TAU {
        return true;
    }
    let near = [arc.0, arc.1].map(|e| (k.point(e) - p).norm());
    let near = near[0].min(near[1]);
    let into = (t - arc.0).rem_euclid(TAU) <= arc.1 - arc.0;
    near < 0.05 * Z || (into && near > 2.0 * E)
}

fn search<T: StoresFoot>(name: &str, n: usize, mid: fn(T) -> f64) {
    let mut rng = fuzz::start(name);
    let strict = std::env::var_os("REVIEW_COUNT").is_none();
    // By first: judged, answered, short.
    let mut t = [[0usize; 3]; 2];
    let mut kinds = [[0usize; 2]; 4];
    let mut far = [0f64; 2];
    let (mut with_two, mut shown) = (0, 0);
    for i in 0..n {
        let (large, small) = draw(&mut rng);
        let Some(xs) = crossings(&large, &small) else {
            continue;
        };
        let x = xs[rng.below(xs.len())];
        let y = xs[rng.below(xs.len())];
        let (al, asm) = (arc(&mut rng, &large, x.1), arc(&mut rng, &small, y.0));
        let truth = xs
            .iter()
            .filter(|(ts, tl, p)| surely(&large, al, *tl, *p) && surely(&small, asm, *ts, *p))
            .count();
        with_two += usize::from(truth >= 2);
        let kind = 2 * usize::from(large.half.0 != large.half.1)
            + usize::from(small.half.0 != small.half.1);
        for (j, got) in both::<T>((&large, al), (&small, asm), mid)
            .into_iter()
            .enumerate()
        {
            t[j][0] += 1;
            let Some((n, points)) = got else { continue };
            t[j][1] += 1;
            for p in points {
                let d = off(&large, p).hypot(p.z);
                far[j] = far[j].max(d / Z);
            }
            if n < truth {
                t[j][2] += 1;
                kinds[kind][j] += 1;
                if shown < 6 {
                    shown += 1;
                    println!(
                        "SHORT {i} first={j} {n} of {truth}: {large:?} {al:?} {small:?} {asm:?}"
                    );
                }
            }
        }
    }
    println!(
        "RESULT {name}: [judged, answered, short] large first {:?}, small first {:?}; two+ {with_two}; short by kind (cc,ce,ec,ee) {kinds:?}; farthest point {far:?} Z",
        t[0], t[1]
    );
    assert!(
        !strict || t[0][2] + t[1][2] == 0,
        "short; {}",
        fuzz::replay()
    );
}

#[test]
fn review_arcs_at_f64() {
    search::<f64>("review_arcs_at_f64", fuzz::scaled(500), |x| x);
}

#[test]
fn review_arcs_at_interval() {
    search::<Interval>("review_arcs_at_interval", fuzz::scaled(100), geom_core_mid);
}

fn geom_core_mid(x: Interval) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// A circle of about the band's own size, leaning by anything up to square to
/// the large one's plane, on its rim.
#[test]
fn review_band_sized_circles() {
    let large = Conic {
        at: [0.0; 3],
        half: (1.0, 1.0),
        lean: 0.0,
        to: 0.0,
    };
    let whole = (0.0, TAU);
    for q in [0.4e-9, 0.9e-9, 1.1e-9, 3e-9, 1e-8, 1.2e-8, 3e-8, 1e-7] {
        for lean in [
            0.0,
            0.01,
            0.1,
            0.5,
            1.0,
            1.4,
            1.57,
            PI / 2.0 - 1e-9,
            PI / 2.0,
        ] {
            for to in [0.0, 1.0] {
                let small = Conic {
                    at: [1.0, 0.0, 0.0],
                    half: (q, q),
                    lean,
                    to,
                };
                let say = |r: [Read; 2]| r.map(|r| r.map(|r| r.0));
                let f = say(both::<f64>((&large, whole), (&small, whole), |x| x));
                let i = say(both::<Interval>(
                    (&large, whole),
                    (&small, whole),
                    geom_core_mid,
                ));
                println!("BAND q={q:e} lean={lean:.4} to={to}: f64 {f:?} interval {i:?}");
            }
        }
    }
}

/// Boxes: what each order answers, line for line, to be compared between the
/// base's constant and the head's.
#[test]
fn review_boxes() {
    use geom_core::sym::with_session_rules;
    use geom_core::{ParamSymbol, Sym, SymBudget, SymRules};
    let mut rng = fuzz::Rng::from_seed(7);
    let band = Band::new(Z, E).unwrap();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for i in 0..fuzz::scaled(150) {
        let h = 10f64.powf(rng.range(-14.0, -1.0));
        let r = 10f64.powf(rng.range(-3.0, 1.0));
        // Through the other's centre, near it, or free.
        let d = match rng.below(3) {
            0 => r,
            1 => r + 10f64.powf(rng.range(-12.0, -6.0)),
            _ => r * rng.range(0.1, 2.0),
        };
        let q = if rng.below(2) == 0 {
            r
        } else {
            r * 10f64.powf(rng.range(-3.0, 0.0))
        };
        let (by, lean) = (
            rng.below(3),
            if rng.below(2) == 0 {
                0.0
            } else {
                0.9 * Z / r.max(q)
            },
        );
        let h = h * r;
        fn pair<T: StoresFoot>(p: [T; 3], lean: f64, band: Band) -> [String; 2] {
            let k = T::from_f64;
            let c = |x: T, r: T, lean: f64| {
                let (s, c) = (k(lean.sin()), k(lean.cos()));
                let f = Frame::new(
                    Point3::new(x, k(0.0), k(0.0)),
                    Vec3::new(s, k(0.0), c),
                    Vec3::new(c, k(0.0), k(0.0) - s),
                );
                Curve3::Circle(Circle::new(f, Size::fixture(r)))
            };
            let (a, b) = (c(k(0.0), p[0], lean), c(p[1], p[2], 0.0));
            let w = (T::zero(), k(TAU));
            let (a, b) = (Span::new(&a, w), Span::new(&b, w));
            [(&a, &b), (&b, &a)].map(|(a, b)| match meet(a, b, band) {
                Ok(m) => format!(
                    "Ok({}{})",
                    m.points.len(),
                    if m.shared.is_some() { "s" } else { "" }
                ),
                Err(e) => format!("Err({:?})", e.fault.kind()),
            })
        }
        let box_at = |j: usize, m: f64| {
            if j == by {
                Interval::from_bounds(m - h, m + h)
            } else {
                Interval::from_f64(m)
            }
        };
        let iv = pair([box_at(0, r), box_at(1, d), box_at(2, q)], lean, band);
        let (sym, _) = with_session_rules(budget, SymRules::shipped(), || {
            let o = |j: usize, m: f64| {
                let x = Sym::<Interval>::from_f64(m);
                if j == by {
                    x + Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-h, h), -h, h)
                } else {
                    x
                }
            };
            pair([o(0, r), o(1, d), o(2, q)], lean, band)
        });
        println!(
            "BOX {i} h={h:.2e} r={r:.2e} d-r={:.1e} q={q:.2e} by={by} lean={lean:.1e}: {iv:?} {sym:?}",
            d - r
        );
    }
}
