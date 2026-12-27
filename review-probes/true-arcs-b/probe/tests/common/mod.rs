//! Shared by the hunts: prisms along any axis with coordinates in quarters,
//! the touching document, the six operations, and two volume oracles that
//! use nothing of the kernel.
#![allow(dead_code, clippy::all)]

use geom_core::{Bounds, Decide, Point3, Tol};
use topo::test_support::{self as fx, finished};
use topo::{AtRestBody, Body, BooleanError, BooleanErrorKind, BooleanResult};

pub type Out<T> = Result<BooleanResult<T>, BooleanError>;

pub trait Scalar: topo::AtRestPolicy<Finished = AtRestBody<Self>> + Decide + Bounds {}
impl<T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds> Scalar for T {}

pub fn tol() -> Tol {
    Tol::witness()
}

/// A prism along `axis` (0 = x, 1 = y, 2 = z) over a profile in the two
/// following axes, cyclically, from `w.0` to `w.1`, all in quarters.
#[derive(Clone, Debug)]
pub struct Prism<T> {
    pub axis: usize,
    pub profile: Vec<(T, T)>,
    pub w: (T, T),
}

pub fn lift<T: Scalar>(p: &Prism<f64>) -> Prism<T> {
    let k = T::from_f64;
    Prism {
        axis: p.axis,
        profile: p.profile.iter().map(|&(u, v)| (k(u), k(v))).collect(),
        w: (k(p.w.0), k(p.w.1)),
    }
}

pub fn px(profile: &[(f64, f64)], w: (f64, f64)) -> Prism<f64> {
    Prism {
        axis: 0,
        profile: profile.to_vec(),
        w,
    }
}

pub fn pax(axis: usize, profile: &[(f64, f64)], w: (f64, f64)) -> Prism<f64> {
    Prism {
        axis,
        profile: profile.to_vec(),
        w,
    }
}

pub fn rect(u: (f64, f64), v: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)]
}

pub fn build<T: Scalar>(p: &Prism<T>) -> AtRestBody<T> {
    let mut body = Body::<T>::new();
    let quarter = |v: T| v * T::from_f64(0.25);
    let idx: Vec<(f64, f64)> = (0..p.profile.len()).map(|i| (i as f64, 0.0)).collect();
    let at = |i: f64, _: f64, end: f64| {
        let (u, v) = p.profile[i as usize].clone();
        let w = if end == 0.0 { p.w.0.clone() } else { p.w.1.clone() };
        let (u, v, w) = (quarter(u), quarter(v), quarter(w));
        match p.axis {
            0 => Point3::new(w, u, v),
            1 => Point3::new(v, w, u),
            _ => Point3::new(u, v, w),
        }
    };
    fx::prism_ops(&mut body, &idx, (0.0, 1.0), at, fx::FaceGeometry::Certified, tol());
    fx::describe_as_intersections(&mut body, tol());
    finished("a prism", body, tol())
}

pub fn unite<T: Scalar>(a: &AtRestBody<T>, b: &AtRestBody<T>) -> Option<AtRestBody<T>> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => Some(r.body),
        _ => None,
    }
}

/// The union of some prisms, left to right; `None` where a union refuses.
pub fn solid<T: Scalar>(prisms: &[Prism<T>]) -> Option<AtRestBody<T>> {
    let mut it = prisms.iter();
    let mut body = build(it.next()?);
    for p in it {
        body = unite(&body, &build(p))?;
    }
    Some(body)
}

/// The author's touching document as prisms: a box on two wedges either side
/// of `w = w0`, about `axis`, its profile moved by `d`. The face at `w = w0`
/// touches itself at profile `(5, 3) + d`.
pub fn touching(axis: usize, d: (f64, f64), w0: f64, top: f64, foot: f64) -> Vec<Prism<f64>> {
    let m = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> {
        pts.iter().map(|&(u, v)| (u + d.0, v + d.1)).collect()
    };
    vec![
        pax(axis, &m(&rect((4.0, top), (3.0, 4.0))), (w0, w0 + 1.0)),
        pax(axis, &m(&[(foot, 2.0), (5.0, 2.0), (5.0, 3.0)]), (w0, w0 + 1.0)),
        pax(axis, &m(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)]), (w0 - 1.0, w0)),
    ]
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Said {
    Builds(f64),
    Unnamed(f64),
    Refuses(BooleanErrorKind),
    Panics,
}

pub fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties_structural(body, tol()).unwrap().volume
}

pub fn said(out: Out<f64>) -> Said {
    match out {
        Ok(BooleanResult::Empty) => Said::Builds(0.0),
        Ok(BooleanResult::Body(r)) => {
            let v = volume(&r.body);
            if r.holdings.faces().all(|(_, held)| held.faces().is_some()) {
                Said::Builds(v)
            } else {
                Said::Unnamed(v)
            }
        }
        Err(why) => Said::Refuses(why.kind()),
    }
}

pub const OPS: [(&str, bool); 6] = [
    ("a|b", false),
    ("b|a", true),
    ("a&b", false),
    ("b&a", true),
    ("a-b", false),
    ("b-a", true),
];

pub fn operate<T: Scalar>(k: usize, a: &AtRestBody<T>, b: &AtRestBody<T>) -> Out<T> {
    let (x, y) = if OPS[k].1 { (b, a) } else { (a, b) };
    match k / 2 {
        0 => topo::union(x, y, tol()),
        1 => topo::intersect(x, y, tol()),
        _ => topo::subtract(x, y, tol()),
    }
}

// ---------------------------------------------------------------- oracles

fn uvw(axis: usize, p: [f64; 3]) -> (f64, f64, f64) {
    match axis {
        0 => (p[1], p[2], p[0]),
        1 => (p[2], p[0], p[1]),
        _ => (p[0], p[1], p[2]),
    }
}

pub fn holds(pr: &Prism<f64>, p: [f64; 3]) -> bool {
    let (u, v, w) = uvw(pr.axis, p);
    if w < pr.w.0 || w > pr.w.1 {
        return false;
    }
    let n = pr.profile.len();
    (0..n).all(|i| {
        let (a, b) = (pr.profile[i], pr.profile[(i + 1) % n]);
        (b.0 - a.0) * (v - a.1) - (b.1 - a.1) * (u - a.0) >= 0.0
    })
}

fn op_of(k: usize, in_a: bool, in_b: bool) -> bool {
    match k {
        0 | 1 => in_a || in_b,
        2 | 3 => in_a && in_b,
        4 => in_a && !in_b,
        _ => in_b && !in_a,
    }
}

/// The six volumes by sampling, with one standard deviation of each.
pub fn sampled(a: &[Prism<f64>], b: &[Prism<f64>], n: usize) -> [(f64, f64); 6] {
    let (lo, hi) = (0.0_f64, 8.0_f64);
    let mut s = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        lo + (hi - lo) * ((s >> 11) as f64 / (1u64 << 53) as f64)
    };
    let mut hits = [0usize; 6];
    for _ in 0..n {
        let p = [next(), next(), next()];
        let ia = a.iter().any(|pr| holds(pr, p));
        let ib = b.iter().any(|pr| holds(pr, p));
        for k in 0..6 {
            hits[k] += usize::from(op_of(k, ia, ib));
        }
    }
    let cube = (hi - lo).powi(3) / 64.0;
    hits.map(|h| {
        let f = h as f64 / n as f64;
        (f * cube, (f * (1.0 - f) / n as f64).sqrt() * cube)
    })
}

fn span(poly: &[(f64, f64)], y: f64) -> Option<(f64, f64)> {
    let n = poly.len();
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.0 - y) * (b.0 - y) <= 0.0 && a.0 != b.0 {
            let z = a.1 + (b.1 - a.1) * (y - a.0) / (b.0 - a.0);
            lo = lo.min(z);
            hi = hi.max(z);
        }
    }
    (lo < hi).then_some((lo, hi))
}

fn crossing(p: [(f64, f64); 2], q: [(f64, f64); 2]) -> Option<f64> {
    let d = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0, b.1 - a.1);
    let (r, s) = (d(p[0], p[1]), d(q[0], q[1]));
    let den = r.0 * s.1 - r.1 * s.0;
    if den == 0.0 {
        return None;
    }
    let w = d(p[0], q[0]);
    let t = (w.0 * s.1 - w.1 * s.0) / den;
    let u = (w.0 * r.1 - w.1 * r.0) / den;
    (t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0).then(|| p[0].0 + t * r.0)
}

/// The six volumes exactly, where every prism is along x: a sum over slabs of
/// x and strips of y between every corner and every crossing of two edges,
/// where the length held along z is linear.
pub fn exact(a: &[Prism<f64>], b: &[Prism<f64>]) -> Option<[f64; 6]> {
    if a.iter().chain(b).any(|p| p.axis != 0) {
        return None;
    }
    let mut xs: Vec<f64> = a.iter().chain(b).flat_map(|p| [p.w.0, p.w.1]).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    let mut vol = [0.0; 6];
    for x in xs.windows(2) {
        let mid = 0.5 * (x[0] + x[1]);
        let act = |ps: &[Prism<f64>]| -> Vec<Vec<(f64, f64)>> {
            ps.iter()
                .filter(|p| p.w.0 < mid && mid < p.w.1)
                .map(|p| p.profile.clone())
                .collect()
        };
        let (pa, pb) = (act(a), act(b));
        let all: Vec<&Vec<(f64, f64)>> = pa.iter().chain(&pb).collect();
        let mut ys: Vec<f64> = all.iter().flat_map(|p| p.iter().map(|c| c.0)).collect();
        let edges: Vec<[(f64, f64); 2]> = all
            .iter()
            .flat_map(|p| (0..p.len()).map(move |i| [p[i], p[(i + 1) % p.len()]]))
            .collect();
        for i in 0..edges.len() {
            for j in i + 1..edges.len() {
                ys.extend(crossing(edges[i], edges[j]));
            }
        }
        ys.sort_by(f64::total_cmp);
        ys.dedup();
        for y in ys.windows(2) {
            let ym = 0.5 * (y[0] + y[1]);
            let sa: Vec<(f64, f64)> = pa.iter().filter_map(|p| span(p, ym)).collect();
            let sb: Vec<(f64, f64)> = pb.iter().filter_map(|p| span(p, ym)).collect();
            let mut zs: Vec<f64> = sa.iter().chain(&sb).flat_map(|s| [s.0, s.1]).collect();
            zs.sort_by(f64::total_cmp);
            zs.dedup();
            for z in zs.windows(2) {
                let zm = 0.5 * (z[0] + z[1]);
                let ia = sa.iter().any(|s| s.0 < zm && zm < s.1);
                let ib = sb.iter().any(|s| s.0 < zm && zm < s.1);
                for k in 0..6 {
                    if op_of(k, ia, ib) {
                        vol[k] += (z[1] - z[0]) * (y[1] - y[0]) * (x[1] - x[0]) / 64.0;
                    }
                }
            }
        }
    }
    Some(vol)
}

/// A small generator.
pub struct Draw(pub u64);
impl Draw {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    pub fn of<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() % xs.len() as u64) as usize]
    }
}
