//! The number of pairs of pieces that `census::run_sheets::keep_apart` reads on
//! the body of `overlap_row.rs`, by the same interval arithmetic with no outward
//! rounding. It agrees to the pair with main 405b44efc9d on the three bodies that
//! both were run on. The shape comes from the environment; see the README.
#![allow(warnings)]
use std::env;
#[derive(Clone, Copy, Debug)]
struct I(f64, f64);
use std::ops::*;
impl Add for I {
    type Output = I;
    fn add(self, o: I) -> I {
        let s = self;
        I(s.0 + o.0, s.1 + o.1)
    }
}
impl Sub for I {
    type Output = I;
    fn sub(self, o: I) -> I {
        let s = self;
        I(s.0 - o.1, s.1 - o.0)
    }
}
impl Neg for I {
    type Output = I;
    fn neg(self) -> I {
        let s = self;
        I(-s.1, -s.0)
    }
}
impl Mul for I {
    type Output = I;
    fn mul(self, o: I) -> I {
        let s = self;
        let a = [s.0 * o.0, s.0 * o.1, s.1 * o.0, s.1 * o.1];
        I(
            a.iter().cloned().fold(f64::MAX, f64::min),
            a.iter().cloned().fold(f64::MIN, f64::max),
        )
    }
}
impl Div for I {
    type Output = I;
    fn div(self, o: I) -> I {
        let s = self;
        if o.0 <= 0.0 && o.1 >= 0.0 {
            I(f64::NEG_INFINITY, f64::INFINITY)
        } else {
            s * I(1.0 / o.1, 1.0 / o.0)
        }
    }
}
fn c(x: f64) -> I {
    I(x, x)
}
fn hull(a: I, b: I) -> I {
    I(a.0.min(b.0), a.1.max(b.1))
}
type V = [I; 3];
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: V, b: V) -> I {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
// basis values and first derivatives on span s
fn ders(k: &[f64], p: usize, s: usize, t: I) -> (Vec<I>, Vec<I>) {
    let mut tri = vec![vec![c(1.0)]];
    for j in 1..=p {
        let mut l = vec![c(0.0); j + 1];
        let mut saved = c(0.0);
        for r in 0..j {
            let g = k[s + 1 + r] - k[s + 1 + r - j];
            let tmp = tri[j - 1][r] / c(g);
            l[r] = saved + (c(k[s + 1 + r]) - t) * tmp;
            saved = (t - c(k[s + 1 + r - j])) * tmp;
        }
        l[j] = saved;
        tri.push(l);
    }
    let n = tri[p].clone();
    let mut d = vec![c(0.0); p + 1];
    for r in 0..=p {
        let i = s - p + r;
        let mut v = c(0.0);
        if r > 0 {
            let g = k[i + p] - k[i];
            if g > 0.0 {
                v = v + c(1.0 / g) * tri[p - 1][r - 1];
            }
        }
        if r < p {
            let g = k[i + p + 1] - k[i + 1];
            if g > 0.0 {
                v = v + c(-1.0 / g) * tri[p - 1][r];
            }
        }
        d[r] = v * c(p as f64);
    }
    (n, d)
}
struct Curve {
    k: Vec<f64>,
    p: usize,
    q: Vec<[f64; 3]>,
}
impl Curve {
    fn ev(&self, t: I) -> (V, V) {
        let n = self.q.len();
        let mut out: Option<(V, V)> = None;
        for s in self.p..n {
            let (a, b) = (self.k[s], self.k[s + 1]);
            if a == b || t.1 < a || (t.0 >= b && s < n - 1) {
                continue;
            }
            let (bn, bd) = ders(&self.k, self.p, s, t);
            let mut x = [c(0.0); 3];
            let mut dx = x;
            let (mut w, mut dw) = (c(0.0), c(0.0));
            for r in 0..=self.p {
                let q = self.q[s - self.p + r];
                for i in 0..3 {
                    x[i] = x[i] + bn[r] * c(q[i]);
                    dx[i] = dx[i] + bd[r] * c(q[i]);
                }
                w = w + bn[r];
                dw = dw + bd[r];
            }
            let mut v = [c(0.0); 3];
            let mut d = v;
            for i in 0..3 {
                v[i] = x[i] / w;
                d[i] = (dx[i] - v[i] * dw) / w;
            }
            out = Some(match out {
                None => (v, d),
                Some((a, b)) => (
                    std::array::from_fn(|i| hull(a[i], v[i])),
                    std::array::from_fn(|i| hull(b[i], d[i])),
                ),
            });
        }
        out.unwrap()
    }
}
struct Pm {
    w: f64,
    l: f64,
    q: f64,
    c: f64,
    sh: f64,
}
fn e(k: &str, d: f64) -> f64 {
    env::var(k).map_or(d, |v| v.parse().unwrap())
}
fn bow(m: &Pm, x: &[f64]) -> f64 {
    let (mut a, mut n) = (0.0, 0.0);
    for i in 0..x.len() {
        for j in 0..i {
            a += x[i] * x[j];
            n += 1.0;
        }
    }
    m.l / 0.7 * m.q * (a / n - 0.49)
}
fn bulge(x: [f64; 4]) -> f64 {
    let t = x.map(|x| (x + 0.7) / 1.4);
    let f = |a: f64, b: f64, c: f64| (a + b + c) / 3.0 - (a * b + b * c + c * a) + 2.0 * a * b * c;
    (f(t[0], t[1], t[2]) + f(t[0], t[1], t[3]) + f(t[0], t[2], t[3]) + f(t[1], t[2], t[3])) / 4.0
}
fn hump(t: f64) -> f64 {
    t * (1.0 - t) * (1.0 - 2.0 * t)
}
struct Wall {
    net: Vec<Vec<[f64; 3]>>,
}
impl Wall {
    fn du_dv(&self, u: I, v: I) -> (V, V) {
        let ku = [0., 0., 0., 0., 0., 1., 1., 1., 1., 1.];
        let kv = [0., 0., 0., 1., 1., 1.];
        let (nu, du) = ders(&ku, 4, 4, u);
        let (nv, dv) = ders(&kv, 2, 2, v);
        let z = [c(0.0); 3];
        let (mut s, mut a, mut b) = (z, z, z);
        let (mut w, mut wu, mut wv) = (c(0.0), c(0.0), c(0.0));
        for i in 0..5 {
            for j in 0..3 {
                let n = nu[i] * nv[j];
                let x = du[i] * nv[j];
                let y = nu[i] * dv[j];
                for k in 0..3 {
                    let q = c(self.net[i][j][k]);
                    s[k] = s[k] + n * q;
                    a[k] = a[k] + x * q;
                    b[k] = b[k] + y * q;
                }
                w = w + n;
                wu = wu + x;
                wv = wv + y;
            }
        }
        let p: V = std::array::from_fn(|k| s[k] / w);
        (
            std::array::from_fn(|k| (a[k] - p[k] * wu) / w),
            std::array::from_fn(|k| (b[k] - p[k] * wv) / w),
        )
    }
}
fn main() {
    let m = Pm {
        w: e("W", 0.6),
        l: e("L", 0.05),
        q: e("Q", -0.1),
        c: e("C", 15.0),
        sh: e("X", 0.0),
    };
    let sc = m.l / 0.7;
    let h = if env::var("HF").is_ok() {
        let t = |x: f64| x;
        let top = 0.5 - 0.5 / 3f64.sqrt();
        let rt = |mut lo: f64, mut hi: f64| {
            for _ in 0..80 {
                let x = 0.5 * (lo + hi);
                if m.c * hump(x) < 2.0 * m.w {
                    lo = x
                } else {
                    hi = x
                }
            }
            t(0.7 * (lo + hi) - 0.7)
        };
        let (a, b) = (rt(0.0, top), rt(0.5, top));
        ((b - a) / 2.0 * e("HF", 1.0)).min((a + 0.7) * e("HG", 0.5))
    } else {
        e("H", 0.1)
    };
    let k0 = e("K", 0.07);
    let g = e("G", 3.0);
    let a = e("A", 0.8) * e("EPS", 1e-9);
    let en = e("E", 0.8) * e("EPS", 1e-9);
    let top = 0.5 - 0.5 / 3f64.sqrt();
    let root = |mut lo: f64, mut hi: f64| {
        for _ in 0..80 {
            let x = 0.5 * (lo + hi);
            if m.c * hump(x) < 2.0 * m.w {
                lo = x
            } else {
                hi = x
            }
        }
        1.4 * 0.5 * (lo + hi) - 0.7
    };
    let kinks = if m.c * 0.0962 > 2.0 * m.w {
        vec![root(0.0, top), root(0.5, top)]
    } else {
        vec![]
    };
    let mut inner: Vec<f64> = kinks.clone();
    for x in [e("K1", 9.0)] {
        if x < 0.69 - kinks[1] {
            inner.push(0.7 - x)
        }
    }
    for x in [e("K0", 9.0)] {
        if x < kinks[0] + 0.7 {
            inner.push(-0.7 + x)
        }
    }
    let eps = e("EPS", 1e-9);
    let (za, zb, zc) = (
        e("Z1", -0.9) * eps,
        e("Z2", 0.95) * eps,
        e("Z3", -0.9) * eps,
    );
    inner.sort_by(f64::total_cmp);
    inner.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    if inner.iter().any(|x| x.abs() > 0.6999) || inner.windows(2).any(|w| w[1] - w[0] < 1e-4) {
        println!("bad");
        return;
    }
    let mk = |bent: bool| {
        let mut ks = vec![-0.7; 3];
        ks.extend(&inner);
        ks.extend([0.7; 3]);
        let n = ks.len() - 3;
        let q = (0..n)
            .map(|i| {
                let x = [ks[i + 1], ks[i + 2]];
                let gx = 0.5 * (x[0] + x[1]);
                let mut p = [sc * (gx - m.sh), bow(&m, &x), 0.0];
                if bent {
                    let (r0, s0) = (kinks[0], kinks[1]);
                    if x[0] == r0 && x[1] == s0 {
                        p[2] += zb
                    } else if x[1] == r0 {
                        p[2] += za
                    } else if x[0] == s0 {
                        p[2] += zc
                    }
                    if i == 1 || i == n - 2 {
                        p[1] -= en
                    }
                    if (i == 1 && x[1] != r0) || (i == n - 2 && x[0] != s0) {
                        p[2] += e("EZ", 0.0) * eps
                    }
                }
                p
            })
            .collect();
        Curve {
            k: ks.iter().map(|x| (x + 0.7) / 1.4).collect(),
            p: 2,
            q,
        }
    };
    let ex = e("R", 0.8);
    let (rz, ry, yy) = (e("RZ", 0.0), e("RY", 0.0), e("Y", 0.0));
    let rot = move |p: [f64; 3]| {
        let (a, b) = (rz.sin(), rz.cos());
        let (x, y) = (p[0] * b - p[1] * a, p[0] * a + p[1] * b);
        let (a, b) = (ry.sin(), ry.cos());
        [x * b + p[2] * a, y, p[2] * b - x * a]
    };
    let wall = |side: f64, cc: f64| Wall {
        net: (0..5)
            .map(|i| {
                let x: [f64; 4] = std::array::from_fn(|j| if j < i { ex } else { -ex });
                (0..3)
                    .map(|j| {
                        let z = 0.5 * j as f64;
                        let mm = if j == 1 { 0.5 } else { 0.0 };
                        [
                            sc * (x.iter().sum::<f64>() / 4.0 - m.sh),
                            bow(&m, &x) * (1.0 - z) + side * m.w * z + cc * bulge(x) * mm,
                            z,
                        ]
                    })
                    .map(|p| rot([p[0], p[1] + yy, p[2]]))
                    .collect()
            })
            .collect(),
    };
    let _ = 0;
    let turn = |c: Curve| Curve {
        k: c.k,
        p: c.p,
        q: c.q.iter().map(|p| rot([p[0], p[1] + yy, p[2]])).collect(),
    };
    let us = |c: &Curve| {
        c.q.iter()
            .map(|p| [(p[0] / sc + m.sh + ex) / (2.0 * ex), 0.0, 0.0])
            .collect::<Vec<[f64; 3]>>()
    };
    let (ca, cb) = (mk(true), mk(false));
    let (ia, ib) = (
        Curve {
            k: ca.k.clone(),
            p: 2,
            q: us(&ca),
        },
        Curve {
            k: cb.k.clone(),
            p: 2,
            q: us(&cb),
        },
    );
    let (ca, cb) = (turn(ca), turn(cb));
    let fl = rot([0.0, 0.0, -1.0]);
    let (wa, wb) = (wall(-1.0, m.c), wall(1.0, 0.0));
    println!("kinks {kinks:?} spans {}", inner.len() + 1);
    // piece: at, sheets (wall, flat)
    let piece = |cv: &Curve, im: &Curve, w: &Wall, s: f64, t: (f64, f64)| {
        let ti = I(t.0, t.1);
        let (p, d) = cv.ev(ti);
        let uv = im.ev(ti).0;
        let (du, dv) = w.du_dv(uv[0], uv[1]);
        let n = cross(du, dv); // (−y)
        let sg = |v: V, g: f64| v.map(|x| x * c(g));
        let up = if s < 0.0 {
            sg(cross(n, d), -1.0)
        } else {
            sg(cross(n, d), -1.0)
        }; // into the wall, +z
        let flat = cross([c(fl[0]), c(fl[1]), c(fl[2])], sg(d, s)); // +-y
        (p, [(up, true), (sg(flat, 1.0), false)])
    };
    let t0 = piece(&ca, &ia, &wa, -1.0, (0.49, 0.4900001));
    let t1 = piece(&cb, &ib, &wb, 1.0, (0.49, 0.4900001));
    println!(
        "A {:?}\nB {:?}",
        t0.1.map(|s| s.0.map(|x| x.0)),
        t1.1.map(|s| s.0.map(|x| x.0))
    );
    let apart = |a: &(V, [(V, bool); 2]), b: &(V, [(V, bool); 2])| {
        a.1.iter().all(|&(x, s)| {
            b.1.iter().all(|&(y, r)| {
                let z = cross(x, y);
                !(s || r) || z.iter().any(|i| i.0 > 0.0 || i.1 < 0.0) || dot(x, y).1 < 0.0
            })
        })
    };
    let tolr = 10.0 * e("EPS", 1e-9);
    let max = e("M", 300000.0) as usize;
    let mut st = vec![((0.0, 1.0), (0.0, 1.0))];
    let mut n = 0;
    let mut small = 1.0f64;
    let mut hist = std::collections::BTreeMap::new();
    while let Some((ta, tb)) = st.pop() {
        let (pa, pb) = (
            piece(&ca, &ia, &wa, -1.0, ta),
            piece(&cb, &ib, &wb, 1.0, tb),
        );
        if (0..3).any(|i| {
            let g = pb.0[i] - pa.0[i];
            g.0 > tolr || g.1 < -tolr
        }) {
            continue;
        }
        n += 1;
        if n > max {
            println!("over {max} at {ta:?} {tb:?}");
            break;
        }
        *hist.entry(((ta.0 + ta.1) * 10.0) as i32).or_insert(0) += 1;
        if apart(&pa, &pb) {
            continue;
        }
        small = small.min(ta.1 - ta.0);
        let h = |t: (f64, f64)| {
            let m = 0.5 * (t.0 + t.1);
            [(t.0, m), (m, t.1)]
        };
        for x in h(ta) {
            for y in h(tb) {
                st.push((x, y))
            }
        }
    }
    println!("reads {n} smallest {small:e} by place {hist:?}");
}
