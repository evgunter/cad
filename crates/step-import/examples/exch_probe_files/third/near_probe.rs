//! Builds at 510d53c0dd as crates/geom/examples/near_probe.rs.
//! PR 10536 second look: `NearestOn`'s lower bound against points of the
//! curve known by their parameter, so that a bound past one is an error
//! and no sampler's miss; and `SpanDers` against interval evaluation.
#![allow(
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::expect_used,
    clippy::cast_precision_loss
)]
use geom::curves::SpanDers;
use geom::{Curve3, NearestOn, NurbsCurve3};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::scalar_map::Included as _;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point3, Size, Vec3};
use geom_core::work::{Allowed, Cap, Counted, Counter};
use std::f64::consts::TAU;
use std::sync::Arc;

fn few(tubes: usize) -> Counter {
    const FEW: Counted = Counted { name: "few", unit: "tubes" };
    Counter::new(Allowed::fixed(Cap::new(&FEW, tubes)))
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, k: usize) -> usize {
        ((self.u() * k as f64) as usize).min(k - 1)
    }
}
fn at(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}
fn nurbs(k: Vec<f64>, p: usize, c: Vec<Point3<f64>>, w: Vec<f64>) -> Option<Curve3<f64>> {
    let k = KnotVector::clamped(k, p).ok()?;
    Some(Curve3::Nurbs(Arc::new(NurbsCurve3::new(k, c, w).ok()?)))
}
/// Degree 1 to 9, spans from a scale down to 1e-6 of it or an ulp, repeated
/// knots, repeated and back-running controls, weights over up to 6 decades,
/// far origins, closed curves.
fn random(r: &mut Rng) -> Option<Curve3<f64>> {
    let p = 1 + r.n(9);
    let spans = 1 + r.n(12);
    let scale = [1.0, 1e-3, 1e3][r.n(3)];
    let mut x = [0.0, 0.0, 1e4, -7.0, 1.0][r.n(5)];
    let mut k = vec![x; p + 1];
    for s in 0..spans {
        let m = r.u();
        x = if m < 0.1 {
            f64::next_up(x)
        } else if m < 0.3 {
            x + scale * 1e-6
        } else {
            x + scale * r.r(0.1, 1.0)
        };
        let m = if s + 1 == spans { p + 1 } else { 1 + r.n(p) };
        k.extend(vec![x; m]);
    }
    let n = k.len() - p - 1;
    let far = [0.0, 0.0, 10.0, 1e3][r.n(4)];
    let mut q = Point3::new(far * r.r(-1.0, 1.0), far * r.r(-1.0, 1.0), far);
    let mut c: Vec<Point3<f64>> = Vec::new();
    for i in 0..n {
        let u = r.u();
        if u < 0.1 && i > 1 {
            q = c[i - 2];
        } else if u > 0.2 {
            let s = [0.5, 0.5, 1e-4, 5.0][r.n(4)];
            q = q + Vec3::new(r.r(-s, s), r.r(-s, s), r.r(-s, s));
        }
        c.push(q);
    }
    if r.u() < 0.2 {
        c[n - 1] = c[0];
    }
    let d = [0.0, 0.3, 1.5, 3.0][r.n(4)];
    let w = (0..n).map(|_| 10f64.powf(r.r(-d, d))).collect();
    nurbs(k, p, c, w)
}
fn conic(r: &mut Rng) -> Curve3<f64> {
    let far = [0.0, 1e3][r.n(2)];
    let c = Point3::new(far, -far, 0.3);
    let (x, z) = (Vec3::new(0.6, 0.8, 0.0), Vec3::new(0.0, 0.0, 1.0));
    match r.n(3) {
        0 => Curve3::circle(c, z, Size::fixture(r.r(0.01, 20.0)), x),
        1 => {
            let (a, b) = (r.r(1.0, 2.0), 10f64.powf(r.r(-6.0, 0.0)));
            Curve3::ellipse(c, z, Size::fixture(a), Size::fixture(b), x).unwrap()
        }
        _ => Curve3::Spiric {
            frame: geom::Frame::new(c, z, x),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
            offset: [r.r(0.0, 1.99), 1.999_999, 2.000_001, 2.5, 3.9][r.n(5)],
        },
    }
}
fn nearest(from: u64, n: u64) {
    let (mut asks, mut curves, mut bad, mut spent, mut wide) = (0, 0, 0, 0, 0);
    let mut slow = 0.0f64;
    for seed in from..from + n {
        let mut r = Rng(seed * 6007 + 1);
        let kind = r.n(4);
        let b = if kind == 3 {
            conic(&mut r)
        } else {
            match random(&mut r) {
                Some(b) => b,
                None => continue,
            }
        };
        curves += 1;
        let (d0, d1) = match &b {
            Curve3::Nurbs(n) => n.domain(),
            _ => (0.0, TAU),
        };
        let mut place = || (d0 + (d1 - d0) * r.u()).min(d1);
        let (x, y) = (place(), place());
        let window = (r.u() < 0.4 && x != y).then(|| (x.min(y), x.max(y)));
        let mut on = match window {
            Some(w) => NearestOn::over(&b, w),
            None => NearestOn::whole(&b),
        };
        let (lo, hi) = window.unwrap_or((d0, d1));
        let mut knots = vec![lo];
        if let Curve3::Nurbs(n) = &b {
            knots.extend(n.knot_values().breakpoints().filter(|&k| lo < k && k < hi));
        }
        knots.push(hi);
        for _ in 0..12 {
            // Anywhere, an end, a knot or beside one, or in a random span.
            let s = match r.n(4) {
                0 => r.r(lo, hi),
                1 => [lo, hi][r.n(2)],
                2 => {
                    let k = knots[r.n(knots.len())];
                    [k, f64::next_up(k), f64::next_down(k)][r.n(3)]
                }
                _ => {
                    let i = r.n(knots.len() - 1);
                    r.r(knots[i], knots[i + 1])
                }
            }
            .clamp(lo, hi);
            let q = b.eval(s);
            let e = [0.0, 1e-12, 1e-9, 1e-6, 1e-3, 1.0, 100.0][r.n(7)];
            let p = Point3::new(q.x + r.r(-e, e), q.y + r.r(-e, e), q.z + r.r(-e, e));
            if !p.x.is_finite() {
                continue;
            }
            let pi = Point3::new(at(p.x), at(p.y), at(p.z));
            let mut budget = few(if r.u() < 0.2 { 1 + r.n(300) } else { 100_000 });
            let near = (r.u() < 0.5).then(|| r.r(lo, hi));
            let within = 10f64.powf(r.r(-12.0, -3.0));
            let began = std::time::Instant::now();
            let got = on.nearest(pi, near, within, &mut budget);
            slow = slow.max(began.elapsed().as_secs_f64());
            asks += 1;
            let known = on.apart(pi, s).min(got.upper);
            if got.ran_out {
                spent += 1;
            } else if got.lower < got.upper * 0.9 - 1e-3 {
                wide += 1;
            }
            if got.lower > known {
                bad += 1;
                if bad <= 8 {
                    println!(
                        "PAST seed {seed} kind {kind} s {s:e} off {e:e}: {got:?} known {known:e} window {window:?}"
                    );
                }
            }
        }
    }
    println!(
        "nearest: {curves} curves {asks} asks, {bad} proofs past a known point; {spent} spent, {wide} wide, slowest {slow:.3} s"
    );
}
fn ders(from: u64, n: u64) {
    let (mut m, mut bad, mut none) = (0, [0; 3], 0);
    for seed in from..from + n {
        let mut r = Rng(seed * 104_729 + 5);
        let Some(Curve3::Nurbs(c)) = random(&mut r) else {
            continue;
        };
        let Curve3::Nurbs(ci) = Curve3::Nurbs(c.clone()).included::<Interval>() else {
            continue;
        };
        let ks: Vec<f64> = c.knot_values().breakpoints().collect();
        let mut ders = SpanDers::of(ci.as_ref().clone());
        for _ in 0..4 {
            let i = r.n(ks.len() - 1);
            let (x, y) = if r.u() < 0.2 {
                (0.0, 1.0)
            } else {
                (r.u(), r.u())
            };
            let g = |x: f64| (ks[i] + (ks[i + 1] - ks[i]) * x).min(ks[i + 1]);
            let (lo, hi) = (g(x.min(y)), g(x.max(y)));
            if !(lo < hi) {
                continue;
            }
            let Some(d) = ders.over(lo, hi) else {
                none += 1;
                continue;
            };
            m += 1;
            for k in 1..12 {
                let t = lo + (hi - lo) * f64::from(k) / 12.0;
                let h = (hi - lo) * 0.03;
                let (a, b) = (t - h, t + h);
                if !(lo < a && a < t && t < b && b < hi) {
                    continue;
                }
                let third = (ci.deriv2(at(b)) - ci.deriv2(at(a))) * (at(1.0) / (at(b) - at(a)));
                let read = [ci.deriv(at(t)), ci.deriv2(at(t)), third];
                for (j, v) in read.into_iter().enumerate() {
                    for (g, e) in [(v.x, d[j].x), (v.y, d[j].y), (v.z, d[j].z)] {
                        let meet = certified_hi(g) >= certified_lo(e)
                            && certified_lo(g) <= certified_hi(e);
                        if !meet {
                            bad[j] += 1;
                        }
                    }
                }
            }
        }
    }
    println!("span ders: {m} ranges, misses {bad:?}, declined {none}");
}
/// A span one ulp wide whose bulge no `f64` parameter names: its own Bezier
/// piece, whose middle `(0.05, 0.75, 0)` is known by hand.
fn ulp() {
    for base in [1.0f64, 3.0, 1e4] {
        for step in 0..3 {
            let a = (0..step).fold(base, |x, _| f64::next_up(x));
            let c = f64::next_up(a);
            let e = 2.0 * base;
            let k = vec![0.0, 0.0, 0.0, 0.0, a, a, a, c, c, c, e, e, e, e];
            let x = [-1.0, -0.7, -0.3, 0.0, 0.0, 0.1, 0.1, 0.101, 0.102, 0.103];
            let y = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
            let ctl = (0..10).map(|i| Point3::new(x[i], y[i], 0.0)).collect();
            let b = nurbs(k, 3, ctl, vec![1.0; 10]).unwrap();
            let p = Point3::new(at(0.05), at(0.75), at(0.0));
            let got = NearestOn::whole(&b).nearest(p, None, 1e-6, &mut few(100_000));
            let up = geom_core::mid_param(a, c) == c;
            println!(
                "ulp span at {a:?}, middle rounds up: {up}; the curve passes through p, proved {:e} off",
                got.lower
            );
        }
    }
}
/// A curve at rest at its start (its first `rest + 1` controls one point),
/// asked for that point as an import at `eps` asks it (`eps / 64`), under a
/// budget where `build::spline_param` gives none.
fn rest() {
    for (far, eps) in [
        (0.0, 1e-12),
        (1.0, 1e-12),
        (10.0, 1e-12),
        (100.0, 1e-12),
        (1.0, 1e-9),
        (100.0, 1e-9),
        (1e4, 1e-9),
    ] {
        for rest in [0usize, 1, 2, 4] {
            let start = Point3::new(far + 0.1, far * 0.7 + 0.3, 0.3);
            let ctl: Vec<_> = (0..10)
                .map(|i| {
                    let d = i as f64 - rest as f64;
                    if d <= 0.0 {
                        start
                    } else {
                        start + Vec3::new(0.1 * d, 0.05 * d * d, 0.0)
                    }
                })
                .collect();
            let k = [vec![0.0; 10], vec![1.0; 10]].concat();
            let b = nurbs(k, 9, ctl, vec![1.0; 10]).unwrap();
            for (what, t, ulps) in [
                ("start", 0.0, 1.0),
                ("start", 0.0, 8.0),
                ("start", 0.0, 64.0),
                ("near it", 0.013, 8.0),
            ] {
                let q = b.eval(t);
                let e = ulps * f64::EPSILON * far.max(1.0);
                let p = Point3::new(at(q.x - e), at(q.y + e), at(q.z + e));
                let began = std::time::Instant::now();
                let mut on = NearestOn::whole(&b);
                let mut budget = few(5_000_000);
                let got = on.nearest(p, None, eps / 64.0, &mut budget);
                let (work, took) = (budget.spent(), began.elapsed().as_secs_f64());
                if work > 20_000 {
                    println!(
                        "rest {rest} at {far:e} m, eps {eps:e}, {what} {ulps} ulps: work {work} in {took:.2} s, {got:?}"
                    );
                }
            }
        }
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("rest") {
        return rest();
    }
    let arg = |k: usize, or: u64| std::env::args().nth(k).map_or(or, |s| s.parse().unwrap());
    let (n, from) = (arg(1, 2000), arg(2, 0));
    if from == 0 {
        ulp();
    }
    ders(from, n);
    nearest(from, n);
}
