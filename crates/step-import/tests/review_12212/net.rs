//! The proof asked of nets, against a double-point search that shares no code with it.
use geom::{NurbsSurface, Surface};
use geom_core::scalar_map::Included;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point3};
use std::sync::Arc;
use std::time::Instant;

pub type P = [f64; 3];
#[derive(Clone, Debug)]
pub struct Net {
    pub pu: usize,
    pub pv: usize,
    pub ku: Vec<f64>,
    pub kv: Vec<f64>,
    pub nu: usize,
    pub nv: usize,
    pub c: Vec<P>,
    pub w: Vec<f64>,
}
pub fn uniform(n: usize, p: usize) -> Vec<f64> {
    let spans = n - p;
    let mut k = vec![0.0; p + 1];
    k.extend((1..spans).map(|i| i as f64 / spans as f64));
    k.extend(vec![1.0; p + 1]);
    k
}
fn find(k: &[f64], p: usize, n: usize, t: f64) -> usize {
    let mut s = p;
    while s + 1 < n && t >= k[s + 1] {
        s += 1;
    }
    s
}
fn basis(k: &[f64], p: usize, s: usize, t: f64) -> Vec<f64> {
    let mut b = vec![0.0; p + 1];
    b[0] = 1.0;
    for d in 1..=p {
        let mut saved = 0.0;
        for r in 0..d {
            let (hi, lo) = (k[s + r + 1], k[s + 1 + r - d]);
            let x = b[r] / (hi - lo);
            b[r] = saved + (hi - t) * x;
            saved = (t - lo) * x;
        }
        b[d] = saved;
    }
    b
}
impl Net {
    pub fn eval(&self, u: f64, v: f64) -> P {
        let (su, sv) = (
            find(&self.ku, self.pu, self.nu, u),
            find(&self.kv, self.pv, self.nv, v),
        );
        let (bu, bv) = (
            basis(&self.ku, self.pu, su, u),
            basis(&self.kv, self.pv, sv, v),
        );
        let mut h = [0.0; 4];
        for i in 0..=self.pu {
            for j in 0..=self.pv {
                let at = (su - self.pu + i) * self.nv + sv - self.pv + j;
                let w = bu[i] * bv[j] * self.w[at];
                for a in 0..3 {
                    h[a] += w * self.c[at][a];
                }
                h[3] += w;
            }
        }
        [h[0] / h[3], h[1] / h[3], h[2] / h[3]]
    }
    pub fn surf(&self) -> Option<NurbsSurface<f64>> {
        NurbsSurface::new(
            KnotVector::clamped(self.ku.clone(), self.pu).ok()?,
            KnotVector::clamped(self.kv.clone(), self.pv).ok()?,
            self.c
                .iter()
                .map(|p| Point3::new(p[0], p[1], p[2]))
                .collect(),
            self.w.clone(),
        )
        .ok()
    }
    pub fn about(mut self, axis: usize, a: f64) -> Self {
        let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
        for p in &mut self.c {
            let (x, y) = (p[i], p[j]);
            p[i] = a.cos() * x - a.sin() * y;
            p[j] = a.sin() * x + a.cos() * y;
        }
        self
    }
    pub fn turned(mut self) -> Self {
        // A rotation that lines nothing up with an axis.
        let (a, b, c) = (0.7f64, 0.4f64, 1.1f64);
        for p in &mut self.c {
            let [x, y, z] = *p;
            let (x, y) = (a.cos() * x - a.sin() * y, a.sin() * x + a.cos() * y);
            let (y, z) = (b.cos() * y - b.sin() * z, b.sin() * y + b.cos() * z);
            let (x, z) = (c.cos() * x - c.sin() * z, c.sin() * x + c.cos() * z);
            *p = [x, y, z];
        }
        self
    }
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn len(a: P) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

pub fn door(n: &Net) -> (bool, f64) {
    let s = Surface::Nurbs(Arc::new(n.surf().unwrap()));
    let t = Instant::now();
    (topo::review_one_sheet(&s), t.elapsed().as_secs_f64())
}

/// The least distance found between two places apart in the chart, by a grid and a descent.
/// `closed` wraps an axis. Returns (distance, places).
pub fn double_point(n: &Net, closed: [bool; 2], grid: usize, apart: f64) -> (f64, [f64; 4]) {
    let g = grid;
    let pt: Vec<P> = (0..=g)
        .flat_map(|i| (0..=g).map(move |j| (i, j)))
        .map(|(i, j)| n.eval(i as f64 / g as f64, j as f64 / g as f64))
        .collect();
    let at = |i: usize, j: usize| pt[i * (g + 1) + j];
    let gap1 = |a: f64, b: f64, c: bool| {
        let d = (a - b).abs();
        if c { d.min(1.0 - d) } else { d }
    };
    let far = |q: &[f64; 4]| gap1(q[0], q[2], closed[0]).max(gap1(q[1], q[3], closed[1]));
    // cell boxes
    let mut boxes = vec![];
    for i in 0..g {
        for j in 0..g {
            let c = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for p in c {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
            let d = len(sub(hi, lo)) * 0.15;
            for a in 0..3 {
                lo[a] -= d;
                hi[a] += d;
            }
            boxes.push((i, j, lo, hi));
        }
    }
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|&x, &y| boxes[x].2[0].total_cmp(&boxes[y].2[0]));
    let mut cand = vec![];
    for (k, &x) in order.iter().enumerate() {
        for &y in &order[k + 1..] {
            let (a, b) = (&boxes[x], &boxes[y]);
            if b.2[0] > a.3[0] {
                break;
            }
            if (1..3).any(|c| a.2[c] > b.3[c] || b.2[c] > a.3[c]) {
                continue;
            }
            let m = |i: usize| (i as f64 + 0.5) / g as f64;
            let q = [m(a.0), m(a.1), m(b.0), m(b.1)];
            if far(&q) < apart.max(2.5 / g as f64) {
                continue;
            }
            cand.push((len(sub(n.eval(q[0], q[1]), n.eval(q[2], q[3]))), q));
        }
    }
    cand.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best = (f64::INFINITY, [0.0; 4]);
    let take = 60.min(cand.len());
    let step = (cand.len() / 60).max(1);
    let seeds: Vec<[f64; 4]> = cand
        .iter()
        .take(take)
        .chain(cand.iter().step_by(step))
        .map(|c| c.1)
        .collect();
    for mut q in seeds {
        let dist = |q: &[f64; 4]| len(sub(n.eval(q[0], q[1]), n.eval(q[2], q[3])));
        let mut d = dist(&q);
        let mut lam = 1e-6;
        for _ in 0..60 {
            let f = sub(n.eval(q[0], q[1]), n.eval(q[2], q[3]));
            let h = 1e-6;
            let mut j = [[0.0; 4]; 3];
            for k in 0..4 {
                let mut r = q;
                let s = if q[k] + h <= 1.0 { h } else { -h };
                r[k] += s;
                let e = sub(n.eval(r[0], r[1]), n.eval(r[2], r[3]));
                for a in 0..3 {
                    j[a][k] = (e[a] - f[a]) / s;
                }
            }
            // (J J^T + lam I) y = f, step = J^T y
            let mut m = [[0.0; 4]; 3];
            for a in 0..3 {
                for b in 0..3 {
                    m[a][b] = (0..4).map(|k| j[a][k] * j[b][k]).sum::<f64>()
                        + if a == b { lam } else { 0.0 };
                }
                m[a][3] = f[a];
            }
            for a in 0..3 {
                let p = (a..3)
                    .max_by(|&x, &y| m[x][a].abs().total_cmp(&m[y][a].abs()))
                    .unwrap();
                m.swap(a, p);
                for b in 0..3 {
                    if b != a {
                        let r = m[b][a] / m[a][a];
                        for c in a..4 {
                            m[b][c] -= r * m[a][c];
                        }
                    }
                }
            }
            let y = [m[0][3] / m[0][0], m[1][3] / m[1][1], m[2][3] / m[2][2]];
            let mut r = q;
            for k in 0..4 {
                r[k] -= (0..3).map(|a| j[a][k] * y[a]).sum::<f64>();
                let c = closed[k % 2];
                if c {
                    r[k] = r[k].rem_euclid(1.0);
                } else {
                    r[k] = r[k].clamp(0.0, 1.0);
                }
            }
            let e = dist(&r);
            if e < d {
                d = e;
                q = r;
                lam *= 0.2;
            } else {
                lam = lam * 10.0 + 1e-14;
            }
            if d < 1e-14 || lam > 1e6 {
                break;
            }
        }
        if far(&q) >= apart && d < best.0 {
            best = (d, q);
            if d < 1e-13 {
                break;
            }
        }
    }
    best
}

pub struct Rng(pub u64);
impl Rng {
    pub fn f(&mut self) -> f64 {
        // splitmix
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    pub fn n(&mut self, k: usize) -> usize {
        (self.f() * k as f64) as usize
    }
}

/// A net of one of the kinds; which axes are closed.
pub fn draw(r: &mut Rng, kind: usize) -> (Net, [bool; 2]) {
    let (pu, pv) = (1 + r.n(4), 1 + r.n(3));
    let (nu, nv) = (pu + 2 + r.n(6), pv + 1 + r.n(3));
    let wide = [0.0, 1.0, 3.0, 8.0][r.n(4)];
    let mut w: Vec<f64> = (0..nu * nv)
        .map(|_| (r.r(-0.5, 0.5) * wide).exp())
        .collect();
    let mut c = vec![[0.0; 3]; nu * nv];
    let mut closed = [false; 2];
    let amp = [0.05, 0.2, 0.5, 1.0][r.n(4)];
    match kind {
        0 => {
            // a wandering strip
            let mut p = [0.0f64; 2];
            let mut a = r.r(0.0, 6.28);
            let turn = r.r(0.3, 2.5);
            for i in 0..nu {
                for j in 0..nv {
                    c[i * nv + j] = [
                        p[0] + 0.1 * amp * r.r(-1., 1.),
                        j as f64 / (nv - 1) as f64 + 0.1 * amp * r.r(-1., 1.),
                        p[1] + 0.1 * amp * r.r(-1., 1.),
                    ];
                }
                a += r.r(-turn, turn);
                p[0] += a.cos() * 0.4;
                p[1] += a.sin() * 0.4;
            }
        }
        1 => {
            // a sheet over the plane, folded by its noise
            for i in 0..nu {
                for j in 0..nv {
                    c[i * nv + j] = [
                        i as f64 / (nu - 1) as f64 + 0.6 * amp * r.r(-1., 1.),
                        j as f64 / (nv - 1) as f64 + 0.6 * amp * r.r(-1., 1.),
                        amp * r.r(-1., 1.),
                    ];
                }
            }
        }
        2 | 3 => {
            // a closed tube, laps 1 or 2, wandering
            closed[0] = true;
            let laps = if kind == 3 { 2.0 } else { 1.0 };
            for i in 0..nu {
                for j in 0..nv {
                    let a = 6.283185307179586 * laps * i as f64 / (nu - 1) as f64;
                    let rad = 1.0
                        + 0.4 * amp * r.r(-1., 1.)
                        + if kind == 3 {
                            0.5 * i as f64 / nu as f64
                        } else {
                            0.0
                        };
                    c[i * nv + j] = [
                        rad * a.cos(),
                        rad * a.sin(),
                        1.5 * j as f64 / (nv - 1) as f64 + 0.3 * amp * r.r(-1., 1.),
                    ];
                }
            }
            for j in 0..nv {
                c[(nu - 1) * nv + j] = c[j];
                w[(nu - 1) * nv + j] = w[j];
            }
        }
        _ => {
            // closed both ways: a ring, bent
            closed = [true; 2];
            let (nu, nv) = (pu + 4 + r.n(5), pv + 4 + r.n(4));
            let wide = wide.min(1.0);
            let mut w: Vec<f64> = (0..nu * nv)
                .map(|_| (r.r(-0.5, 0.5) * wide).exp())
                .collect();
            let mut c = vec![[0.0; 3]; nu * nv];
            let tube = r.r(0.2, 1.3);
            for i in 0..nu {
                for j in 0..nv {
                    let a = 6.283185307179586 * i as f64 / (nu - 1) as f64;
                    let b = 6.283185307179586 * j as f64 / (nv - 1) as f64;
                    let rr = 1.0 + tube * b.cos() + 0.1 * amp * r.r(-1., 1.);
                    c[i * nv + j] = [
                        rr * a.cos(),
                        rr * a.sin(),
                        tube * b.sin() + 0.1 * amp * r.r(-1., 1.),
                    ];
                }
            }
            for j in 0..nv {
                c[(nu - 1) * nv + j] = c[j];
                w[(nu - 1) * nv + j] = w[j];
            }
            for i in 0..nu {
                c[i * nv + nv - 1] = c[i * nv];
                w[i * nv + nv - 1] = w[i * nv];
            }
            return (
                Net {
                    pu,
                    pv,
                    ku: uniform(nu, pu),
                    kv: uniform(nv, pv),
                    nu,
                    nv,
                    c,
                    w,
                }
                .turned(),
                closed,
            );
        }
    }
    (
        Net {
            pu,
            pv,
            ku: uniform(nu, pu),
            kv: uniform(nv, pv),
            nu,
            nv,
            c,
            w,
        }
        .turned(),
        closed,
    )
}

/// Whatever the proof clears holds no double point my search finds.
#[test]
fn fuzz_cleared_nets_hold_no_double_point() {
    let seed: u64 = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let n: usize = std::env::var("DRAWS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let mut bad = 0;
    for kind in 0..5 {
        if std::env::var("KIND").is_ok_and(|k| k != kind.to_string()) { continue; }
        let mut r = Rng(seed * 1000 + kind as u64);
        let (mut cleared, mut crossed, mut open, mut slow, mut near) =
            (0, 0, 0, 0.0f64, f64::INFINITY);
        for k in 0..n {
            let (net, closed) = draw(&mut r, kind);
            let (yes, t) = door(&net);
            slow = slow.max(t);
            let (d, at) = double_point(&net, closed, 36, 0.02);
            if yes {
                cleared += 1;
                near = near.min(d);
                if d < 1e-9 {
                    bad += 1;
                    eprintln!("BAD kind {kind} draw {k}: d={d:e} at {at:?}\n{net:?}");
                }
            } else if d < 1e-9 {
                crossed += 1
            } else {
                open += 1
            }
        }
        eprintln!(
            "kind {kind}: cleared {cleared}, not shown and crossing {crossed}, not shown and none found {open}; slowest {slow:.2}s; nearest cleared {near:e}"
        );
    }
    assert_eq!(bad, 0);
}

/// Two legs that lean into each other in a closed patch, `gap` apart where nearest (negative: through).
pub fn hairpin(gap: f64, arch: f64) -> Net {
    let xs = |m: f64| [0.5, m, 0.5, 0.0, -0.5, -m, -0.5];
    let zs = [0.0, 1.0, 2.0, 3.2, 2.0, 1.0, 0.0];
    let make = |m: f64| {
        let mut c = vec![];
        for i in 0..7 {
            for j in 0..3 {
                let side = (xs(m)[i] as f64).signum() * if i == 3 { 0.0 } else { 1.0 };
                let a = if j == 1 { arch } else { 0.0 };
                c.push([xs(m)[i] - side * a, j as f64 * 0.5, zs[i]]);
            }
        }
        Net {
            pu: 2,
            pv: 2,
            ku: uniform(7, 2),
            kv: uniform(3, 2),
            nu: 7,
            nv: 3,
            c,
            w: vec![1.0; 21],
        }
    };
    let way = |m: f64| {
        let n = make(m);
        // the least x of the leg, by golden steps over u in (0, 0.4)
        let (mut lo, mut hi) = (0.02, 0.45);
        for _ in 0..200 {
            let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if n.eval(a, 0.5)[0] < n.eval(b, 0.5)[0] {
                hi = b
            } else {
                lo = a
            }
        }
        2.0 * n.eval(0.5 * (lo + hi), 0.5)[0]
    };
    let (mut lo, mut hi) = (-1.0, 1.0);
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        if way(m) < gap { lo = m } else { hi = m }
    }
    make(hi)
}

#[test]
fn a_hairpins_gap() {
    for turned in [false, true] {
        for arch in [0.0, 0.06] {
            for gap in [
                0.6, 0.4, 0.3, 0.2, 0.1, 0.05, 0.02, 1e-2, 1e-3, 1e-4, 1e-6, 1e-7, 1e-8, 1e-9,
                1e-10, 1e-12, 1e-13, 0.0, -1e-13, -1e-12, -1e-10, -1e-6, -1e-2,
            ] {
                let n = hairpin(gap, arch);
                let n = if turned { n.turned() } else { n };
                let (yes, t) = door(&n);
                eprintln!("hairpin arch {arch} turned={turned} gap {gap:e}: shown={yes} {t:.3}s");
                assert!(!(yes && gap < 0.0));
            }
        }
    }
}

pub fn strip(pts: &[[f64; 2]], p: usize) -> Net {
    let n = pts.len();
    Net {
        pu: p,
        pv: 1,
        ku: uniform(n, p),
        kv: uniform(2, 1),
        nu: n,
        nv: 2,
        c: pts
            .iter()
            .flat_map(|q| [[q[0], 0.0, q[1]], [q[0], 1.0, q[1]]])
            .collect(),
        w: vec![1.0; 2 * n],
    }
}

/// Seams, folds, coils; what is expected beside what is said.
#[test]
fn chosen_nets() {
    let say = |name: &str, n: &Net, want: Option<bool>| {
        for (t, n) in [("", n.clone()), (" turned", n.clone().turned())] {
            let (yes, s) = door(&n);
            eprintln!("{name}{t}: shown={yes} {s:.3}s want {want:?}");
            if want == Some(false) {
                assert!(!yes, "{name}");
            }
        }
    };
    let ring = |n: usize, laps: f64, grow: f64| -> Vec<[f64; 2]> {
        let mut v: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let a = 6.283185307179586 * laps * i as f64 / (n - 1) as f64;
                let r = 1.0 + grow * i as f64 / n as f64;
                [r * a.cos(), r * a.sin()]
            })
            .collect();
        let f = v[0];
        let l = v.len() - 1;
        v[l] = f;
        v
    };
    say("round once", &strip(&ring(17, 1.0, 0.0), 2), Some(true));
    say(
        "round twice, one on the other",
        &strip(&ring(33, 2.0, 0.0), 2),
        Some(false),
    );
    say(
        "round twice, growing, closed",
        &strip(&ring(33, 2.0, 0.5), 2),
        Some(false),
    );
    let mut v = ring(17, 1.0, 0.0);
    let l = v.len() - 1;
    v[l][0] = v[l][0].next_down();
    say("round, an ulp short", &strip(&v, 2), None);
    v[l][0] = 1.0;
    v[l][1] = f64::from_bits(1);
    say("round, a denormal aside", &strip(&v, 2), None);
    v[l] = [1.0 + 1e-15, -1e-15];
    say("round, an ulp past", &strip(&v, 2), None);
    say(
        "out and back over itself",
        &strip(&[[0., 0.], [1., 0.2], [2., 0.], [1., 0.2], [0., 0.]], 1),
        Some(false),
    );
    say(
        "out and back, closed, smooth",
        &strip(
            &[[0., 0.], [1., 0.], [2., 0.], [2., 0.], [1., 0.], [0., 0.]],
            2,
        ),
        Some(false),
    );
    say(
        "figure eight at its seam",
        &strip(
            &[
                [0., 0.],
                [1., 1.],
                [1., -1.],
                [0., 0.],
                [-1., 1.],
                [-1., -1.],
                [0., 0.],
            ],
            3,
        ),
        Some(false),
    );
    say(
        "a cusp at the seam",
        &strip(
            &[[0., 0.], [1., 0.], [2., 1.], [2., -1.], [1., 0.], [0., 0.]],
            3,
        ),
        None,
    );
    say(
        "folded, a line",
        &strip(&[[0., 0.], [1., 0.], [-0.5, 0.], [0.5, 0.]], 3),
        Some(false),
    );
    say(
        "a line that stops once",
        &strip(&[[0., 0.], [1., 0.], [0., 0.], [1., 0.]], 3),
        None,
    );
    for d in [1e-3, 1e-6, 1e-9, 1e-12, 1e-14] {
        say(
            &format!("folded by {d:e}"),
            &strip(&[[0., 0.], [1. + d, 0.], [-d, 0.], [1., 0.]], 3),
            Some(false),
        );
    }
    say(
        "a cusp inside",
        &strip(&[[0., 0.], [1., 1.], [0., 1.], [1., 0.]], 3),
        None,
    );
    for d in [1e-3, 1e-6, 1e-9, 1e-12] {
        // Bezier cusp at crossing arms (1+d): a tiny loop.
        say(
            &format!("a loop of {d:e}"),
            &strip(&[[0., 0.], [1. + d, 1.], [-d, 1.], [1., 0.]], 3),
            Some(false),
        );
        say(
            &format!("short of a cusp by {d:e}"),
            &strip(&[[0., 0.], [1. - d, 1.], [d, 1.], [1., 0.]], 3),
            Some(true),
        );
    }
    for turns in [2, 4, 8, 16] {
        let n = 12 * turns + 1;
        let mut c = vec![];
        for i in 0..n {
            let a = 0.5235987755982988 * i as f64;
            for h in [0.0, 0.1] {
                c.push([a.cos(), a.sin(), 0.3 * i as f64 / 12.0 + h]);
            }
        }
        say(
            &format!("a coil of {turns}"),
            &Net {
                pu: 3,
                pv: 1,
                ku: uniform(n, 3),
                kv: uniform(2, 1),
                nu: n,
                nv: 2,
                c,
                w: vec![1.0; 2 * n],
            },
            Some(true),
        );
        let w: Vec<[f64; 2]> = (0..6 * turns + 1)
            .map(|i| [i as f64 * 0.2, [0.0, 0.5, 0.5, 0.0, -0.5, -0.5][i % 6]])
            .collect();
        say(&format!("ripples, {turns}"), &strip(&w, 3), Some(true));
        // a spiral, a roll of cloth
        let s: Vec<[f64; 2]> = (0..12 * turns + 1)
            .map(|i| {
                let a = 0.5235987755982988 * i as f64;
                [(0.3 + 0.02 * a) * a.cos(), (0.3 + 0.02 * a) * a.sin()]
            })
            .collect();
        say(&format!("a roll of {turns}"), &strip(&s, 3), Some(true));
    }
    // A bar's wall that twists, one side of a square section, and thin and long.
    for (turn, long, wide) in [
        (1.57, 1.0, 1.0),
        (6.28, 4.0, 1.0),
        (12.56, 10.0, 0.5),
        (1.0, 100.0, 0.01),
        (0.0, 1000.0, 0.001),
        (6.28, 100.0, 0.01),
    ] {
        for n in [5usize, 9, 25] {
            let mut c = vec![];
            for i in 0..n {
                let t = i as f64 / (n - 1) as f64;
                let a: f64 = turn * t;
                for y in [-0.5, 0.5] {
                    let (x, y) = (0.5 * wide, y * wide);
                    c.push([
                        x * a.cos() - y * a.sin(),
                        x * a.sin() + y * a.cos(),
                        long * t,
                    ]);
                }
            }
            say(
                &format!("twist {turn} over {long} by {wide}, {n} sections"),
                &Net {
                    pu: 2,
                    pv: 1,
                    ku: uniform(n, 2),
                    kv: uniform(2, 1),
                    nu: n,
                    nv: 2,
                    c,
                    w: vec![1.0; 2 * n],
                },
                None,
            );
        }
    }
    // A sheet of many spans.
    for n in [10usize, 30, 60, 100] {
        let mut c = vec![];
        let mut r = Rng(7);
        for i in 0..n {
            for j in 0..n {
                c.push([i as f64, j as f64, r.r(-0.3, 0.3)]);
            }
        }
        say(
            &format!("a rough sheet, {n} by {n}"),
            &Net {
                pu: 3,
                pv: 3,
                ku: uniform(n, 3),
                kv: uniform(n, 3),
                nu: n,
                nv: n,
                c,
                w: vec![1.0; n * n],
            },
            Some(true),
        );
    }
    // A dome whose top row is a point; a ball's quarter as a rational net.
    let mut c = vec![];
    for i in 0..5 {
        let r = [1.0, 1.0, 0.7, 0.3, 0.0][i];
        let z = [0.0, 0.4, 0.8, 1.0, 1.0][i];
        for j in 0..4 {
            let a = 0.5 * j as f64;
            c.push([r * f64::cos(a), r * f64::sin(a), z]);
        }
    }
    say(
        "a patch with a pole",
        &Net {
            pu: 3,
            pv: 2,
            ku: uniform(5, 3),
            kv: uniform(4, 2),
            nu: 5,
            nv: 4,
            c,
            w: vec![1.0; 20],
        },
        Some(true),
    );
}

/// The author's rows, by the probe door, timed: which mutant turns which.
#[test]
fn rows_copied() {
    use topo::test_support::{barrel, straight_barrel};
    let asked = |name: &str, net: &NurbsSurface<f64>, want: bool| {
        let boxed: NurbsSurface<Interval> = net.included();
        let (t, a) = (
            Instant::now(),
            topo::review_one_sheet(&Surface::Nurbs(Arc::new(net.clone()))),
        );
        let (s, b) = (
            t.elapsed(),
            topo::review_one_sheet(&Surface::Nurbs(Arc::new(boxed))),
        );
        eprintln!(
            "ROW {name}: {a} {b} want {want} {} f64 {s:?} both {:?}",
            if [a, b] == [want; 2] { "ok" } else { "RED" },
            t.elapsed()
        );
    };
    let over = |row: [(f64, f64); 4]| strip(&row.map(|(x, z)| [x, z]), 3).surf().unwrap();
    asked(
        "arch",
        &over([(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)]),
        true,
    );
    asked(
        "hairpin",
        &over([(0.0, 0.0), (0.2, 3.0), (0.3, 3.0), (0.1, 0.0)]),
        true,
    );
    asked(
        "loop",
        &over([(0.0, 0.0), (2.0, 1.0), (-1.0, 1.0), (1.0, 0.0)]),
        false,
    );
    asked(
        "teardrop",
        &over([(0.0, 0.0), (2.0, 1.0), (-2.0, 1.0), (0.0, 0.0)]),
        true,
    );
    asked("straight barrel", &straight_barrel(), true);
    asked("barrel", &barrel(1.0, 0.0), true);
    asked("barrel short", &barrel(1.0, 1e-15), false);
}

/// A straight wall that goes up and comes back `gap` away, `wide` across, along the axes and not.
#[test]
fn straight_walls() {
    for wide in [0.1, 1.0, 4.0, 20.0] {
        for gap in [1.0, 0.5, 0.2, 0.05, 0.01, 1e-6, 1e-9, 1e-10, 1e-13] {
            let g = 0.5 * gap;
            let mut n = strip(
                &[
                    [-g, 0.],
                    [-g, 1.],
                    [-g, 2.],
                    [-g, 3.],
                    [g, 3.],
                    [g, 2.],
                    [g, 1.],
                    [g, 0.],
                ],
                2,
            );
            for p in &mut n.c {
                p[1] *= wide;
            }
            for (t, n) in [
                ("along the axes", n.clone()),
                ("turned 30 about the rulings", n.clone().about(1, 0.5236)),
                ("turned 30 about the legs", n.clone().about(2, 0.5236)),
                ("turned", n.turned()),
            ] {
                let (yes, s) = door(&n);
                eprintln!("U wall {wide} wide, legs {gap} apart, {t}: shown={yes} {s:.2}s");
            }
        }
    }
}

/// A box: the net's points each `pad` wide. What is shown of it holds of each member.
#[test]
fn boxes() {
    use topo::test_support::straight_barrel;
    let arch = strip(&[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]], 3)
        .surf()
        .unwrap();
    for (name, net) in [
        ("arch", arch),
        ("round", straight_barrel()),
        ("hairpin", hairpin(0.2, 0.0).surf().unwrap()),
    ] {
        for pad in [0.0, 1e-15, 1e-9, 1e-6, 1e-3, 1e-2, 1e-1] {
            let wide = |x: f64| Interval::from_bounds(x - pad, x + pad);
            let c = net
                .control()
                .iter()
                .map(|p| Point3::new(wide(p.x), wide(p.y), wide(p.z)))
                .collect();
            let boxed: NurbsSurface<Interval> = net.included();
            let b = NurbsSurface::new(
                boxed.knot_values_u().clone(),
                boxed.knot_values_v().clone(),
                c,
                vec![Interval::from_bounds(1.0, 1.0); boxed.control().len()],
            )
            .unwrap();
            eprintln!(
                "BOX {name} pad {pad:e}: shown={}",
                topo::review_one_sheet(&Surface::Nurbs(Arc::new(b)))
            );
        }
    }
}
