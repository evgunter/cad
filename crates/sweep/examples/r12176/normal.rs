//! Claim 1: the pole's normal against normals sampled beside it.
use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn to(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}

/// Basis and derivative by the plain recursion, no kernel code.
fn basis(knots: &[f64], p: usize, i: usize, t: f64) -> f64 {
    if p == 0 {
        let last = *knots.last().unwrap();
        return f64::from(u8::from(
            (knots[i] <= t && t < knots[i + 1])
                || (t == last && knots[i] < last && knots[i + 1] == last),
        ));
    }
    let f = |a: f64, b: f64| if b == 0.0 { 0.0 } else { a / b };
    f(t - knots[i], knots[i + p] - knots[i]) * basis(knots, p - 1, i, t)
        + f(knots[i + p + 1] - t, knots[i + p + 1] - knots[i + 1]) * basis(knots, p - 1, i + 1, t)
}
fn dbasis(knots: &[f64], p: usize, i: usize, t: f64) -> f64 {
    let f = |b: f64, n: f64| if b == 0.0 { 0.0 } else { p as f64 * n / b };
    f(knots[i + p] - knots[i], basis(knots, p - 1, i, t))
        - f(
            knots[i + p + 1] - knots[i + 1],
            basis(knots, p - 1, i + 1, t),
        )
}

/// `S_u × S_v` at `(u, v)`, unit, by the plain rational rule.
fn normal(
    ku: &[f64],
    pu: usize,
    kv: &[f64],
    pv: usize,
    net: &[Vec<([f64; 3], f64)>],
    u: f64,
    v: f64,
) -> Vec3<f64> {
    let nu = ku.len() - pu - 1;
    let nv = kv.len() - pv - 1;
    let (mut s, mut su, mut sv) = ([0.0; 4], [0.0; 4], [0.0; 4]);
    let pole = net[0][0].0;
    for i in 0..nu {
        for j in 0..nv {
            let (p, w) = net[i][j];
            let h = [
                (p[0] - pole[0]) * w,
                (p[1] - pole[1]) * w,
                (p[2] - pole[2]) * w,
                w,
            ];
            let (a, b) = (basis(ku, pu, i, u), basis(kv, pv, j, v));
            let (da, db) = (dbasis(ku, pu, i, u), dbasis(kv, pv, j, v));
            for k in 0..4 {
                s[k] += a * b * h[k];
                su[k] += da * b * h[k];
                sv[k] += a * db * h[k];
            }
        }
    }
    let d = |g: [f64; 4]| {
        Vec3::new(
            (g[0] * s[3] - s[0] * g[3]) / (s[3] * s[3]),
            (g[1] * s[3] - s[1] * g[3]) / (s[3] * s[3]),
            (g[2] * s[3] - s[2] * g[3]) / (s[3] * s[3]),
        )
    };
    d(su).cross(d(sv)).normalize()
}

pub fn run(args: &[String]) {
    let n: usize = args[0].parse().unwrap();
    let seed: u64 = args[1].parse().unwrap();
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let mut tally = std::collections::BTreeMap::<(usize, &str), (u32, f64)>::new();
    let mut bad = 0;
    for case in 0..n {
        let pu = 1 + r.pick(4);
        let runs = r.pick(3);
        let mut ku = vec![0.0; pu + 1];
        let mut inner: Vec<f64> = (0..runs)
            .map(|_| match r.pick(3) {
                0 => r.to(1e-9, 1e-3),
                1 => 1.0 - r.to(1e-9, 1e-3),
                _ => r.to(0.1, 0.9),
            })
            .collect();
        inner.sort_by(f64::total_cmp);
        inner.dedup();
        for k in &inner {
            for _ in 0..1 + r.pick(pu) {
                ku.push(*k);
            }
        }
        ku.extend(vec![1.0; pu + 1]);
        let nu = ku.len() - pu - 1;
        let pv = 1 + r.pick(3);
        let first = if r.pick(3) == 0 {
            10f64.powf(r.to(-6.0, -2.0))
        } else {
            0.5
        };
        let mut kv = vec![0.0; pv + 1];
        kv.push(first);
        kv.extend(vec![1.0; pv + 1]);
        let nv = kv.len() - pv - 1;
        // The second row: a turn, laid in azimuth, near a half and past it.
        let kind = r.pick(8);
        let turn = match kind {
            0 => r.to(0.2, 1.8),
            1 => 2.0 + r.to(-1e-3, 1e-3),
            2 => 2.0 + r.to(-1.0, 1.0) * 1e3 * eps,
            3 => r.to(2.0, 4.0),
            4 => 4.0,
            5 => r.to(0.2, 3.0),
            6 => r.to(0.2, 1.8),
            _ => r.to(0.1, 4.0),
        };
        let rise = match kind {
            6 => [0.3, 1e-3, 20.0 * eps, 5.0 * eps, 2.0 * eps, 0.5 * eps][r.pick(6)],
            _ => 0.0,
        };
        let spread = if r.pick(2) == 0 { 0.0 } else { r.to(1.0, 6.0) };
        let mut q: Vec<f64> = (0..nu).map(|i| turn * i as f64 / (nu - 1) as f64).collect();
        if kind == 5 {
            // jitter that may fold back
            let amp = [0.3, 1.0, 1.02, 1.5][r.pick(4)] * turn / (nu - 1) as f64;
            for x in &mut q {
                *x += r.to(-amp, amp);
            }
        }
        if kind == 7 && nu > 2 {
            let k = 1 + r.pick(nu - 2);
            q[k] = q[k - 1] + [0.0, eps, -eps, 5.0 * eps, 1e-4, -1e-4][r.pick(6)];
        }
        let dir = if r.pick(2) == 0 { 1.0 } else { -1.0 };
        let radii: Vec<f64> = (0..nu).map(|_| 10f64.powf(r.to(-1.0, 0.3))).collect();
        let pole = [r.to(-3.0, 3.0), r.to(-3.0, 3.0), r.to(-3.0, 3.0)];
        let mut net = vec![vec![([0.0; 3], 1.0); nv]; nu];
        for i in 0..nu {
            for j in 0..nv {
                let w = 10f64.powf(r.to(-spread / 2.0, spread / 2.0));
                let (s, c) = (dir * q[i] * std::f64::consts::FRAC_PI_2).sin_cos();
                let p = match j {
                    0 => pole,
                    1 => [
                        pole[0] + radii[i] * c,
                        pole[1] + radii[i] * s,
                        pole[2] + rise,
                    ],
                    _ => {
                        let k = j as f64;
                        [
                            pole[0] + k * c + r.to(-0.3, 0.3),
                            pole[1] + k * s + r.to(-0.3, 0.3),
                            pole[2] + 0.5 * k + r.to(-0.3, 0.3),
                        ]
                    }
                };
                net[i][j] = (p, w);
            }
        }
        let knots = |k: &[f64], p| KnotVector::clamped(k.to_vec(), p).unwrap();
        let (points, weights): (Vec<_>, Vec<_>) = net
            .iter()
            .flatten()
            .map(|(p, w)| (Point3::new(p[0], p[1], p[2]), *w))
            .unzip();
        let s = NurbsSurface::new(knots(&ku, pu), knots(&kv, pv), points, weights).unwrap();
        let u0 = r.to(0.05, 0.95);
        // Four charts of one surface.
        let side = r.pick(4);
        let end = s.reversed_v().knot_values_v().domain().1;
        let (chart, at, flip) = match side {
            0 => (s.clone(), (u0, 0.0), 1.0),
            1 => (s.reversed_v(), (u0, end), -1.0),
            2 => (s.transposed(), (0.0, u0), -1.0),
            _ => (s.reversed_v().transposed(), (end, u0), 1.0),
        };
        let w = geom_brep::ChartWindow {
            u_min: 0.0,
            u_max: 1.0,
            v_min: 0.0,
            v_max: 1.0,
        };
        let base = Point3::new(pole[0], pole[1], pole[2]);
        let edge = |v: Vec3<f64>| {
            (
                UnitVec3::along(v),
                geom_brep::EdgeReach::of_chord(base, base + v),
            )
        };
        let ((a, ra), (b, rb)) = (edge(Vec3::unit_x()), edge(Vec3::unit_y()));
        let cover = geom::cover::Cover::net(chart.control().to_vec());
        let reach = geom_brep::ExtentBall::of_cover_from(cover.as_ref(), base).lever();
        let len = reach.length();
        let got = geom_brep::chart_normal_beside(
            &chart,
            geom_brep::FaceSense::ALONG,
            at,
            [&w, &w],
            ((a, b), geom_brep::sector_shape::CornerArm::of(ra, rb)),
            reach,
            band,
        );
        // The truth: how far the sampled limits are from each other.
        let mut seen: Vec<Vec3<f64>> = Vec::new();
        for k in 0..60 {
            let u = (k as f64 + 0.5) / 60.0;
            let v = args.get(2).map_or(1e-13, |s| s.parse().unwrap()) * first;
            let n = normal(&ku, pu, &kv, pv, &net, u, v) * flip;
            if n.x.is_finite() {
                seen.push(n);
            }
        }
        if seen.is_empty() {
            continue;
        }
        let worst = |n: Vec3<f64>| seen.iter().map(|m| (*m - n).norm()).fold(0.0, f64::max);
        let (word, off) = match got {
            Ok(n) => ("read", worst(n.vec())),
            Err(Ok(_)) => ("none", worst(seen[0])),
            Err(Err(_)) => ("in band", worst(seen[0])),
        };
        // A read normal may be off a sampled one by the band's turn, and by
        // the sampling's own.
        let allowed = 2.0 * band.escalate() / len + 1e-2;
        if word == "read" && off > allowed {
            bad += 1;
            if bad < 12 {
                println!(
                    "WRONG case {case} kind {kind} pu {pu} nu {nu} side {side} turn {turn} rise {rise:e} spread {spread} off {off:e} allowed {allowed:e} first {first:e} q {q:?} radii {radii:?} ku {ku:?}"
                );
            }
        }
        let e = tally.entry((kind, word)).or_insert((0, 0.0));
        e.0 += 1;
        e.1 = if word == "read" {
            e.1.max(off)
        } else if e.0 == 1 {
            off
        } else {
            e.1.min(off)
        };
    }
    println!("eps {eps:e} cases {n} wrong {bad}");
    for (k, v) in tally {
        println!(
            "  kind {} {}: {} ({} {:e})",
            k.0,
            k.1,
            v.0,
            if k.1 == "read" {
                "worst off"
            } else {
                "least turn"
            },
            v.1
        );
    }
}
