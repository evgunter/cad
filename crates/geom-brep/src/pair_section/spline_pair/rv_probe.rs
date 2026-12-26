//! Reviewer's probe (not part of the branch): pairs of walls with an oracle
//! of its own (own B-spline evaluator, own bisection, own labelling).
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    dead_code,
    unused
)]

use std::time::Instant;

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use crate::pair_section::CarriedComponent;

fn band() -> geom_core::Band {
    geom_core::Band::linear(geom_core::Tol::witness()).expect("band")
}

fn from_carrier(c: &CarriedComponent<f64>, p: Point3<f64>) -> f64 {
    let (a, b) = c.span;
    let d = |t: f64| (c.carrier.eval(t) - p).norm();
    let n: u32 = 4000;
    let at = |k: u32| a + (b - a) * f64::from(k) / f64::from(n);
    let k = (0..=n).min_by(|&i, &j| d(at(i)).total_cmp(&d(at(j)))).unwrap();
    let (mut lo, mut hi) = (at(k.saturating_sub(1)), at((k + 1).min(n)));
    let g = 0.5 * (5f64.sqrt() - 1.0);
    for _ in 0..100 {
        let (x1, x2) = (hi - g * (hi - lo), lo + g * (hi - lo));
        if d(x1) < d(x2) {
            hi = x2;
        } else {
            lo = x1;
        }
    }
    d(0.5 * (lo + hi))
}
use super::KnownPair;
use crate::pair_section::{
    CarriedSection, ClassCarrier, SiteReading, SiteRefusal, SsiLane, spline_pair_section,
};

type P3 = [f64; 3];

fn knots(p: usize, interior: &[f64]) -> Vec<f64> {
    let mut k = vec![0.0; p + 1];
    k.extend_from_slice(interior);
    k.extend(std::iter::repeat(1.0).take(p + 1));
    k
}

fn greville(k: &[f64], p: usize) -> Vec<f64> {
    let n = k.len() - p - 1;
    (0..n)
        .map(|i| {
            if p == 0 {
                k[i]
            } else {
                k[i + 1..=i + p].iter().sum::<f64>() / p as f64
            }
        })
        .collect()
}

/// All `n` basis functions of degree `p` on `k` at `t` (own Cox–de Boor).
fn basis(k: &[f64], p: usize, t: f64) -> Vec<f64> {
    let n = k.len() - p - 1;
    let mut b = vec![0.0; n + p];
    let mut span = p;
    while span < n - 1 && t >= k[span + 1] {
        span += 1;
    }
    b[span] = 1.0;
    for d in 1..=p {
        for i in 0..(n + p - d) {
            let mut v = 0.0;
            let den1 = k[i + d] - k[i];
            if den1 > 0.0 {
                v += (t - k[i]) / den1 * b[i];
            }
            let den2 = k[i + d + 1] - k[i + 1];
            if den2 > 0.0 {
                v += (k[i + d + 1] - t) / den2 * b[i + 1];
            }
            b[i] = v;
        }
    }
    b.truncate(n);
    b
}

#[derive(Clone)]
struct Net {
    p: usize,
    q: usize,
    ku: Vec<f64>,
    kv: Vec<f64>,
    c: Vec<P3>,
    w: Vec<f64>,
}

impl Net {
    fn nu(&self) -> usize {
        self.ku.len() - self.p - 1
    }
    fn nv(&self) -> usize {
        self.kv.len() - self.q - 1
    }
    fn make(
        p: usize,
        iu: &[f64],
        q: usize,
        iv: &[f64],
        f: impl Fn(f64, f64, usize, usize) -> (P3, f64),
    ) -> Self {
        let (ku, kv) = (knots(p, iu), knots(q, iv));
        let (gu, gv) = (greville(&ku, p), greville(&kv, q));
        let mut c = Vec::new();
        let mut w = Vec::new();
        for (i, &a) in gu.iter().enumerate() {
            for (j, &b) in gv.iter().enumerate() {
                let (pt, wt) = f(a, b, i, j);
                c.push(pt);
                w.push(wt);
            }
        }
        Self { p, q, ku, kv, c, w }
    }
    fn eval(&self, u: f64, v: f64) -> P3 {
        let (bu, bv) = (basis(&self.ku, self.p, u), basis(&self.kv, self.q, v));
        let nv = self.nv();
        let mut s = [0.0; 3];
        let mut ws = 0.0;
        for (i, &a) in bu.iter().enumerate() {
            if a == 0.0 {
                continue;
            }
            for (j, &b) in bv.iter().enumerate() {
                let wt = a * b * self.w[i * nv + j];
                ws += wt;
                for k in 0..3 {
                    s[k] += wt * self.c[i * nv + j][k];
                }
            }
        }
        [s[0] / ws, s[1] / ws, s[2] / ws]
    }
    fn moved(&self, m: &Motion) -> Self {
        let mut n = self.clone();
        for c in &mut n.c {
            *c = m.apply(*c);
        }
        n
    }
    fn scaled(&self, s: f64) -> Self {
        let mut n = self.clone();
        for c in &mut n.c {
            *c = [c[0] * s, c[1] * s, c[2] * s];
        }
        n
    }
    fn surface(&self) -> Surface<f64> {
        let ku = KnotVector::clamped(self.ku.clone(), self.p).unwrap();
        let kv = KnotVector::clamped(self.kv.clone(), self.q).unwrap();
        let control = self.c.iter().map(|c| Point3::new(c[0], c[1], c[2])).collect();
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(ku, kv, control, self.w.clone()).unwrap(),
        ))
    }
}

/// A rigid motion (and a scale before it).
#[derive(Clone)]
struct Motion {
    r: [[f64; 3]; 3],
    t: P3,
    s: f64,
}

impl Motion {
    fn id() -> Self {
        Self {
            r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            t: [0.0; 3],
            s: 1.0,
        }
    }
    fn far(rot: bool) -> Self {
        let mut m = Self::id();
        m.t = [40.0, -30.0, 35.0];
        if rot {
            m.r = rot_axis([0.3, -0.5, 0.81], 0.7);
        }
        m
    }
    fn apply(&self, p: P3) -> P3 {
        let p = [p[0] * self.s, p[1] * self.s, p[2] * self.s];
        let mut o = self.t;
        for i in 0..3 {
            for j in 0..3 {
                o[i] += self.r[i][j] * p[j];
            }
        }
        o
    }
}

fn rot_axis(a: P3, th: f64) -> [[f64; 3]; 3] {
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let (x, y, z) = (a[0] / n, a[1] / n, a[2] / n);
    let (c, s) = (th.cos(), th.sin());
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

/// A sheet `y = h(x, z)` in a frame turned by `theta` about `y`: its `x`
/// depends on `s` alone and its `z` on `t` alone before the turn, each
/// monotone, so a point's `(s, t)` is two bisections.
#[derive(Clone)]
struct Sheet {
    net: Net, // already turned
    p: usize,
    q: usize,
    ku: Vec<f64>,
    kv: Vec<f64>,
    xs: Vec<f64>,
    zs: Vec<f64>,
    ys: Vec<f64>,
    theta: f64,
}

fn f1(k: &[f64], p: usize, c: &[f64], t: f64) -> f64 {
    basis(k, p, t).iter().zip(c).map(|(a, b)| a * b).sum()
}

fn invert(k: &[f64], p: usize, c: &[f64], x: f64) -> Option<f64> {
    let (lo, hi) = (c[0], c[c.len() - 1]);
    if !(x >= lo && x <= hi) {
        return None;
    }
    let (mut a, mut b) = (0.0f64, 1.0f64);
    for _ in 0..70 {
        let m = 0.5 * (a + b);
        if f1(k, p, c, m) < x {
            a = m;
        } else {
            b = m;
        }
    }
    Some(0.5 * (a + b))
}

impl Sheet {
    fn make(
        p: usize,
        iu: &[f64],
        q: usize,
        iv: &[f64],
        xs: impl Fn(f64, usize) -> f64,
        zs: impl Fn(f64, usize) -> f64,
        ys: impl Fn(f64, f64, usize, usize) -> f64,
        theta: f64,
    ) -> Self {
        let (ku, kv) = (knots(p, iu), knots(q, iv));
        let (gu, gv) = (greville(&ku, p), greville(&kv, q));
        let xs: Vec<f64> = gu.iter().enumerate().map(|(i, &g)| xs(g, i)).collect();
        let zs: Vec<f64> = gv.iter().enumerate().map(|(j, &g)| zs(g, j)).collect();
        assert!(xs.windows(2).all(|w| w[0] < w[1]) && zs.windows(2).all(|w| w[0] < w[1]));
        let mut y = Vec::new();
        for (i, &a) in gu.iter().enumerate() {
            for (j, &b) in gv.iter().enumerate() {
                y.push(ys(a, b, i, j));
            }
        }
        let (c, s) = (theta.cos(), theta.sin());
        let nv = gv.len();
        let net = Net::make(p, iu, q, iv, |_, _, i, j| {
            let (x, z) = (xs[i], zs[j]);
            ([c * x + s * z, y[i * nv + j], -s * x + c * z], 1.0)
        });
        Self {
            net,
            p,
            q,
            ku,
            kv,
            xs,
            zs,
            ys: y,
            theta,
        }
    }
    /// `P.y − h(P.x, P.z)`, `None` off the sheet.
    fn above(&self, pt: P3) -> Option<f64> {
        let (c, s) = (self.theta.cos(), self.theta.sin());
        let (x, z) = (c * pt[0] - s * pt[2], s * pt[0] + c * pt[2]);
        let sp = invert(&self.ku, self.p, &self.xs, x)?;
        let tp = invert(&self.kv, self.q, &self.zs, z)?;
        let (bu, bv) = (basis(&self.ku, self.p, sp), basis(&self.kv, self.q, tp));
        let nv = self.zs.len();
        let mut h = 0.0;
        for (i, &a) in bu.iter().enumerate() {
            for (j, &b) in bv.iter().enumerate() {
                h += a * b * self.ys[i * nv + j];
            }
        }
        Some(pt[1] - h)
    }
}

struct Pose {
    name: String,
    a: Net,
    b: Sheet,
    /// Which motions beside the identity: 1 far, 2 far turned, 3 small.
    extra: Vec<u8>,
}

struct OPoint {
    uv: (f64, f64),
    /// true where `v` was scanned (u fixed)
    along_v: bool,
    p: P3,
    label: i64,
}

struct Oracle {
    pts: Vec<OPoint>,
    labels: usize,
}

fn uf_find(p: &mut Vec<usize>, mut x: usize) -> usize {
    while p[x] != x {
        p[x] = p[p[x]];
        x = p[x];
    }
    x
}

fn oracle(a: &Net, b: &Sheet) -> Oracle {
    let g = |u: f64, v: f64| b.above(a.eval(u, v));
    // Labels on a grid.
    const G: usize = 240;
    let at = |i: usize| i as f64 / G as f64;
    let vals: Vec<Option<f64>> = (0..=G)
        .flat_map(|i| (0..=G).map(move |j| (i, j)))
        .map(|(i, j)| g(at(i), at(j)))
        .collect();
    let val = |i: usize, j: usize| vals[i * (G + 1) + j];
    let mut flag = vec![false; G * G];
    for i in 0..G {
        for j in 0..G {
            let c = [val(i, j), val(i + 1, j), val(i, j + 1), val(i + 1, j + 1)];
            if c.iter().all(|x| x.is_some()) {
                let pos = c.iter().any(|x| x.unwrap() > 0.0);
                let neg = c.iter().any(|x| x.unwrap() <= 0.0);
                flag[i * G + j] = pos && neg;
            }
        }
    }
    let mut parent: Vec<usize> = (0..G * G).collect();
    for i in 0..G {
        for j in 0..G {
            if !flag[i * G + j] {
                continue;
            }
            for (di, dj) in [(1i64, 0i64), (0, 1), (1, 1), (1, -1)] {
                let (ni, nj) = (i as i64 + di, j as i64 + dj);
                if ni < 0 || nj < 0 || ni >= G as i64 || nj >= G as i64 {
                    continue;
                }
                let k = ni as usize * G + nj as usize;
                if flag[k] {
                    let (x, y) = (uf_find(&mut parent, i * G + j), uf_find(&mut parent, k));
                    parent[x] = y;
                }
            }
        }
    }
    let mut roots: Vec<usize> = Vec::new();
    let mut label_of = |parent: &mut Vec<usize>, k: usize| -> i64 {
        let r = uf_find(parent, k);
        match roots.iter().position(|&x| x == r) {
            Some(i) => i as i64,
            None => {
                roots.push(r);
                roots.len() as i64 - 1
            }
        }
    };
    let mut label_at = |parent: &mut Vec<usize>, u: f64, v: f64| -> i64 {
        let (ci, cj) = (
            ((u * G as f64) as i64).clamp(0, G as i64 - 1),
            ((v * G as f64) as i64).clamp(0, G as i64 - 1),
        );
        for r in 0..3i64 {
            for di in -r..=r {
                for dj in -r..=r {
                    let (i, j) = (ci + di, cj + dj);
                    if i < 0 || j < 0 || i >= G as i64 || j >= G as i64 {
                        continue;
                    }
                    let k = i as usize * G + j as usize;
                    if flag[k] {
                        return label_of(parent, k);
                    }
                }
            }
        }
        -1
    };
    // Roots on iso-lines.
    let mut pts = Vec::new();
    const LINES: usize = 24;
    const SCAN: usize = 600;
    let mut lines: Vec<f64> = (0..=LINES).map(|i| i as f64 / LINES as f64).collect();
    lines.extend([0.013, 0.377, 0.5003, 0.731, 0.9871]);
    for along_v in [true, false] {
        for &fixed in &lines {
            let h = |t: f64| {
                if along_v {
                    g(fixed, t)
                } else {
                    g(t, fixed)
                }
            };
            let mut prev = (0.0, h(0.0));
            for k in 1..=SCAN {
                let t = k as f64 / SCAN as f64;
                let cur = (t, h(t));
                if let (Some(x), Some(y)) = (prev.1, cur.1) {
                    if (x < 0.0) != (y < 0.0) {
                        let (mut lo, mut hi) = (prev.0, cur.0);
                        let below = x < 0.0;
                        let mut ok = true;
                        for _ in 0..70 {
                            let m = 0.5 * (lo + hi);
                            match h(m) {
                                Some(z) => {
                                    if (z < 0.0) == below {
                                        lo = m
                                    } else {
                                        hi = m
                                    }
                                }
                                None => {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        if ok {
                            let t = 0.5 * (lo + hi);
                            let uv = if along_v { (fixed, t) } else { (t, fixed) };
                            pts.push(OPoint {
                                uv,
                                along_v,
                                p: a.eval(uv.0, uv.1),
                                label: label_at(&mut parent, uv.0, uv.1),
                            });
                        }
                    }
                }
                prev = cur;
            }
        }
    }
    Oracle {
        pts,
        labels: roots.len(),
    }
}

fn short(s: String, n: usize) -> String {
    s.chars().take(n).collect::<String>().replace('\n', " ")
}

fn p3(p: P3) -> Point3<f64> {
    Point3::new(p[0], p[1], p[2])
}

fn dist(a: P3, b: P3) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// One pose, one order, one motion: a line of the report, and how many
/// findings.
fn run(pose: &Pose, a_first: bool, m: &Motion, mname: &str) -> (String, usize) {
    let eps = band().zero();
    let head = format!(
        "{} | {} | {} | eps {:e}",
        pose.name,
        if a_first { "A,B" } else { "B,A" },
        mname,
        eps
    );
    let (sa, sb) = (pose.a.moved(m).surface(), pose.b.net.moved(m).surface());
    let lane = Some(SsiLane::marched());
    let t0 = Instant::now();
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if a_first {
            spline_pair_section(&sa, &sb, KnownPair::default(), lane, band())
        } else {
            spline_pair_section(&sb, &sa, KnownPair::default(), lane, band())
        }
    }));
    let t_read = t0.elapsed().as_secs_f64();
    let section = match read {
        Err(_) => return (format!("{head} | FINDING PANIC in read"), 1),
        Ok(Err(e)) => {
            return (
                format!("{head} | read {t_read:.2}s | READ-REFUSED {}", short(format!("{e:?}"), 160)),
                0,
            );
        }
        Ok(Ok(s)) => s,
    };
    let listed: Vec<String> = section
        .counted()
        .map(|cs| {
            cs.iter()
                .map(|c| match &c.carrier {
                    ClassCarrier::Fitted(f) => match f.as_ref() {
                        Ok(c) => {
                            let rung = match c.certificate.as_ref().and_then(|c| c.limbs()).map(|l| l.tube) {
                                Some(crate::ssi::SsiTube::TwoChart { rung, .. }) => rung,
                                _ => f64::NAN,
                            };
                            format!(
                                "ok(pad {:.2e} = {:.2} rungs, hull_sup {:.1e}, boxes {})",
                                c.pad,
                                c.pad / rung,
                                c.certificate.as_ref().and_then(|c| c.limbs()).map_or(f64::NAN, |l| l.hull_sup),
                                c.boxes.len()
                            )
                        }
                        Err(e) => format!("ERR({})", short(format!("{e:?}"), 110)),
                    },
                    other => format!("other({})", short(format!("{other:?}"), 50)),
                })
                .collect()
        })
        .unwrap_or_default();
    let carried = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        section.carry(lane, band())
    })) {
        Err(_) => return (format!("{head} | FINDING PANIC in carry"), 1),
        Ok(Err(e)) => {
            return (
                format!(
                    "{head} | read {t_read:.2}s | CARRY-REFUSED {} | {}",
                    short(format!("{e:?}"), 120),
                    listed.join("; ")
                ),
                0,
            );
        }
        Ok(Ok(c)) => c,
    };
    let comps = carried.components();
    let orc = oracle(&pose.a, &pose.b);
    let mut findings = Vec::new();
    let mut map: Vec<Option<usize>> = vec![None; orc.labels.max(1) + 1];
    let mut escal = 0usize;
    let mut on = 0usize;
    let mut worst_off = 0.0f64; // from_carrier / pad
    let mut near_on = 0.0f64; // farthest (in pads) an off-point read on
    let mut near_on_eps = 0.0f64;
    let mut off_wrong = 0usize;
    let (mut off_none, mut off_on, mut off_esc) = (0usize, 0usize, 0usize);
    let pad_max = comps.iter().map(|c| c.pad).fold(0.0, f64::max);
    for (n, o) in orc.pts.iter().enumerate() {
        let world = m.apply(o.p);
        let mut sites = vec![world];
        if n % 3 == 0 {
            for k in 0..3 {
                for sg in [-0.5, 0.5] {
                    let mut q = world;
                    q[k] += sg * eps;
                    sites.push(q);
                }
            }
        }
        let mut own = None;
        for q in sites {
            match carried.site(p3(q), band()) {
                Ok(SiteReading::OnArc(foot)) => {
                    on += 1;
                    let k = foot.component;
                    own.get_or_insert(k);
                    let off = from_carrier(&comps[k], p3(q));
                    worst_off = worst_off.max(off / comps[k].pad);
                    if off > comps[k].pad + eps {
                        findings.push(format!("on-point past its pad: {off:e} > {:e}", comps[k].pad));
                    }
                    if o.label >= 0 && orc.labels == comps.len() {
                        let slot = &mut map[o.label as usize];
                        match *slot {
                            None => *slot = Some(k),
                            Some(j) if j != k => findings.push(format!(
                                "oracle component {} reads on {j} and on {k} at uv {:?}",
                                o.label, o.uv
                            )),
                            _ => {}
                        }
                    }
                }
                Ok(SiteReading::AtNode(_)) => findings.push("a site at a node".to_owned()),
                Err(SiteRefusal::Desync(why)) => {
                    let d = comps
                        .iter()
                        .map(|c| from_carrier(c, p3(q)))
                        .fold(f64::INFINITY, f64::min);
                    findings.push(format!(
                        "SECTION POINT DESYNC `{why}` at uv {:?} (label {}), {d:.2e} from the nearest carrier",
                        o.uv, o.label
                    ));
                }
                Err(_) => escal += 1,
            }
        }
        // Off the section along the scanned iso-line, at set distances.
        if n % 2 == 0 {
            let step = 1e-6;
            let at = |d: f64| {
                if o.along_v {
                    pose.a.eval(o.uv.0, (o.uv.1 + d).clamp(0.0, 1.0))
                } else {
                    pose.a.eval((o.uv.0 + d).clamp(0.0, 1.0), o.uv.1)
                }
            };
            let speed = dist(at(step), at(-step)) / (2.0 * step);
            for mult in [3.0 * eps, 30.0 * eps, 300.0 * eps, 0.5 * pad_max, 1.5 * pad_max, 3.0 * pad_max, 10.0 * pad_max] {
                for sg in [-1.0, 1.0] {
                    let q = at(sg * mult / (m.s * speed));
                    let d = dist(q, o.p) * m.s;
                    if d < 0.5 * mult {
                        continue; // clamped at the border
                    }
                    match carried.site(p3(m.apply(q)), band()) {
                        Ok(SiteReading::OnArc(foot)) => {
                            off_on += 1;
                            let k = foot.component;
                            near_on = near_on.max(d / comps[k].pad);
                            near_on_eps = near_on_eps.max(d / eps);
                            if own.is_some_and(|j| j != k) {
                                off_wrong += 1;
                            }
                        }
                        Ok(_) => {}
                        Err(SiteRefusal::Desync(_)) => off_none += 1,
                        Err(_) => off_esc += 1,
                    }
                }
            }
        }
    }
    // Two oracle components on one carried component.
    for i in 0..map.len() {
        for j in i + 1..map.len() {
            if map[i].is_some() && map[i] == map[j] {
                findings.push(format!("oracle components {i} and {j} both read on {:?}", map[i]));
            }
        }
    }
    let mut dedup = findings.clone();
    dedup.sort();
    dedup.dedup();
    let line = format!(
        "{head} | read {t_read:.2}s | CARRIED {} comps (oracle {} labels, {} pts) | {} | on {on} esc {escal} | worst off/pad {worst_off:.3} | off-points: none {off_none} on {off_on} esc {off_esc} wrong-comp {off_wrong} farthest-on {near_on:.2} pads = {near_on_eps:.0} eps{}",
        comps.len(),
        orc.labels,
        orc.pts.len(),
        listed.join("; "),
        if dedup.is_empty() {
            String::new()
        } else {
            format!(" | FINDING x{}: {}", findings.len(), short(dedup.join(" ## "), 900))
        }
    );
    (line, findings.len())
}

/// The fixture wall of the rows: `y = 1.15 − 0.15 (z − 1)²` over
/// `x ∈ [−1, 1]`, `z ∈ [0, 2]`.
fn bulged() -> Net {
    Net::make(1, &[], 2, &[], |gu, gv, _, j| {
        ([-1.0 + 2.0 * gu, [1.0, 1.3, 1.0][j], 2.0 * gv], 1.0)
    })
}

fn flat(c: f64) -> Sheet {
    Sheet::make(
        1,
        &[],
        1,
        &[],
        |g, _| -1.4 + 2.8 * g,
        |g, _| -0.3 + 2.6 * g,
        move |_, _, _, _| c,
        0.0,
    )
}

/// `y = c + by·x + k·x²` over the wide rectangle.
fn quad(c: f64, by: f64, k: f64) -> Sheet {
    let (x0, x1) = (-1.4f64, 1.4f64);
    let y = move |x: f64| c + by * x + k * x * x;
    let mid = c + by * 0.5 * (x0 + x1) + k * x0 * x1;
    Sheet::make(
        2,
        &[],
        1,
        &[],
        |g, _| x0 + (x1 - x0) * g,
        |g, _| -0.3 + 2.6 * g,
        move |_, _, i, _| [y(x0), mid, y(x1)][i],
        0.0,
    )
}

fn poses() -> Vec<Pose> {
    let mut out = Vec::new();
    let mut add = |name: String, a: Net, b: Sheet, extra: &[u8]| {
        out.push(Pose {
            name,
            a,
            b,
            extra: extra.to_vec(),
        })
    };
    // F1: two straight arcs 2δ apart.
    for d in [0.3f64, 0.09, 0.03, 0.01, 3e-3, 1e-3, 3e-4, 1e-4, 1e-5] {
        add(
            format!("F1 two-arcs delta={d:e}"),
            bulged(),
            flat(1.15 - 0.15 * d * d),
            if d == 0.09 || d == 0.01 { &[1, 2, 3, 4, 5, 6] } else if d == 0.03 || d == 3e-3 || d == 0.3 { &[4, 5] } else { &[] },
        );
    }
    // F13: long walls, the same two arcs.
    for l in [4.0f64, 16.0] {
        for d in [0.09f64, 0.03, 3e-3] {
            let a = Net::make(1, &[], 2, &[], move |gu, gv, _, j| {
                ([l * (-1.0 + 2.0 * gu), [1.0, 1.3, 1.0][j], 2.0 * gv], 1.0)
            });
            let c = 1.15 - 0.15 * d * d;
            let b = Sheet::make(
                1,
                &[],
                1,
                &[],
                move |g, _| l * (-1.4 + 2.8 * g),
                |g, _| -0.3 + 2.6 * g,
                move |_, _, _, _| c,
                0.0,
            );
            add(format!("F13 long walls L={l} delta={d:e}"), a, b, &[4]);
        }
    }
    // F14: two arcs that near each other to 2δ at x = 0 and part again.
    for d in [0.03f64, 0.01, 3e-3, 1e-3] {
        add(
            format!("F14 arcs nearing to delta={d:e}"),
            bulged(),
            quad(1.15 - 0.15 * d * d, 0.0, -0.15 * 0.05),
            &[4],
        );
    }
    // F2: a loop of radius r (in the form's units).
    for r in [0.1f64, 0.03, 0.01, 1e-3, 1e-4, 1e-5, 3e-7] {
        add(
            format!("F2 loop r={r:e}"),
            bulged(),
            quad(1.15 - r * r, 0.0, 0.3),
            if r == 0.1 || r == 0.01 { &[1, 2, 3] } else { &[] },
        );
    }
    // F3: degrees 1..5 on each wall, with and without interior knots.
    for (pa, pb) in [(1, 1), (2, 1), (3, 2), (4, 3), (5, 5), (2, 5), (5, 1), (3, 3)] {
        for knotted in [false, true] {
            let ia: &[f64] = if knotted { &[0.3, 0.5, 0.8] } else { &[] };
            let ib: &[f64] = if knotted { &[0.25, 0.6] } else { &[] };
            let a = Net::make(pa.max(1), ia, pa, ia, |gu, gv, _, _| {
                (
                    [
                        -1.0 + 2.0 * gu,
                        1.0 + 0.3 * (std::f64::consts::PI * gv).sin() * (1.0 + 0.2 * gu),
                        2.0 * gv,
                    ],
                    1.0,
                )
            });
            let b = Sheet::make(
                pb,
                ib,
                pb,
                ib,
                |g, _| -1.4 + 2.8 * g,
                |g, _| -0.3 + 2.6 * g,
                |gu, gv, _, _| 1.12 + 0.05 * gu + 0.04 * (gv - 0.5) + 0.03 * (3.0 * gu).sin(),
                0.0,
            );
            add(
                format!("F3 deg A{pa} B{pb} knots {knotted}"),
                a,
                b,
                if pa == 3 && knotted { &[2] } else { &[] },
            );
        }
    }
    // F3k: the arc along a knot line of each wall (z = 1 is A's v = 0.5 and
    // B's t = 0.5).
    for tilt in [0.5f64, 0.05] {
        let a = Net::make(1, &[], 2, &[0.5], |gu, gv, _, j| {
            // z = 2v exactly (Greville), y a bump symmetric about v = 0.5.
            ([-1.0 + 2.0 * gu, [1.0, 1.2, 1.2, 1.0][j], 2.0 * gv], 1.0)
        });
        // y(v = 0.5) of A: the knot's point.
        let ya = a.eval(0.3, 0.5)[1];
        let b = Sheet::make(
            1,
            &[],
            2,
            &[0.5],
            |g, _| -1.4 + 2.8 * g,
            |g, _| -0.3 + 2.6 * g,
            // linear in z through (z = 1, ya): y = ya + tilt (z − 1), z = −0.3 + 2.6 gv
            move |_, gv, _, _| ya + tilt * (-0.3 + 2.6 * gv - 1.0),
            0.0,
        );
        add(format!("F3k arc along a knot line tilt={tilt}"), a, b, &[]);
    }
    // F4: twisted charts.
    for th in [0.3f64, std::f64::consts::FRAC_PI_4, 1.2] {
        let a = Net::make(2, &[], 3, &[0.4], |gu, gv, _, _| {
            (
                [
                    -1.0 + 2.0 * gu + 0.35 * (gv - 0.5),
                    1.0 + 0.3 * (std::f64::consts::PI * gv).sin() + 0.1 * gu * gv,
                    2.0 * gv + 0.3 * (gu - 0.5) * (gv - 0.2),
                ],
                1.0,
            )
        });
        let b = Sheet::make(
            2,
            &[],
            2,
            &[],
            |g, _| -2.4 + 4.8 * g,
            |g, _| -2.4 + 4.8 * g,
            |gu, gv, _, _| 1.1 + 0.08 * (gu - 0.5) - 0.06 * (gv - 0.5) + 0.2 * (gu - 0.5) * (gv - 0.5),
            th,
        );
        add(format!("F4 twisted theta={th:.2}"), a, b, if th < 0.5 { &[2] } else { &[] });
    }
    // F5: rational walls.
    {
        let r2 = std::f64::consts::FRAC_1_SQRT_2;
        // A quarter cylinder about the x axis: y² + z² = 1.21, rational in v.
        let a = Net::make(1, &[], 2, &[], move |gu, _, _, j| {
            (
                [-1.0 + 2.0 * gu, [1.1, 1.1, 0.0][j], [0.0, 1.1, 1.1][j]],
                [1.0, r2, 1.0][j],
            )
        });
        for (c, by) in [(0.6, 0.1), (0.9, 0.0), (1.05, 0.02)] {
            add(format!("F5 quarter-cylinder c={c} by={by}"), a.clone(), quad(c, by, 0.05), if c == 0.6 { &[1, 2] } else { &[] });
        }
        let a = Net::make(3, &[0.5], 3, &[], |gu, gv, i, j| {
            (
                [-1.0 + 2.0 * gu, 1.0 + 0.3 * (std::f64::consts::PI * gv).sin(), 2.0 * gv],
                1.0 + 0.8 * ((i * 3 + j * 5) % 4) as f64 / 3.0,
            )
        });
        add("F5 uneven weights x flat".to_owned(), a.clone(), flat(1.2), &[2]);
        add("F5 uneven weights x quad".to_owned(), a, quad(1.12, 0.01, 0.01), &[]);
    }
    // F6: uneven speed.
    for (k, xs) in [vec![-1.0, -0.9, 1.0], vec![-1.0, -0.99, -0.9, 1.0], vec![-1.0, 0.9, 0.99, 1.0]]
        .into_iter()
        .enumerate()
    {
        let p = xs.len() - 1;
        let xa = xs.clone();
        let a = Net::make(p, &[], 2, &[], move |_, gv, i, j| {
            ([xa[i], [1.0, 1.3, 1.0][j], 2.0 * gv], 1.0)
        });
        add(format!("F6 uneven A#{k} x bent"), a.clone(), quad(1.12, 0.01, 0.01), &[]);
        let xb: Vec<f64> = xs.iter().map(|x| 1.4 * x).collect();
        let b = Sheet::make(
            p,
            &[],
            1,
            &[],
            move |_, i| xb[i],
            |g, _| -0.3 + 2.6 * g,
            |gu, gv, _, _| 1.1 + 0.03 * gu + 0.02 * gv,
            0.0,
        );
        add(format!("F6 uneven A#{k} x uneven B"), a, b, &[]);
    }
    // F8: a low angle between the walls: the sheet is the wall's own
    // profile leaning by th about the line x = 0.1.
    for th in [0.3f64, 0.1, 0.03, 0.01, 1e-3, 1e-4] {
        let b = Sheet::make(
            1,
            &[],
            2,
            &[],
            |g, _| -1.4 + 2.8 * g,
            |g, _| -0.3 + 2.6 * g,
            // y = 1.15 − 0.15 (z − 1)² over z ∈ [−0.3, 2.3], leaning by th about x = 0.1
            move |gu, _, _, j| {
                [1.15 - 0.15 * 1.69, 1.15 + 0.15 * 1.69, 1.15 - 0.15 * 1.69][j] + th * (-1.4 + 2.8 * gu - 0.1)
            },
            0.0,
        );
        add(format!("F8 low angle th={th:e}"), bulged(), b, if th == 0.03 { &[2] } else { &[] });
    }
    // F9: an arc along the wall's border z = 0, d inside it.
    for d in [0.1f64, 1e-2, 1e-3, 1e-5, 1e-7, 0.0] {
        let ya = 1.15 - 0.15 * (d - 1.0) * (d - 1.0);
        let b = Sheet::make(
            1,
            &[],
            1,
            &[],
            |g, _| -1.4 + 2.8 * g,
            |g, _| -0.3 + 2.6 * g,
            move |_, gv, _, _| ya + 5.0 * (-0.3 + 2.6 * gv - d),
            0.0,
        );
        add(format!("F9 arc along the border, d={d:e}"), bulged(), b, &[]);
    }
    // F9b: arcs that end on the sheet's border, inside the wall; and one
    // through the wall's corner region at a low angle to its side.
    {
        let small = |x0: f64, x1: f64, c: f64| {
            Sheet::make(
                1,
                &[],
                1,
                &[],
                move |g, _| x0 + (x1 - x0) * g,
                |g, _| 0.2 + 1.6 * g,
                move |_, _, _, _| c,
                0.0,
            )
        };
        add("F9b ends on the sheet's sides".to_owned(), bulged(), small(-0.5, 0.6, 1.1488), &[2]);
        add("F9b one end on each".to_owned(), bulged(), small(-0.5, 1.6, 1.1488), &[]);
        // leaves the wall's side z = 0 at a low angle: y = 1 + s·(x + 0.3) meets the wall near z ≈ 0.
        for s in [0.3f64, 0.03] {
            add(format!("F9b leaves the side z=0 at slope {s}"), bulged(), quad(1.0 + 0.3 * s, s, 0.0), &[]);
        }
    }
    // F10: a wall that folds back: z is not monotone in v, so one flat
    // sheet meets three stretches of it near one another in space.
    for gap in [0.2f64, 0.02, 2e-3, 2e-5, 2e-7] {
        // y(v) rises, falls by `gap`, rises: cubic Bezier heights.
        let a = Net::make(1, &[], 3, &[], move |gu, _, _, j| {
            (
                [-1.0 + 2.0 * gu, [1.0, 1.4, 1.0 - 3.0 * gap, 1.4][j], [0.0, 1.0, 1.0, 2.0][j]],
                1.0,
            )
        });
        // local max/min of y(v): sample.
        let ys: Vec<f64> = (0..=2000).map(|i| a.eval(0.5, i as f64 / 2000.0)[1]).collect();
        let mut hi = 0.0;
        let mut lo = 0.0;
        for i in 1..2000 {
            if ys[i] > ys[i - 1] && ys[i] >= ys[i + 1] {
                hi = ys[i];
            }
            if ys[i] < ys[i - 1] && ys[i] <= ys[i + 1] {
                lo = ys[i];
            }
        }
        if hi > lo && lo > 0.0 {
            add(format!("F10 fold gap={gap:e} three arcs"), a.clone(), flat(0.5 * (hi + lo)), &[]);
            add(format!("F10 fold gap={gap:e} near miss under the fold"), a.clone(), flat(lo - 0.3 * (hi - lo)), &[]);
        }
    }
    // F12: a wall closed in u (a tube, its seam a line of the chart's two sides).
    {
        let r2 = std::f64::consts::FRAC_1_SQRT_2;
        let ring = [0.25, 0.25, 0.5, 0.5, 0.75, 0.75];
        // unit circle's nine controls from angle 0, counter-clockwise
        let cs: [(f64, f64); 9] = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
        // axis along y, about (0, ·, 1), radius 0.5: the seam at (0.5, y, 1).
        let ring_y = Net::make(2, &ring, 1, &[], move |_, gv, i, _| {
            ([0.5 * cs[i].0, 0.4 + 1.2 * gv, 1.0 + 0.5 * cs[i].1], if i % 2 == 1 { r2 } else { 1.0 })
        });
        for (c, by) in [(1.0, 0.2), (1.0, 0.0), (0.9, 0.7)] {
            add(format!("F12 section goes round a closed wall c={c} by={by}"), ring_y.clone(), quad(c, by, 0.0), if by == 0.2 { &[2] } else { &[] });
        }
        // axis along z through (0, 0.7, ·), radius 0.5: the seam along the top line x = 0, y = 1.2.
        let ring_z = Net::make(2, &ring, 1, &[], move |_, gv, i, _| {
            ([0.5 * cs[i].1, 0.7 + 0.5 * cs[i].0, 2.0 * gv], if i % 2 == 1 { r2 } else { 1.0 })
        });
        // a sheet dipping under the top line about z = 1: y = 1.2 − d + k (z − 1)²
        for (d, k) in [(0.02f64, 0.3f64), (0.002, 0.3)] {
            let (z0, z1) = (-0.3f64, 2.3f64);
            let y = move |z: f64| 1.2 - d + k * (z - 1.0) * (z - 1.0);
            let b = Sheet::make(
                1,
                &[],
                2,
                &[],
                |g, _| -1.4 + 2.8 * g,
                move |g, _| z0 + (z1 - z0) * g,
                move |_, _, _, j| [y(z0), 1.2 - d + k * (z0 - 1.0) * (z1 - 1.0), y(z1)][j],
                0.0,
            );
            add(format!("F12 loop across the seam d={d}"), ring_z.clone(), b, &[]);
        }
        // two rulings either side of the seam, 2w apart
        for c in [1.19f64, 1.1999] {
            add(format!("F12 two rulings beside the seam c={c}"), ring_z.clone(), flat(c), &[]);
        }
        // the whole tube cut lengthwise far from the seam
        add("F12 two rulings far from the seam".to_owned(), ring_z.clone(), flat(0.7), &[]);
    }
    // F11: many arcs: a wavy sheet across the bulged wall.
    {
        let b = Sheet::make(
            3,
            &[0.2, 0.4, 0.6, 0.8],
            1,
            &[],
            |g, _| -1.4 + 2.8 * g,
            |g, _| -0.3 + 2.6 * g,
            |_, _, i, _| 1.13 + 0.03 * if i % 2 == 0 { 1.0 } else { -1.0 },
            0.0,
        );
        add("F11 wavy sheet, several arcs and loops".to_owned(), bulged(), b, &[2]);
    }
    out
}

fn motion(k: u8) -> (Motion, &'static str) {
    match k {
        0 => (Motion::id(), "home"),
        1 => (Motion::far(false), "60m"),
        2 => (Motion::far(true), "60m turned"),
        4 => {
            let mut m = Motion::id();
            m.r = rot_axis([0.0, 1.0, 0.0], std::f64::consts::FRAC_PI_4);
            (m, "turned45y")
        }
        5 => {
            let mut m = Motion::id();
            m.r = rot_axis([0.3, -0.5, 0.81], 0.7);
            (m, "turned")
        }
        6 => {
            let mut m = Motion::id();
            m.r = rot_axis([0.0, 1.0, 0.0], std::f64::consts::FRAC_PI_4);
            m.t = [-55.0, 20.0, 5.0];
            (m, "far45y")
        }
        _ => {
            let mut m = Motion::id();
            m.s = 1e-2;
            (m, "scale 1e-2")
        }
    }
}

#[test]
fn rv_sweep() {
    let filter = std::env::var("RV_FILTER").unwrap_or_default();
    let shard: Option<(usize, usize)> = std::env::var("RV_SHARD").ok().map(|s| {
        let (a, b) = s.split_once('/').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let mut total = 0;
    let mut n = 0usize;
    for pose in poses() {
        if !pose.name.contains(&filter) {
            continue;
        }
        let mut ms = vec![0u8];
        ms.extend(&pose.extra);
        for k in ms {
            for a_first in [true, false] {
                n += 1;
                if shard.is_some_and(|(i, of)| n % of != i) {
                    continue;
                }
                let (m, name) = motion(k);
                let (line, f) = run(&pose, a_first, &m, name);
                println!("RV {line}");
                total += f;
            }
        }
    }
    println!("RV TOTAL FINDINGS {total}");
}

/// The oracle against itself: its points lie on both of its walls, read
/// by the kernel's own evaluator (the one check the two share).
#[test]
fn rv_oracle_self_check() {
    for pose in poses() {
        let orc = oracle(&pose.a, &pose.b);
        let (Surface::Nurbs(na), Surface::Nurbs(nb)) = (pose.a.surface(), pose.b.net.surface()) else {
            unreachable!()
        };
        let mut worst = 0.0f64;
        for o in &orc.pts {
            let q = na.eval(o.uv.0, o.uv.1);
            worst = worst.max(dist([q.x, q.y, q.z], o.p));
            let g = pose.b.above(o.p).unwrap().abs();
            worst = worst.max(g);
        }
        for i in 0..=7 {
            for j in 0..=7 {
                let q = nb.eval(i as f64 / 7.0, j as f64 / 7.0);
                let own = pose.b.net.eval(i as f64 / 7.0, j as f64 / 7.0);
                worst = worst.max(dist([q.x, q.y, q.z], own));
                if i > 0 && i < 7 && j > 0 && j < 7 {
                    worst = worst.max(pose.b.above(own).map_or(1.0, f64::abs));
                }
            }
        }
        println!("RV-ORACLE {} | {} pts {} labels | worst {worst:e}", pose.name, orc.pts.len(), orc.labels);
    }
}

/// Both orders of every pose, turned and not: what each reads, and how far
/// the one's carriers stand from the other's.
#[test]
fn rv_orders() {
    let filter = std::env::var("RV_FILTER").unwrap_or_default();
    let shard: Option<(usize, usize)> = std::env::var("RV_SHARD").ok().map(|s| {
        let (a, b) = s.split_once('/').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let lane = Some(SsiLane::marched());
    let mut n = 0usize;
    for pose in poses() {
        if !pose.name.contains(&filter) {
            continue;
        }
        let mut ms = vec![0u8, 4, 5];
        ms.extend(pose.extra.iter().filter(|k| **k != 4 && **k != 5));
        for k in ms {
            n += 1;
            if shard.is_some_and(|(i, of)| n % of != i) {
                continue;
            }
            let (m, name) = motion(k);
            let (sa, sb) = (pose.a.moved(&m).surface(), pose.b.net.moved(&m).surface());
            let mut out = Vec::new();
            for (x, y) in [(&sa, &sb), (&sb, &sa)] {
                let t = Instant::now();
                let got = spline_pair_section(x, y, KnownPair::default(), lane, band())
                    .map_err(|e| format!("READ {}", short(format!("{e:?}"), 60)))
                    .and_then(|s| {
                        s.carry(lane, band())
                            .map_err(|e| format!("CARRY {}", short(format!("{e:?}"), 90)))
                    });
                out.push((got, t.elapsed().as_secs_f64()));
            }
            let head = format!(
                "ORD {} | {name} | {:.1}s {:.1}s",
                pose.name, out[0].1, out[1].1
            );
            match (&out[0].0, &out[1].0) {
                (Err(a), Err(b)) => println!("{head} | {} refused: {a} // {b}", if a == b { "BOTH" } else { "UNLIKE" }),
                (Ok(_), Err(e)) | (Err(e), Ok(_)) => println!("{head} | FINDING ONE ORDER REFUSES: {e}"),
                (Ok(a), Ok(b)) => {
                    let (a, b) = (a.components(), b.components());
                    let rungs = |c: &CarriedComponent<f64>| {
                        match c.certificate.as_ref().and_then(|c| c.limbs()).map(|l| l.tube) {
                            Some(crate::ssi::SsiTube::TwoChart { rung, .. }) => c.pad / rung,
                            _ => f64::NAN,
                        }
                    };
                    let same = a.len() == b.len()
                        && a.iter().zip(b).all(|(x, y)| format!("{:?}", x.carrier) == format!("{:?}", y.carrier));
                    let mut far = 0.0f64;
                    for x in a {
                        let d = b
                            .iter()
                            .map(|y| {
                                (0..=40).fold(0.0f64, |w, i| {
                                    let t = x.span.0 + (x.span.1 - x.span.0) * f64::from(i) / 40.0;
                                    w.max(from_carrier(y, x.carrier.eval(t)))
                                })
                            })
                            .fold(f64::INFINITY, f64::min);
                        far = far.max(d);
                    }
                    let w = |cs: &[CarriedComponent<f64>]| cs.iter().map(rungs).fold(0.0, f64::max);
                    println!(
                        "{head} | {} vs {} comps, {} | farthest {far:.1e} | rungs {:.2} vs {:.2}{}",
                        a.len(), b.len(), if same { "bitwise" } else { "not bitwise" }, w(a), w(b),
                        if a.len() == b.len() { "" } else { " | FINDING COUNTS" }
                    );
                }
            }
        }
    }
}
