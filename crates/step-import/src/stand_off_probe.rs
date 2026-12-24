//! PR 10536 review: the certified distance against a dense read, over
//! random pairs, near-seam trims, thin ellipses and a spent budget.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::expect_used)]
use crate::stand_off::stand_off;
use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Size, Vec3};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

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

fn domain(c: &Curve3<f64>) -> (f64, f64) {
    match c {
        Curve3::Nurbs(n) => n.domain(),
        Curve3::Line(_) => (-4.0, 4.0),
        _ => (0.0, TAU),
    }
}

/// Stations of the built curve, and the least distance found from p.
struct Near<'a> {
    keep: usize,
    c: &'a Curve3<f64>,
    ts: Vec<f64>,
    ps: Vec<Point3<f64>>,
}
impl<'a> Near<'a> {
    fn fine(c: &'a Curve3<f64>) -> Self {
        Self {
            keep: 400,
            ..Self::on(c, 1500, 20_000)
        }
    }
    fn new(c: &'a Curve3<f64>, n: usize) -> Self {
        Self::on(c, n, 200)
    }
    fn on(c: &'a Curve3<f64>, n: usize, per_span: u32) -> Self {
        let (a, b) = domain(c);
        let mut ts: Vec<f64> = (0..=n)
            .map(|k| (a + (b - a) * k as f64 / n as f64).min(b))
            .collect();
        if let Curve3::Nurbs(s) = c {
            let k: Vec<f64> = s.knot_values().breakpoints().collect();
            ts.extend(k.windows(2).flat_map(|w| {
                (0..=per_span).map(move |i| {
                    (w[0] + (w[1] - w[0]) * f64::from(i) / f64::from(per_span)).min(w[1])
                })
            }));
            ts.sort_by(f64::total_cmp);
        }
        let ps = ts.iter().map(|&t| c.eval(t)).collect();
        Self { keep: 4, c, ts, ps }
    }
    fn dist(&self, p: Point3<f64>) -> f64 {
        let d: Vec<f64> = self.ps.iter().map(|q| q.distance(p)).collect();
        let mut idx: Vec<usize> = (0..d.len())
            .filter(|&i| (i == 0 || d[i] <= d[i - 1]) && (i + 1 == d.len() || d[i] <= d[i + 1]))
            .collect();
        idx.sort_by(|&a, &b| d[a].total_cmp(&d[b]));
        let mut best = f64::INFINITY;
        for &i in idx.iter().take(self.keep) {
            let (mut lo, mut hi) = (
                self.ts[i.saturating_sub(1)],
                self.ts[(i + 1).min(d.len() - 1)],
            );
            best = best.min(d[i]);
            for _ in 0..80 {
                let (x, y) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618);
                let (dx, dy) = (self.c.eval(x).distance(p), self.c.eval(y).distance(p));
                best = best.min(dx).min(dy);
                if dx < dy { hi = y } else { lo = x }
            }
        }
        best
    }
}
fn dense(p: &Curve3<f64>, (a, b): (f64, f64), near: &Near<'_>, n: usize) -> (f64, f64) {
    let mut ts: Vec<f64> = (0..=n)
        .map(|k| (a + (b - a) * k as f64 / n as f64).min(b))
        .collect();
    if let Curve3::Nurbs(s) = p {
        ts.extend(s.knot_values().breakpoints().filter(|&k| a < k && k < b));
    }
    ts.into_iter()
        .map(|t| (near.dist(p.eval(t)), t))
        .fold((0.0, a), |x, y| if y.0 > x.0 { y } else { x })
}

fn nurbs(k: Vec<f64>, p: usize, c: Vec<Point3<f64>>, w: Vec<f64>) -> Option<Curve3<f64>> {
    Some(Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(k, p).ok()?, c, w).ok()?,
    )))
}
fn random(r: &mut Rng) -> Option<Curve3<f64>> {
    let p = 1 + r.n(5);
    let spans = 1 + r.n(5);
    let scale = [1.0, 1e-3, 1e3, 1.0][r.n(4)];
    let off = [0.0, 0.0, 1e4, -7.0][r.n(4)];
    let mut x = off;
    let mut knots = vec![x; p + 1];
    for s in 0..spans {
        x += scale * [r.r(0.2, 1.0), 1e-4, 1.0][if r.u() < 0.8 { 0 } else { 1 + r.n(2) }];
        let m = if s + 1 == spans { p + 1 } else { 1 + r.n(p) };
        knots.extend(vec![x; m]);
    }
    let n = knots.len() - p - 1;
    let mut c = Vec::new();
    let mut last = Point3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0));
    for _ in 0..n {
        if r.u() > 0.15 {
            let s = [0.5, 0.5, 1e-3][r.n(3)];
            last = last + Vec3::new(r.r(-s, s), r.r(-s, s), r.r(-s, s));
        }
        c.push(last);
    }
    let rational = r.u() < 0.6;
    let w = (0..n)
        .map(|_| {
            if rational {
                10f64.powf(r.r(-1.5, 1.5))
            } else {
                1.0
            }
        })
        .collect();
    nurbs(knots, p, c, w)
}
/// The same net, each control moved up to `by`, on a re-scaled or
/// reversed parameter.
fn moved(r: &mut Rng, c: &Curve3<f64>, by: f64) -> Option<Curve3<f64>> {
    let Curve3::Nurbs(n) = c else { return None };
    let kv = n.knots_f64_interim();
    let (a, b) = n.domain();
    let back = r.u() < 0.5;
    let s = [1.0, 3.7, 1e-3][r.n(3)];
    let mut k: Vec<f64> = kv
        .knots()
        .iter()
        .map(|&k| if back { (a + b - k) * s } else { k * s })
        .collect();
    let mut ctl: Vec<Point3<f64>> = n
        .control()
        .iter()
        .map(|&q| q + Vec3::new(r.r(-by, by), r.r(-by, by), r.r(-by, by)))
        .collect();
    let mut w = n.weights().to_vec();
    if back {
        k.reverse();
        ctl.reverse();
        w.reverse();
    }
    nurbs(k, kv.degree(), ctl, w)
}
fn conic(r: &mut Rng) -> Curve3<f64> {
    let (c, x, z) = (
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    match r.n(3) {
        0 => Curve3::circle(c, z, Size::fixture(r.r(0.1, 2.0)), x),
        1 => Curve3::ellipse(
            c,
            z,
            Size::fixture(r.r(1.0, 2.0)),
            Size::fixture(10f64.powf(r.r(-4.0, 0.0))),
            x,
        )
        .unwrap(),
        _ => Curve3::Spiric {
            frame: geom::Frame::new(c, z, x),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
            offset: r.r(0.0, 1.95),
        },
    }
}

fn seeds() -> u64 {
    std::env::var("PROBE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200)
}

#[test]
#[ignore = "a review probe"]
fn fuzz() {
    let (mut below, mut loose, mut unsettled, mut slow, mut n) = (0, 0, 0, 0, 0);
    let mut worst = 0.0f64;
    let first = std::env::var("PROBE_FROM")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    for seed in first..first + seeds() {
        let mut r = Rng(seed * 7919 + 13);
        let r = &mut r;
        let Some(p) = random(r) else { continue };
        let kind = r.n(4);
        let by = 10f64.powf(r.r(-9.0, -1.0));
        let (p, b) = match kind {
            0 | 1 => {
                let Some(q) = moved(r, &p, by) else { continue };
                (p, q)
            }
            2 => {
                let Some(q) = random(r) else { continue };
                (p, q)
            }
            _ => (p, conic(r)),
        };
        let (a, z) = domain(&p);
        let (f0, f1) = if r.u() < 0.4 {
            (0.0, 1.0)
        } else {
            let x = r.u();
            let y = r.u();
            (x.min(y), x.max(y))
        };
        let trim = (a + (z - a) * f0, (a + (z - a) * f1).min(z));
        let zero = by * 10f64.powf(r.r(-1.0, 1.0));
        let at = std::time::Instant::now();
        let read = stand_off((&p, trim), &b, zero);
        let took = at.elapsed().as_secs_f64();
        n += 1;
        worst = worst.max(took);
        if took > 1.0 {
            slow += 1
        }
        let near = Near::new(&b, 1500);
        let (mut truth, mut t) = dense(&p, trim, &near, 300);
        if !(read.sup >= truth * (1.0 - 1e-9) - 1e-13) {
            // A miss of the sampler, on a weight's narrow turn, is no miss
            // of the bound: read again on a far finer net.
            (truth, t) = dense(&p, trim, &Near::fine(&b), 300);
        }
        if !(read.sup >= truth * (1.0 - 1e-9) - 1e-13) {
            // The place itself, and the worst place under a third reader:
            // Newton from every station.
            let third = |t: f64| {
                let q = p.eval(t);
                near.ts
                    .iter()
                    .map(|&s| b.eval(crate::stand_off::foot_from(&b, q, s)).distance(q))
                    .fold(f64::INFINITY, f64::min)
            };
            let all = (0..=300)
                .map(|k| (trim.0 + (trim.1 - trim.0) * f64::from(k) / 300.0).min(trim.1))
                .map(|t| (third(t).min(near.dist(p.eval(t))), t))
                .fold((0.0, 0.0), |x, y| if y.0 > x.0 { y } else { x });
            println!(
                "  third reader: {:e} there, worst {:e} at {}",
                third(t),
                all.0,
                all.1
            );
            below += 1;
            println!(
                "BELOW seed {seed} kind {kind} sup {:e} truth {truth:e} at {t} {read:?} zero {zero:e}",
                read.sup
            );
        }
        if !read.settled {
            unsettled += 1;
            println!(
                "unsettled seed {seed} kind {kind} {read:?} truth {truth:e} zero {zero:e} {took:.2}s"
            );
        } else if read.sup > truth * 1.05 + zero * 0.2 {
            loose += 1;
            println!("LOOSE seed {seed} kind {kind} {read:?} truth {truth:e} zero {zero:e}");
        }
    }
    println!(
        "n {n} below {below} loose {loose} unsettled {unsettled} slow {slow} worst {worst:.2}s"
    );
}

/// span_ders3 against divided values of an f64 rational evaluation: the
/// third derivative by differencing deriv2 inside a span.
#[test]
#[ignore = "a review probe"]
fn ders3() {
    use geom_core::Interval;
    use geom_core::interval::{certified_hi, certified_lo};
    use geom_core::scalar_map::Included as _;
    let mut bad = [0; 3];
    let mut n = 0;
    for seed in 0..seeds() {
        let mut r = Rng(seed * 104729 + 5);
        let Some(Curve3::Nurbs(c)) = random(&mut r) else {
            continue;
        };
        let ci: Curve3<Interval> = Curve3::Nurbs(c.clone()).included::<Interval>();
        let Curve3::Nurbs(ci) = ci else { continue };
        let ks: Vec<f64> = c.knot_values().breakpoints().collect();
        let i = r.n(ks.len() - 1);
        let (x, y) = (r.u(), r.u());
        let (lo, hi) = (
            ks[i] + (ks[i + 1] - ks[i]) * x.min(y),
            ks[i] + (ks[i + 1] - ks[i]) * x.max(y),
        );
        if !(lo < hi) {
            continue;
        }
        let Some(d) = ci.span_ders3(lo, hi) else {
            println!("none {seed}");
            continue;
        };
        n += 1;
        for k in 1..20 {
            let t = lo + (hi - lo) * f64::from(k) / 20.0;
            let h = (hi - lo) * 0.02;
            let at = |x: f64| Interval::from_bounds(x, x);
            let (x0, x1) = (at(t - h), at(t + h));
            // The mean of the third derivative between x0 and x1, enclosed.
            let third = (ci.deriv2(x1) - ci.deriv2(x0)) * (at(1.0) / (x1 - x0));
            for (j, v) in [ci.deriv(at(t)), ci.deriv2(at(t)), third]
                .into_iter()
                .enumerate()
            {
                for (g, e) in [(v.x, d[j].x), (v.y, d[j].y), (v.z, d[j].z)] {
                    if !(certified_hi(g) >= certified_lo(e) && certified_lo(g) <= certified_hi(e)) {
                        bad[j] += 1;
                        println!("OUT seed {seed} order {} {g:?} {e:?}", j + 1);
                    }
                }
            }
        }
    }
    println!("n {n} bad {bad:?}");
}

/// The first-order bound's reach is `(b − a)/2`, and the rounded middle of
/// a piece one ulp wide is one of its ends.
#[test]
#[ignore = "a review probe"]
fn a_piece_an_ulp_wide() {
    for base in [1.0f64, 1e8, 1e15] {
        for ulps in 1..6u32 {
            let lo = base;
            let hi = f64::from_bits(lo.to_bits() + u64::from(ulps));
            // a unit segment on [lo, hi], against a corner at its start
            let line = nurbs(
                vec![lo, lo, hi, hi],
                1,
                vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
                vec![1.0; 2],
            )
            .unwrap();
            let bent = nurbs(
                vec![0.0, 0.0, 1.0, 2.0, 2.0],
                1,
                vec![
                    Point3::new(0.0, 1.0, 0.0),
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(0.0, 0.0, 1.0),
                ],
                vec![1.0; 3],
            )
            .unwrap();
            let near = Near::new(&bent, 100);
            let (truth, _) = dense(&line, (lo, hi), &near, 4);
            println!(
                "base {base:e} ulps {ulps}: {:?} truth {truth:e}",
                stand_off((&line, (lo, hi)), &bent, 1e-6)
            );
        }
    }
}

/// Copies of long thin ellipses and near-touching spirics, printed forward
/// and back over many trims.
#[test]
#[ignore = "a review probe"]
fn thin() {
    let (c, x, z) = (
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let mut built: Vec<(String, Curve3<f64>)> = Vec::new();
    for b in [0.3, 1e-2, 1e-3, 1e-4, 1e-5] {
        built.push((
            format!("ellipse 1:{b:e}"),
            Curve3::ellipse(c, z, Size::fixture(1.0), Size::fixture(b), x).unwrap(),
        ));
    }
    for o in [
        0.0, 1.0, 1.999, 1.9999, 1.99999, 1.999999, 2.000001, 2.00001, 2.5, 2.999,
    ] {
        built.push((
            format!("spiric {o}"),
            Curve3::Spiric {
                frame: geom::Frame::new(c, z, x),
                ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                offset: o,
            },
        ));
    }
    for (what, on) in &built {
        let near = Near::new(on, 4000);
        for zero in [1e-6, 1e-8] {
            let (mut worst, mut uns, mut loose, mut below) = (0.0f64, 0, 0, 0);
            let mut r = Rng(77);
            for _ in 0..12 {
                let (t0, len) = (r.r(0.0, TAU), r.r(0.05, PI));
                // a degree-5-tight cubic copy, back or forward
                let back = r.u() < 0.5;
                let spans = 200;
                let h = len / f64::from(spans);
                let at = |s: f64| if back { t0 + len - s } else { t0 + s };
                let sg = if back { -1.0 } else { 1.0 };
                let (mut ctl, mut k) = (Vec::new(), vec![0.0; 4]);
                for i in 0..=spans {
                    let s = h * f64::from(i);
                    let (q, d) = on.ders1(at(s));
                    if i > 0 {
                        ctl.push(q - d * (sg * h / 3.0))
                    } else {
                        ctl.push(q)
                    }
                    if i < spans {
                        ctl.push(q + d * (sg * h / 3.0))
                    } else {
                        ctl.push(q)
                    }
                    if i > 0 && i < spans {
                        k.extend([s; 2])
                    }
                }
                let end = h * f64::from(spans);
                k.extend([end; 4]);
                let w = vec![1.0; ctl.len()];
                let Some(p) = nurbs(k, 3, ctl, w) else {
                    println!("{what} no copy");
                    continue;
                };
                let at = std::time::Instant::now();
                let read = stand_off((&p, (0.0, end)), on, zero);
                worst = worst.max(at.elapsed().as_secs_f64());
                let (truth, _) = dense(&p, (0.0, end), &near, 150);
                if !read.settled {
                    uns += 1;
                    println!("  {what} {zero:e} back {back} {read:?} truth {truth:e}");
                } else if read.sup > truth * 1.05 + zero * 0.2 {
                    loose += 1;
                    println!(
                        "  LOOSE {what} {zero:e} t0 {t0} len {len} back {back} {read:?} truth {truth:e}"
                    );
                }
                if read.sup < truth * (1.0 - 1e-9) - 1e-14 {
                    below += 1;
                    println!("  BELOW {what} {read:?} truth {truth:e}");
                }
            }
            println!(
                "{what} zero {zero:e}: unsettled {uns} loose {loose} below {below} worst {worst:.2}s"
            );
        }
    }
}

/// The budget: printed copies of many spans against splines of many spans,
/// at a fine band.
#[test]
#[ignore = "a review probe"]
fn cost() {
    let wave = |t: f64| Point3::new(t, (3.0 * t).sin(), (2.0 * t).cos());
    let make = |spans: u32, off: f64| {
        let len = 10.0;
        let h = len / f64::from(spans);
        let (mut ctl, mut k) = (Vec::new(), vec![0.0; 4]);
        for i in 0..=spans {
            let s = h * f64::from(i);
            let q = wave(s) + Vec3::new(0.0, 0.0, off);
            let d = Vec3::new(1.0, 3.0 * (3.0 * s).cos(), -2.0 * (2.0 * s).sin());
            if i > 0 {
                ctl.push(q - d * (h / 3.0))
            } else {
                ctl.push(q)
            }
            if i < spans {
                ctl.push(q + d * (h / 3.0))
            } else {
                ctl.push(q)
            }
            if i > 0 && i < spans {
                k.extend([s; 2])
            }
        }
        k.extend([len; 4]);
        let w = vec![1.0; ctl.len()];
        nurbs(k, 3, ctl, w).unwrap()
    };
    for (a, b, zero) in [
        (100, 130, 1e-9),
        (100, 130, 1e-6),
        (400, 530, 1e-6),
        (1000, 1300, 1e-6),
        (1000, 1300, 1e-9),
        (3000, 3700, 1e-9),
        (5000, 5000, 1e-6),
    ] {
        let (p, q) = (make(a, 0.0), make(b, 0.0));
        let at = std::time::Instant::now();
        let read = stand_off((&p, (0.0, 10.0)), &q, zero);
        println!(
            "{a} on {b} at {zero:e}: {read:?} {:.2}s",
            at.elapsed().as_secs_f64()
        );
    }
}

/// Ordinary splines (cubic, simple even knots) against themselves with each
/// control moved by at most 1e-7: a settled reading past 1e-6 m is a foot
/// on the wrong stretch.
#[test]
#[ignore = "a review probe"]
fn ordinary() {
    for (what, weight) in [
        ("polynomial", 0.0),
        ("weights 1/2..2", 0.3),
        ("weights 1/10..10", 1.0),
    ] {
        let (mut n, mut wrong, mut unsettled) = (0, 0, 0);
        for seed in 0..seeds() {
            let mut r = Rng(seed * 31337 + 3);
            let spans = 2 + r.n(8);
            let mut k = vec![0.0; 4];
            k.extend((1..spans).map(|i| i as f64));
            k.extend(vec![spans as f64; 4]);
            let count = k.len() - 4;
            let mut q = Point3::new(0.0, 0.0, 0.0);
            let c: Vec<_> = (0..count)
                .map(|_| {
                    q = q + Vec3::new(r.r(-0.5, 0.5), r.r(-0.5, 0.5), r.r(-0.5, 0.5));
                    q
                })
                .collect();
            let w: Vec<f64> = (0..count)
                .map(|_| 10f64.powf(r.r(-weight, weight)))
                .collect();
            let by = 1e-7;
            let moved: Vec<_> = c
                .iter()
                .map(|&q| q + Vec3::new(r.r(-by, by), r.r(-by, by), r.r(-by, by)))
                .collect();
            let (p, b) = (
                nurbs(k.clone(), 3, c, w.clone()).unwrap(),
                nurbs(k, 3, moved, w).unwrap(),
            );
            let trim = (0.0, spans as f64);
            let read = stand_off((&p, trim), &b, 1e-6);
            n += 1;
            if read.sup > 1e-6 {
                if read.settled {
                    wrong += 1
                } else {
                    unsettled += 1
                }
                if wrong + unsettled <= 9 && weight == 0.0 {
                    let near = Near::new(&b, 800);
                    let far: Vec<(f64, f64, f64, f64)> = (0..=1000)
                        .filter_map(|i| {
                            let t = trim.1 * f64::from(i) / 1000.0;
                            let s = crate::stand_off::foot_on(&b, p.eval(t), t);
                            let d = b.eval(s).distance(p.eval(t));
                            (d > 1e-6).then(|| (t, s, d, near.dist(p.eval(t))))
                        })
                        .collect();
                    let q = far.first().map(|f| {
                        (
                            b.deriv(f.0).norm(),
                            b.deriv(f.1).norm(),
                            b.deriv2(f.0).norm(),
                        )
                    });
                    println!(
                        "    foot_on wrong at {} of 1001 places: first {:?} last {:?} (t, foot, its distance, true); speeds, bend {q:?}; ends apart {:e}",
                        far.len(),
                        far.first(),
                        far.last(),
                        p.eval(0.0).distance(p.eval(trim.1))
                    );
                    let same = (0..=4000)
                        .map(|i| trim.1 * f64::from(i) / 4000.0)
                        .map(|t| p.eval(t).distance(b.eval(t)))
                        .fold(0.0, f64::max);
                    println!("  {what} seed {seed}: {read:?} same-parameter gap {same:e}");
                }
            }
        }
        println!(
            "{what}: {n} pairs read at 1e-6 m: {wrong} refused settled, {unsettled} unsettled"
        );
    }
}
