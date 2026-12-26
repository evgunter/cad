//! Review oracle: two faces drawn as sets of lattice triangles, exact.
#![allow(warnings, clippy::all, clippy::pedantic)]
use super::*;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::euler::MevSite;
use crate::test_support_fixtures::{plant_ring_face, prism_z};
use geom_core::Tol;
use std::collections::{BTreeMap, BTreeSet};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 11
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() % (1 << 30)) as f64 / (1u64 << 30) as f64
    }
}

const N: i32 = 4;
type P = (i32, i32); // doubled coordinates: corners even, centres odd
type Tri = (i32, i32, usize);

fn tri_points((i, j, k): Tri) -> [P; 3] {
    let c = (2 * i + 1, 2 * j + 1);
    let q = [(2 * i, 2 * j), (2 * i + 2, 2 * j), (2 * i + 2, 2 * j + 2), (2 * i, 2 * j + 2)];
    [q[k], q[(k + 1) % 4], c]
}
fn all_tris() -> Vec<Tri> {
    let mut v = vec![];
    for i in 0..N {
        for j in 0..N {
            for k in 0..4 {
                v.push((i, j, k));
            }
        }
    }
    v
}

/// Grows a set within `within`, by corners as well as by sides.
fn grow(rng: &mut Rng, within: &BTreeSet<Tri>, size: usize) -> BTreeSet<Tri> {
    let mut out = BTreeSet::new();
    if within.is_empty() {
        return out;
    }
    let w: Vec<Tri> = within.iter().copied().collect();
    out.insert(w[rng.below(w.len())]);
    for _ in 0..size * 6 {
        if out.len() >= size {
            break;
        }
        let t = w[rng.below(w.len())];
        if out.contains(&t) {
            continue;
        }
        let ps = tri_points(t);
        if out.iter().any(|&o| tri_points(o).iter().any(|p| ps.contains(p))) {
            out.insert(t);
        }
    }
    out
}

fn dir(a: P, b: P) -> f64 {
    ((b.1 - a.1) as f64).atan2((b.0 - a.0) as f64)
}

/// The boundary of `r` as closed loops, the passes of a pinch joined at random.
fn loops(rng: &mut Rng, r: &BTreeSet<Tri>) -> Option<Vec<Vec<P>>> {
    loops_at(rng, r, &BTreeSet::new())
}
fn loops_at(rng: &mut Rng, r: &BTreeSet<Tri>, own: &BTreeSet<P>) -> Option<Vec<Vec<P>>> {
    let mut half: BTreeSet<(P, P)> = BTreeSet::new();
    for &t in r {
        let p = tri_points(t);
        for k in 0..3 {
            half.insert((p[k], p[(k + 1) % 3]));
        }
    }
    let bound: Vec<(P, P)> = half.iter().copied().filter(|&(a, b)| !half.contains(&(b, a))).collect();
    let mut outs: BTreeMap<P, Vec<P>> = BTreeMap::new();
    let mut ins: BTreeMap<P, Vec<P>> = BTreeMap::new();
    for &(a, b) in &bound {
        outs.entry(a).or_default().push(b);
        ins.entry(b).or_default().push(a);
    }
    let mut next: BTreeMap<(P, P), P> = BTreeMap::new();
    let tau = std::f64::consts::TAU;
    for (&v, o) in &mut outs {
        o.sort_by(|a, b| dir(v, *a).total_cmp(&dir(v, *b)));
        let i = &ins[&v];
        // sector k: from o[k] round to the first in-ray.
        let ends: Vec<P> = o
            .iter()
            .map(|&s| {
                *i.iter()
                    .min_by(|a, b| {
                        let g = |p: P| (dir(v, p) - dir(v, s)).rem_euclid(tau);
                        g(**a).total_cmp(&g(**b))
                    })
                    .unwrap()
            })
            .collect();
        let k = o.len();
        let mut to: Vec<usize> = (0..k).collect();
        match rng.below(4) {
            _ if own.contains(&v) => {}
            0 => {}
            1 | 2 => {
                for (j, t) in to.iter_mut().enumerate() {
                    *t = (j + 1) % k;
                }
            }
            _ => {
                if k > 1 {
                    let j = rng.below(k);
                    to.swap(j, (j + 1) % k);
                }
            }
        }
        for j in 0..k {
            next.insert((ends[j], v), o[to[j]]);
        }
    }
    let mut left: BTreeSet<(P, P)> = bound.into_iter().collect();
    let mut out = vec![];
    while let Some(&s) = left.iter().next() {
        let mut lp = vec![];
        let mut at = s;
        loop {
            left.remove(&at);
            lp.push(at.0);
            at = (at.1, next[&at]);
            if at == s {
                break;
            }
        }
        // Straight passes: most are no corner.
        let n = lp.len();
        let kept: Vec<P> = (0..n)
            .filter(|&i| {
                let (a, b, c) = (lp[(i + n - 1) % n], lp[i], lp[(i + 1) % n]);
                let x = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
                let d = (b.0 - a.0) * (c.0 - b.0) + (b.1 - a.1) * (c.1 - b.1);
                !(x == 0 && d > 0) || (!own.contains(&b) && rng.below(8) == 0)
            })
            .map(|i| lp[i])
            .collect();
        if kept.len() < 3 {
            return None;
        }
        out.push(kept);
    }
    let area = |l: &Vec<P>| -> i32 {
        (0..l.len()).map(|i| { let (a, b) = (l[i], l[(i + 1) % l.len()]); a.0 * b.1 - a.1 * b.0 }).sum()
    };
    let outer: Vec<usize> = (0..out.len()).filter(|&i| area(&out[i]) > 0).collect();
    if outer.len() != 1 {
        return None;
    }
    out.swap(0, outer[0]);
    Some(out)
}

#[derive(Clone, Copy)]
struct Map {
    m: [f64; 6],
}
impl Map {
    fn of(rng: &mut Rng) -> Self {
        let t = rng.unit() * std::f64::consts::TAU;
        let (sx, sy, sh) = (0.4 + rng.unit(), 0.4 + rng.unit(), rng.unit() - 0.5);
        let (c, s) = (t.cos(), t.sin());
        Map { m: [c * sx, c * sh * sy - s * sy, s * sx, s * sh * sy + c * sy, rng.unit() * 3.0, rng.unit() * 3.0] }
    }
    fn at(&self, p: P) -> (f64, f64) {
        let (x, y) = (p.0 as f64, p.1 as f64);
        (self.m[0] * x + self.m[1] * y + self.m[4], self.m[2] * x + self.m[3] * y + self.m[5])
    }
}

/// A prism over the loops, `bottom` whether its bottom is the face asked.
fn solid<T: geom_core::Decide + crate::props::AtRestPolicy>(
    rng: &mut Rng,
    lps: &[Vec<P>],
    r: &BTreeSet<Tri>,
    map: Map,
    bottom: bool,
    struts: bool,
    w: T,
) -> (Body<T>, FaceKey) {
    let tol = Tol::witness();
    let ring: Vec<(f64, f64)> = lps[0].iter().map(|&p| map.at(p)).collect();
    let (z0, z1) = if bottom { (1.0, 2.0) } else { (0.0, 1.0) };
    let mut body = Body::<T>::new();
    let lift = |x: f64, y: f64, z: f64| Point3::new(T::from_f64(x) + w, T::from_f64(y) + w, T::from_f64(z));
    let prism = crate::test_support_fixtures::prism_ops(&mut body, &ring, (z0, z1), lift, crate::test_support_fixtures::FaceGeometry::Certified, tol);
    let top: Vec<_> = prism.struts.iter().map(|m| m.vertex).collect();
    let face = if bottom { prism.bottom.face } else { prism.seed.face };
    let pt = |p: P| {
        let (x, y) = map.at(p);
        Point3::new(T::from_f64(x) + w, T::from_f64(y) + w, T::from_f64(1.0))
    };
    let any = |body: &Body<T>| body.proven_face(face).half_edges().iter().copied().next().unwrap();
    for hole in &lps[1..] {
        // A hole runs clockwise with the face on its left: the membrane goes the other way.
        let mut rim: Vec<Point3<T>> = hole.iter().map(|&p| pt(p)).collect();
        if !bottom {
            rim.reverse();
        }
        let at = body.proven_face(face).half_edges().iter().copied().find(|&h| {
            let v = body.half_edges.get(h).unwrap().start;
            let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let d = p - rim[0];
            format!("{:?}", p) != format!("{:?}", rim[0])
        }).unwrap();
        plant_ring_face(&mut body, at, &rim, tol);
    }
    if struts && !bottom {
        // A strut along a lattice side inside the region, from a corner whose own pass holds it.
        let tris = |a: P, b: P| {
            r.iter().filter(|&&t| { let q = tri_points(t); q.contains(&a) && q.contains(&b) }).count()
        };
        let lp = &lps[0];
        for _ in 0..2 {
            let i = rng.below(lp.len());
            let (a, v, c) = (lp[(i + lp.len() - 1) % lp.len()], lp[i], lp[(i + 1) % lp.len()]);
            let q: Vec<P> = [(1, 1), (1, -1), (-1, 1), (-1, -1), (2, 0), (0, 2), (-2, 0), (0, -2)]
                .iter()
                .map(|d| (v.0 + d.0, v.1 + d.1))
                .filter(|&w| tris(v, w) == 2)
                .filter(|&w| {
                    let tau = std::f64::consts::TAU;
                    let g = |p: P| (dir(v, p) - dir(v, c)).rem_euclid(tau);
                    g(w) > 1e-6 && g(w) < g(a) - 1e-6
                })
                .collect();
            if q.is_empty() {
                continue;
            }
            let w = q[rng.below(q.len())];
            let he = body
                .proven_face(face)
                .half_edges()
                .iter()
                .copied()
                .find(|&h| body.half_edges.get(h).unwrap().start == top[i]);
            if let Some(he) = he {
                body.mev_line(MevSite::Fan { he1: he, he2: he }, pt(w), tol).unwrap();
            }
            break;
        }
    }
    (body, face)
}

#[derive(Default, Debug)]
struct Count {
    scenes: usize,
    share: usize,
    apart: usize,
    wrong_false: usize,
    wrong_true: usize,
    unread: usize,
    wrong_true_no_hole: usize,
    apart_no_hole: usize,
    holes: usize,
}

fn run<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(seed: u64, scenes: usize, struts: bool, tight: bool, w: T) -> Count {
    let mut rng = Rng(seed);
    let mut n = Count::default();
    let all: BTreeSet<Tri> = all_tris().into_iter().collect();
    while n.scenes < scenes {
        let size = 6 + rng.below(34);
        let mut a = grow(&mut rng, &all, size);
        let rest: BTreeSet<Tri> = all.difference(&a).copied().collect();
        let mut b = match rng.below(4) {
            0 => { let s = 4 + rng.below(20); grow(&mut rng, &all, s) }
            1 => { let s = 1 + rng.below(6); grow(&mut rng, &a, s) }
            _ => { let s = 4 + rng.below(30); grow(&mut rng, &rest, s) }
        };
        if tight {
            // A chunk held by its corners alone, or with one side of it open to more of `a`.
            let k = 1 + rng.below(3);
            b = grow(&mut rng, &all, k);
            let sides = |t: Tri| { let q = tri_points(t); [(q[1], q[0]), (q[2], q[1]), (q[0], q[2])] };
            let mut out: BTreeSet<Tri> = all.difference(&b).copied().collect();
            let hems: Vec<(P, P)> = b.iter().flat_map(|&t| sides(t)).collect();
            let spare = if rng.below(2) == 0 { hems[rng.below(hems.len())] } else { ((-1, -1), (-1, -1)) };
            out.retain(|&t| { let q = tri_points(t); !(0..3).any(|j| { let e = (q[j], q[(j + 1) % 3]); hems.contains(&e) && e != spare }) });
            for _ in 0..size * 6 {
                if a.len() >= size + 12 { break; }
                if a.len() > size || out.is_empty() { a = b.clone(); }
                let w: Vec<Tri> = out.iter().copied().collect();
                a = b.clone();
                for _ in 0..size * 4 {
                    let t = w[rng.below(w.len())];
                    let q = tri_points(t);
                    if a.iter().any(|&o| tri_points(o).iter().any(|p| q.contains(p))) { a.insert(t); }
                }
                break;
            }
        }
        if b.is_empty() {
            continue;
        }
        let (Some(la), Some(lb)) = (loops(&mut rng, &a), loops(&mut rng, &b)) else { continue };
        let map = Map::of(&mut rng);
        let opposite = rng.below(2) == 0;
        let (ba, fa) = solid::<T>(&mut rng, &la, &a, map, false, struts, w);
        let (bb, fb) = solid::<T>(&mut rng, &lb, &b, map, opposite, struts, w);
        let mut body = ba;
        let Ok(keys) = crate::graft_disjoint_all_keyed(&mut body, &bb) else { panic!("graft") };
        let geo = snapshot(&body);
        let (x, y) = (planar_face(&geo, fa).unwrap(), planar_face(&geo, keys.face(fb).unwrap()).unwrap());
        let facing = if opposite { Facing::Opposite } else { Facing::Same };
        let shares = a.intersection(&b).next().is_some();
        n.scenes += 1;
        n.holes += usize::from(la.len() > 1 || lb.len() > 1);
        if shares { n.share += 1 } else { n.apart += 1; n.apart_no_hole += usize::from(la.len() + lb.len() == 2) }
        for (p, q) in [(x, y), (y, x)] {
            match planar_interiors_meet(&body, &geo, p, q, facing, band()) {
                Ok(v) if v == shares => {}
                Ok(true) => {
                    n.wrong_true += 1;
                    n.wrong_true_no_hole += usize::from(la.len() + lb.len() == 2);
                    if n.wrong_true <= 2 { eprintln!("WRONG TRUE {la:?} | {lb:?}") }
                }
                Ok(false) => {
                    n.wrong_false += 1;
                    if n.wrong_false <= 3 { eprintln!("WRONG FALSE {la:?} | {lb:?}") }
                }
                Err(why) => {
                    n.unread += 1;
                    if n.unread <= 3 { eprintln!("UNREAD {why:?} shares {shares} {la:?} | {lb:?}") }
                }
            }
        }
    }
    n
}

fn scenes() -> usize {
    std::env::var("SCENES").ok().and_then(|s| s.parse().ok()).unwrap_or(400)
}

#[test]
fn review_oracle_f64() {
    for seed in [11, 23, 37] {
        eprintln!("f64 {seed}: {:?}", run::<f64>(seed, scenes(), false, false, 0.0));
    }
}
#[test]
fn review_oracle_struts() {
    for seed in [5, 7] {
        eprintln!("struts {seed}: {:?}", run::<f64>(seed, scenes(), true, false, 0.0));
    }
}
#[test]
fn review_oracle_interval() {
    eprintln!("interval: {:?}", run::<geom_core::Interval>(99, scenes() / 4, false, false, geom_core::Interval::from_f64(0.0)));
}

fn ang(d: f64, r: f64) -> (f64, f64) {
    (r * d.to_radians().cos(), r * d.to_radians().sin())
}

/// Two faces apart, each notched up to the point where their edges cross.
#[test]
fn review_wrong_true_at_a_crossing_both_are_notched_to() {
    let tol = Tol::witness();
    let o = (0.0, 0.0);
    // y in 0..3, less the notch from 10 to 100 degrees.
    let t = |d: f64| d.to_radians().tan();
    let a = [(-3.0, 0.0), (3.0, 0.0), (3.0, 3.0 * t(10.0)), o, (3.0 / t(100.0), 3.0), (-3.0, 3.0)];
    // x in 0..3, less the notch from -10 to 20.
    let b = [(0.0, 3.0), (0.0, -3.0), (3.0, -3.0), (3.0, -3.0 * t(10.0)), o, (3.0, 3.0 * t(20.0)), (3.0, 3.0)];
    for (za, zb, facing) in [((0.0, 1.0), (0.0, 1.0), Facing::Same), ((0.0, 1.0), (1.0, 2.0), Facing::Opposite)] {
        let pa = prism_z::<f64>(&a, za.0, za.1, tol);
        let pb = prism_z::<f64>(&b, zb.0, zb.1, tol);
        let mut body = pa.body.clone();
        let keys = crate::graft_disjoint_all_keyed(&mut body, &pb.body).unwrap();
        let geo = snapshot(&body);
        let fb = if zb.0 == 0.0 { pb.top_face } else { pb.bottom_face };
        let (x, y) = (planar_face(&geo, pa.top_face).unwrap(), planar_face(&geo, keys.face(fb).unwrap()).unwrap());
        for (p, q) in [(x, y), (y, x)] {
            eprintln!("{:?}: {:?}", zb, planar_interiors_meet(&body, &geo, p, q, facing, band()));
        }
        drop(geo);
        for (what, one) in [("a", &pa.body), ("b", &pb.body)] {
            let alone = crate::finish_assembled(crate::Assembled::of_solids(one.clone()), tol).map(|s| s.findings.len());
            eprintln!("  {what} alone: {alone:?}");
        }
        match crate::finish_assembled(crate::Assembled::of_solids(body), tol) {
            Ok(stood) => {
                eprintln!("  {} findings", stood.findings.len());
                for f in &stood.findings {
                    let s = format!("{f:?}");
                    eprintln!("    {}", &s[..s.len().min(300)]);
                }
            }
            Err(e) => eprintln!("  refused {:?}", e),
        }
    }
}

#[test]
fn review_oracle_tight() {
    for seed in [3, 13] {
        eprintln!("tight {seed}: {:?}", run::<f64>(seed, scenes(), false, true, 0.0));
        if false { continue; }
        eprintln!("tight, struts {seed}: {:?}", run::<f64>(seed + 1, scenes(), true, true, 0.0));
    }
}
#[test]
fn review_oracle_box() {
    use geom_core::Interval;
    for h in [1e-12, 1e-10, 1e-9, 1e-7] {
        for tight in [false, true] {
            let said = std::panic::catch_unwind(|| {
                run::<Interval>(17, scenes() / 20, false, tight, Interval::from_bounds(-h, h))
            });
            eprintln!("box {h:e} tight {tight}: {:?}", said.map_err(|_| "the body did not build"));
        }
    }
}

/// Triangles whose three corners each stand where `a` has a straight side through and a spike's tip on it.
#[test]
fn review_oracle_sharp() {
    let all: BTreeSet<Tri> = all_tris().into_iter().collect();
    let mid = |t: Tri| { let q = tri_points(t); (q.iter().map(|p| p.0).sum::<i32>() as f64 / 3.0, q.iter().map(|p| p.1).sum::<i32>() as f64 / 3.0) };
    for seed in [2u64, 19, 41] {
        let mut rng = Rng(seed);
        let mut n = Count::default();
        let mut tries = 0u64;
        while n.scenes < scenes() / 4 && tries < 3_000_000 {
            tries += 1;
            let ps: Vec<P> = (0..3).map(|_| (2 * (1 + rng.below(N as usize - 1) as i32), 2 * (1 + rng.below(N as usize - 1) as i32))).collect();
            let cr = |a: P, b: P, c: (f64, f64)| (b.0 - a.0) as f64 * (c.1 - a.1 as f64) - (b.1 - a.1) as f64 * (c.0 - a.0 as f64);
            let area = cr(ps[0], ps[1], (ps[2].0 as f64, ps[2].1 as f64));
            if area <= 0.0 { continue; }
            let b: BTreeSet<Tri> = all.iter().copied().filter(|&t| (0..3).all(|k| cr(ps[k], ps[(k + 1) % 3], mid(t)) > 0.0)).collect();
            if b.len() as f64 * 2.0 != area { continue; }
            let (mut must, mut ban) = (b.clone(), BTreeSet::new());
            let mut fits = true;
            for &p in &ps {
                let d = [(2, 0), (0, 2), (2, 2), (2, -2), (-2, 0), (0, -2), (-2, -2), (-2, 2)][rng.below(8)];
                let e = (p.0 + d.0, p.1 + d.1);
                let mut below = vec![];
                for &t in all.iter().filter(|&&t| tri_points(t).contains(&p)) {
                    if cr(p, e, mid(t)) > 0.0 { must.insert(t); } else {
                        fits &= !b.contains(&t);
                        below.push(t);
                    }
                }
                let m = |t: &Tri| { let c = mid(*t); (c.1 - p.1 as f64).atan2(c.0 - p.0 as f64) };
                let base = (d.1 as f64).atan2(d.0 as f64);
                below.sort_by(|x, y| (m(x) - base).rem_euclid(std::f64::consts::TAU).total_cmp(&(m(y) - base).rem_euclid(std::f64::consts::TAU)));
                let s = 1 + rng.below(2);
                for (i, t) in below.into_iter().enumerate() {
                    if i == s { must.insert(t); } else { ban.insert(t); }
                }
            }
            if !fits || must.intersection(&ban).next().is_some() { continue; }
            let mut a = must;
            let w: Vec<Tri> = all.difference(&ban).copied().collect();
            for _ in 0..rng.below(120) { a.insert(w[rng.below(w.len())]); }
            let own: BTreeSet<P> = ps.iter().copied().collect();
            let Some(la) = loops_at(&mut rng, &a, &own) else { continue };
            let lb = vec![ps.clone()];
            let map = Map::of(&mut rng);
            let opposite = rng.below(2) == 0;
            let (ba, fa) = solid::<f64>(&mut rng, &la, &a, map, false, false, 0.0);
            let (bb, fb) = solid::<f64>(&mut rng, &lb, &b, map, opposite, false, 0.0);
            let mut body = ba;
            let keys = crate::graft_disjoint_all_keyed(&mut body, &bb).unwrap();
            let geo = snapshot(&body);
            let (x, y) = (planar_face(&geo, fa).unwrap(), planar_face(&geo, keys.face(fb).unwrap()).unwrap());
            let facing = if opposite { Facing::Opposite } else { Facing::Same };
            n.scenes += 1;
            n.holes += usize::from(la.len() > 1);
            for (p, q) in [(x, y), (y, x)] {
                match planar_interiors_meet(&body, &geo, p, q, facing, band()) {
                    Ok(true) => n.share += 1,
                    Ok(false) => n.wrong_false += 1,
                    Err(_) => n.unread += 1,
                }
            }
        }
        eprintln!("sharp {seed}: {} scenes, {} answers true, {} WRONG FALSE, {} unread, {} with holes, {tries} tries", n.scenes, n.share, n.wrong_false, n.unread, n.holes);
    }
}
