//! Round 3's probes: offsets, shells and drafts whose corners pass their old
//! places wholly, against a formula. They never merge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::all)]

use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;

use geom_core::{Band, Interval, Point3, Vec3, WorkAllowance};
use geom::Surface;
use test_utils::fuzz::Rng;
use topo::{Body, FaceKey, SolidContainment, draft_faces};

use crate::common::draft_scene::{DEG, Done, Lane, mid, rect, slab, tol};
use super::review_draft_curved_probes::*;

type Flat = (V, f64);

#[derive(Clone, Debug)]
enum Sh {
    P(Prim),
    /// Centre, three square unit ways, half sizes.
    Box(V, [V; 3], V),
    /// `n · p < d`.
    Half(V, f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Op { Add, Sub, And }

const BIG: f64 = 9.0;

impl Sh {
    fn off(&self, p: V) -> f64 {
        match self {
            Sh::P(q) => q.off(p),
            Sh::Box(c, w, h) => (0..3).map(|i| dot(sub(p, *c), w[i]).abs() - h[i]).fold(f64::NEG_INFINITY, f64::max),
            Sh::Half(n, d) => dot(*n, p) - d,
        }
    }
    fn body<T: Lane>(&self) -> Body<T> {
        match self {
            Sh::P(q) => q.body::<T>(1.0),
            Sh::Box(c, w, h) => {
                let v = |a: V| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
                let o = sub(*c, mul(w[2], h[2]));
                let r = rect((-h[0], h[0]), (-h[1], h[1]));
                sweep::test_support::extruded(
                    sweep::test_support::sketch_from_axes(Point3::new(o[0], o[1], o[2]).map(T::from_f64), v(w[0]), v(w[1]), tol()),
                    vec![crate::common::draft_scene::ring(&r)],
                    T::from_f64(2.0 * h[2]),
                    tol(),
                )
            }
            Sh::Half(n, d) => {
                let u = if n[2].abs() < 0.8 { unit(cross([0.0, 0.0, 1.0], *n)) } else { unit(cross([1.0, 0.0, 0.0], *n)) };
                Sh::Box(mul(*n, d - BIG), [u, cross(*n, u), *n], [BIG; 3]).body::<T>()
            }
        }
    }
    /// Moved by `t` along its own outward normal.
    fn grown(&self, t: f64) -> Sh {
        match self {
            Sh::Half(n, d) => Sh::Half(*n, d + t),
            // A slot's: its round ends stand on its first way.
            Sh::Box(c, w, h) => Sh::Box(*c, *w, [if w[0][0].abs() > 0.999 { h[0] + t } else { h[0] }, h[1] + t, h[2] + t]),
            Sh::P(Prim::Cyl { from, to, r }) => {
                let w = unit(sub(*to, *from));
                Sh::P(Prim::Cyl { from: sub(*from, mul(w, t)), to: add(*to, mul(w, t)), r: r + t })
            }
            Sh::P(Prim::Ball { c, r }) => Sh::P(Prim::Ball { c: *c, r: r + t }),
            Sh::P(Prim::Torus { c, along, big, r }) => Sh::P(Prim::Torus { c: *c, along: *along, big: *big, r: r + t }),
            Sh::P(Prim::Cone { apex, along, slope, len }) => {
                let w = unit(*along);
                let back = t * (1.0 + slope * slope).sqrt() / slope;
                Sh::P(Prim::Cone { apex: sub(*apex, mul(w, back)), along: *along, slope: *slope, len: len + back + t })
            }
        }
    }
    /// Its round side alone moved.
    fn fatter(&self, t: f64) -> Option<Sh> {
        Some(match self {
            Sh::P(Prim::Cyl { from, to, r }) => Sh::P(Prim::Cyl { from: *from, to: *to, r: r + t }),
            Sh::P(Prim::Ball { c, r }) => Sh::P(Prim::Ball { c: *c, r: r + t }),
            Sh::P(Prim::Torus { c, along, big, r }) => Sh::P(Prim::Torus { c: *c, along: *along, big: *big, r: r + t }),
            _ => return None,
        })
    }
    /// Whether `s` is its round side.
    fn is_side<T: Lane>(&self, s: &Surface<T>) -> bool {
        let p = |q: Point3<T>| [mid(q.x), mid(q.y), mid(q.z)];
        let v = |q: Vec3<T>| [mid(q.x), mid(q.y), mid(q.z)];
        match (self, s) {
            (Sh::P(Prim::Cyl { from, to, r }), Surface::Cylinder { frame, radius }) => {
                let w = unit(sub(*to, *from));
                len(cross(v(frame.axis()), w)) < 1e-6 && (mid(radius.get()) - r).abs() < 1e-6 && len(cross(sub(p(frame.origin()), *from), w)) < 1e-6
            }
            (Sh::P(Prim::Ball { c, r }), Surface::Sphere { frame, radius }) => {
                len(sub(p(frame.origin()), *c)) < 1e-6 && (mid(radius.get()) - r).abs() < 1e-6
            }
            (Sh::P(Prim::Torus { c, .. }), Surface::Torus { frame, .. }) => len(sub(p(frame.origin()), *c)) < 1e-6,
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
struct Solid(Vec<(Op, Sh)>);

impl Solid {
    fn off(&self, p: V) -> (f64, f64) {
        let (mut inside, mut near) = (f64::NEG_INFINITY, f64::INFINITY);
        for (i, (op, s)) in self.0.iter().enumerate() {
            let o = s.off(p);
            near = near.min(o.abs());
            inside = if i == 0 { o } else {
                match op { Op::Add => inside.min(o), Op::Sub => inside.max(-o), Op::And => inside.max(o) }
            };
        }
        (inside, near)
    }
    fn body<T: Lane>(&self) -> Option<Body<T>> {
        let mut base = self.0[0].1.body::<T>();
        for (op, s) in &self.0[1..] {
            let (x, y) = (T::finish_raw(base)?, T::finish_raw(s.body::<T>())?);
            let out = match op {
                Op::Add => topo::union(&x, &y, tol()).ok()?,
                Op::Sub => topo::subtract(&x, &y, tol()).ok()?,
                Op::And => topo::intersect(&x, &y, tol()).ok()?,
            };
            let b: &Body<T> = &out.body()?.body;
            base = b.clone();
        }
        Some(base)
    }
    /// The slab's own six planes come first, as halves.
    fn slab(size: V, more: Vec<(Op, Sh)>) -> Solid {
        let h = mul(size, 0.5);
        let mut all = vec![(Op::And, Sh::Box(h, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], h))];
        all.extend(more);
        Solid(all)
    }
    /// The box as six halves, for the formula of a moved wall.
    fn opened(&self) -> Solid {
        let Sh::Box(c, w, h) = &self.0[0].1 else { return self.clone() };
        let mut all = vec![];
        for i in 0..3 {
            for s in [1.0, -1.0] {
                let n = mul(w[i], s);
                all.push((Op::And, Sh::Half(n, dot(n, *c) + h[i])));
            }
        }
        all.extend(self.0[1..].iter().cloned());
        Solid(all)
    }
    fn shrunk(&self, t: f64) -> Solid {
        Solid(self.opened().0.iter().map(|(op, s)| (*op, s.grown(if *op == Op::Sub { t } else { -t }))).collect())
    }
}

fn volume(f: &dyn Fn(V) -> f64, (lo, hi): (V, V), n: usize) -> f64 {
    let g = 1.220_744_084_605_759_5_f64;
    let a = [1.0 / g, 1.0 / (g * g), 1.0 / (g * g * g)];
    let mut hit = 0;
    for i in 0..n {
        let p = [0, 1, 2].map(|k| lo[k] + (hi[k] - lo[k]) * (0.5 + a[k] * i as f64).fract());
        hit += usize::from(f(p) < 0.0);
    }
    hit as f64 / n as f64 * (0..3).map(|k| hi[k] - lo[k]).product::<f64>()
}

/// A point near one surface, or near two, of the new solid or the old.
fn near_point(of: &[Solid], (lo, hi): (V, V), rng: &mut Rng) -> V {
    let mut p = [0, 1, 2].map(|k| rng.range(lo[k], hi[k]));
    let s = &of[rng.below(of.len())].0;
    let (a, b) = (rng.below(s.len()), rng.below(s.len()));
    let rounds = [0, 1, 6][rng.below(3)];
    for k in 0..2 * rounds {
        let t = &s[if k % 2 == 0 { a } else { b }].1;
        let o = t.off(p);
        let e = 1e-6;
        let g = [0, 1, 2].map(|i| { let mut q = p; q[i] += e; (t.off(q) - o) / e });
        let l = dot(g, g);
        if l > 0.1 { p = sub(p, mul(g, o / l)); }
    }
    if rounds > 0 { p = add(p, [0, 1, 2].map(|_| rng.range(-0.02, 0.02))); }
    p
}

fn check<T: Lane>(done: &Done<T>, f: &dyn Fn(V) -> (f64, f64), of: &[Solid], span: (V, V), rng: &mut Rng, n: usize) -> Option<String> {
    let band = Band::linear(tol()).unwrap();
    let body: &Body<T> = done;
    let (mut asked, mut unread) = (0, 0);
    for _ in 0..20 * n {
        if asked == n { break; }
        let p = near_point(of, span, rng);
        let (inside, near) = f(p);
        if near < 1e-4 { continue; }
        asked += 1;
        match topo::point_in_solid(body, Point3::new(p[0], p[1], p[2]).map(T::from_f64), band, tol()) {
            Ok(SolidContainment::In) if inside < 0.0 => {}
            Ok(SolidContainment::Out) if inside > 0.0 => {}
            Ok(got) => return Some(format!("{p:?} reads {got:?}, the formula {inside}")),
            Err(_) => unread += 1,
        }
    }
    if unread * 5 > asked { println!("    ({unread} of {asked} unread)"); }
    let res = topo::test_support::pinned_resolution(tol());
    let quiet = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::mass_properties(done, tol(), res).ok().map(|m| (mid(m.enclosure.volume), mid(m.enclosure.volume_pad)))
    }));
    if let Ok(Some((got, pad))) = quiet {
        let want = volume(&|p| f(p).0, span, 60_000);
        let room = 0.004 * (0..3).map(|k| span.1[k] - span.0[k]).product::<f64>();
        if (got - want).abs() > pad.abs() + room { return Some(format!("volume {got} ± {pad}, the formula {want}")); }
    }
    None
}

#[derive(Clone, Debug)]
enum Do {
    /// Members of the opened solid, moved along their own outward normals.
    Flat(usize, f64),
    /// A member's round side.
    Side(usize, f64),
    Shell(f64),
    /// A pocket's floor, moved so that the tool grows by it.
    Floor(usize, f64),
    Draft(Vec<usize>, f64, f64),
}

fn word(s: String) -> String { s.chars().take_while(|c| c.is_alphanumeric()).collect() }

/// How `what` answers, and what is wrong with it.
fn act<T: Lane>(solid: &Solid, operand: &Body<T>, done: &Done<T>, what: &Do, span: (V, V), rng: &mut Rng) -> (String, Option<String>) {
    let open = solid.opened();
    let flat = |i: usize| match &open.0[i].1 { Sh::Half(n, d) => (*n, *d), _ => panic!("a flat") };
    let one = WorkAllowance::ONE;
    let judge = |moved: Body<T>, new: Solid, rng: &mut Rng| {
        let Some(whole) = T::finish_raw(moved) else { return ("raw served, unfinished".to_string(), None) };
        let f = |p: V| new.off(p);
        let wrong = check::<T>(&whole, &f, &[new.clone(), open.clone()], span, rng, 160);
        ("served".to_string(), wrong)
    };
    match what {
        Do::Flat(i, d) => {
            let faces = on_plane(operand, flat(*i), &Pose::HOME);
            if faces.is_empty() { return ("no face".into(), None); }
            let mut moved: Body<T> = operand.clone();
            match topo::replace_faces_offset(&mut moved, &faces, T::from_f64(*d), tol(), one) {
                Err(e) => (word(format!("{e:?}")), None),
                Ok(_) => {
                    let mut new = open.clone();
                    new.0[*i].1 = new.0[*i].1.grown(*d);
                    judge(moved, new, rng)
                }
            }
        }
        Do::Side(i, d) => {
            let (op, s) = &open.0[*i];
            let faces: Vec<FaceKey> = operand.faces().map(|(f, _)| f).filter(|&f| operand.face_surface(f).is_ok_and(|q| s.is_side(q))).collect();
            let Some(fat) = s.fatter(*d) else { return ("no side".into(), None) };
            if faces.is_empty() { return ("no face".into(), None); }
            let _ = op;
            let mut moved: Body<T> = operand.clone();
            match topo::replace_faces_offset(&mut moved, &faces, T::from_f64(*d), tol(), one) {
                Err(e) => (word(format!("{e:?}")), None),
                Ok(_) => {
                    let mut new = open.clone();
                    new.0[*i].1 = fat;
                    judge(moved, new, rng)
                }
            }
        }
        Do::Floor(i, d) => {
            let (n, at, new) = match &open.0[*i].1 {
                Sh::Box(c, w, h) => (w[0], dot(w[0], *c) - h[0], Sh::Box(sub(*c, mul(w[0], d / 2.0)), *w, [h[0] + d / 2.0, h[1], h[2]])),
                Sh::P(Prim::Cyl { from, to, r }) => {
                    let w = unit(sub(*to, *from));
                    (w, dot(w, *from), Sh::P(Prim::Cyl { from: sub(*from, mul(w, *d)), to: *to, r: *r }))
                }
                _ => return ("no floor".into(), None),
            };
            let faces = on_plane(operand, (n, at), &Pose::HOME);
            if faces.is_empty() { return ("no face".into(), None); }
            // The chart's way is the wall's, out of the material.
            let mut moved: Body<T> = operand.clone();
            match topo::replace_faces_offset(&mut moved, &faces, T::from_f64(-*d), tol(), one) {
                Err(e) => (word(format!("{e:?}")), None),
                Ok(_) => {
                    let mut newer = open.clone();
                    newer.0[*i].1 = new;
                    judge(moved, newer, rng)
                }
            }
        }
        Do::Shell(t) => match topo::shell(done, T::from_f64(*t), tol(), one) {
            Err(e) => (word(format!("{e:?}")), None),
            Ok(got) => {
                let inner = solid.shrunk(*t);
                let f = |p: V| {
                    let ((a, b), (c, d)) = (solid.off(p), inner.off(p));
                    (a.max(-c), b.min(d))
                };
                ("served".into(), check::<T>(&got.body, &f, &[solid.clone(), inner.clone()], span, rng, 160))
            }
        },
        Do::Draft(walls, at, deg) => {
            let ask = Ask { pull: [0.0, 0.0, 1.0], at: [0.0, 0.0, *at], normal: [0.0, 0.0, 1.0], angle: deg * DEG };
            let faces: Vec<FaceKey> = walls.iter().flat_map(|&w| on_plane(operand, flat(w), &Pose::HOME)).collect();
            if faces.is_empty() { return ("no face".into(), None); }
            match draft_faces(done, &faces, draft_of(&ask, &Pose::HOME), tol()) {
                Err(e) => (arm(&e), None),
                Ok(got) => {
                    let mut new = open.clone();
                    for &w in walls {
                        let Some((n, d)) = turned_plane(flat(w), &ask) else { return ("no plane".into(), None) };
                        new.0[w].1 = Sh::Half(n, d);
                    }
                    let f = |p: V| new.off(p);
                    ("served".into(), check::<T>(&got.body, &f, &[new.clone(), open.clone()], span, rng, 160))
                }
            }
        }
    }
}

fn rand_dir(rng: &mut Rng, along: V, lean: f64) -> V {
    let k = rng.range(-lean, lean);
    let m = if rng.below(3) == 0 { rng.range(-lean, lean) } else { 0.0 };
    // In y and z where it runs along x, and so on round.
    unit(add(along, [m * along[2] + k * along[1], k * along[0] + m * along[2], m * along[0] + k * along[1]]))
}

/// A slab of 4 x 3 x 2 whose wall `x = 4` is crossed near its rim.
fn passing(rng: &mut Rng, make: usize) -> (Solid, Vec<Do>, &'static str) {
    let r = [0.05, 0.1, 0.2, 0.3][rng.below(4)] * rng.range(0.8, 1.2);
    let edge = |rng: &mut Rng, r: f64, how: f64| -> V {
        // About the middle of the edge at y = 3, or at z = 2, or the corner.
        match rng.below(3) {
            0 => [4.0, 3.0 + r * how, rng.range(0.5, 1.5)],
            1 => [4.0, rng.range(0.7, 2.3), 2.0 + r * how],
            _ => [4.0, 3.0 + r * rng.range(-1.4, 0.6), 2.0 + r * rng.range(-1.4, 0.6)],
        }
    };
    let bar = |rng: &mut Rng, c: V, r: f64, w: V| {
        let back = if rng.below(3) == 0 { 8.0 } else { rng.range(0.5, 1.5) };
        Sh::P(Prim::Cyl { from: sub(c, mul(w, back)), to: add(c, mul(w, 3.0)), r })
    };
    let x = [1.0, 0.0, 0.0];
    let (more, name): (Vec<(Op, Sh)>, _) = match make {
        0 => {
            let how = rng.range(-0.9, 0.9);
            let c = edge(rng, r, how);
            let w = rand_dir(rng, x, 2.0);
            (vec![(Op::Sub, bar(rng, c, r, w))], "notch")
        }
        1 => {
            let how = -rng.range(1.05, 2.5);
            let c = edge(rng, r, how);
            let w = rand_dir(rng, x, 2.0);
            (vec![(Op::Sub, bar(rng, c, r, w))], "hole by an edge")
        }
        2 => {
            // Two that lean at each other.
            let gap = rng.range(2.05, 4.0) * r;
            let lean = rng.range(0.3, 2.0);
            let base = if rng.below(2) == 0 { [4.0, 1.5, 1.0] } else { [4.0, 1.5, 2.0 + r * rng.range(-0.8, 0.8)] };
            let two = [1.0, -1.0].map(|s| {
                let w = unit([1.0, -s * lean, 0.0]);
                bar(rng, add(base, [0.0, s * gap * 0.5 * (1.0 + lean * lean).sqrt(), 0.0]), r, w)
            });
            (two.into_iter().map(|t| (Op::Sub, t)).collect(), "two that cross")
        }
        3 => {
            // A groove across the wall, along y, near the top edge or not.
            let z = if rng.below(2) == 0 { 2.0 - r * rng.range(0.9, 3.0) } else { rng.range(0.6, 1.4) };
            let w = rand_dir(rng, [0.0, 1.0, 0.0], 0.3);
            let c = [4.0 + r * rng.range(-0.9, 0.9), 1.5, z];
            (vec![(Op::Sub, Sh::P(Prim::Cyl { from: sub(c, mul(w, 4.0)), to: add(c, mul(w, 4.0)), r }))], "groove")
        }
        4 => {
            // A slot of a box and two round ends, all leaning one way.
            let w = unit([1.0, rng.range(-1.5, 1.5), 0.0]);
            let u = unit([-w[1], w[0], 0.0]);
            let half = rng.range(0.2, 0.6);
            let near = 3.0 - (half + r) * (1.0 + (w[1] / w[0]).powi(2)).sqrt() * rng.range(0.6, 1.3);
            let c = [4.0, near, rng.range(0.6, 1.4)];
            let back = rng.range(0.4, 0.9);
            let (from, to) = (sub(c, mul(w, back)), add(c, mul(w, 3.0)));
            let end = |s: f64| Sh::P(Prim::Cyl { from: add(from, mul(u, s * half)), to: add(to, mul(u, s * half)), r });
            let mid = mul(add(from, to), 0.5);
            (vec![(Op::Sub, Sh::Box(mid, [u, cross(w, u), w], [half, r, 0.5 * (back + 3.0)])), (Op::Sub, end(1.0)), (Op::Sub, end(-1.0))], "slot")
        }
        5 => {
            let how = rng.range(-1.5, 0.9);
            let c = add(edge(rng, r, how), [r * rng.range(-0.9, 0.9), 0.0, 0.0]);
            (vec![(Op::Sub, Sh::P(Prim::Ball { c, r }))], "ball by an edge")
        }
        6 => {
            let how = -rng.range(1.02, 2.0);
            let c = edge(rng, r, how);
            let w = rand_dir(rng, x, 1.5);
            (vec![(Op::Add, Sh::P(Prim::Cyl { from: sub(c, mul(w, 1.3)), to: add(c, mul(w, 1.5)), r }))], "boss by an edge")
        }
        7 => {
            // One across y = 3 and one across x = 4 that meet at the edge.
            let c = [4.0 + r * rng.range(-1.0, 0.8), 3.0 + r * rng.range(-1.0, 0.8), 1.0];
            let w = rand_dir(rng, [0.0, 0.0, 1.0], 1.0);
            (vec![(Op::Sub, Sh::P(Prim::Cyl { from: sub(c, mul(w, 5.0)), to: add(c, mul(w, 5.0)), r }))], "upright notch")
        }
        _ => {
            let how = rng.range(-0.9, 0.7);
            let c = edge(rng, r, how);
            let w = rand_dir(rng, x, 1.0);
            let slope = rng.range(0.1, 0.8);
            (vec![(Op::Sub, Sh::P(Prim::Cone { apex: sub(c, mul(w, r / slope)), along: w, slope, len: r / slope + 2.5 }))], "cone notch")
        }
    };
    let d = |rng: &mut Rng, k: f64| [1.0, -1.0][rng.below(2)] * [0.02, 0.1, 0.25, 0.5][rng.below(4)] * rng.range(0.7, 1.3) * k;
    let mut does = vec![];
    for _ in 0..2 { does.push(Do::Flat(0, d(rng, 1.0))); }
    does.push(Do::Flat(2, d(rng, 0.6)));
    does.push(Do::Flat(4, d(rng, 0.6)));
    let f = [0.3, 1.0, -0.5, 2.0][rng.below(4)] * r;
    does.push(Do::Side(6, f));
    does.push(Do::Shell([0.02, 0.05, 0.1, 0.2][rng.below(4)]));
    let deg = [1.0, 5.0, 12.0, 25.0, 40.0][rng.below(5)] * [1.0, -1.0][rng.below(2)];
    let walls = [vec![0], vec![0], vec![0, 2]][rng.below(3)].clone();
    does.push(Do::Draft(walls, [0.0, 1.0, 2.0][rng.below(3)], deg));
    (Solid::slab([4.0, 3.0, 2.0], more), does, name)
}

/// Tools that lean, and walls that move by about what takes a chord past
/// its old place: one, or two side by side, by an edge or not.
fn sliding(rng: &mut Rng, make: usize) -> (Solid, Vec<Do>, &'static str) {
    let r = rng.range(0.04, 0.2);
    let lean = [1.0, -1.0][rng.below(2)] * rng.range(0.5, 3.0);
    let top = rng.below(2) == 0;
    // It leans along the edge z = 2 or y = 3 that it is notched out of, or
    // across it where `make` is odd.
    let along = make % 2 == 0;
    let way = |v: f64| if top == along { [1.0, v, 0.0] } else { [1.0, 0.0, v] };
    let deep = r * rng.range(-0.95, 0.95);
    let c = if top { [4.0, rng.range(0.8, 2.2), 2.0 + deep] } else { [4.0, 3.0 + deep, rng.range(0.6, 1.4)] };
    let w = unit(way(lean));
    let bar = |c: V, w: V, r: f64, back: f64| Sh::P(Prim::Cyl { from: sub(c, mul(w, back)), to: add(c, mul(w, 5.0)), r });
    let back = [9.0, 1.5, 0.6][rng.below(3)];
    let mut more = vec![(Op::Sub, bar(c, w, r, back))];
    let mut name = if along { "slides along" } else { "slides across" };
    if make % 4 >= 2 {
        // A second beside it that leans less, or the other way.
        name = if along { "two along" } else { "two across" };
        let l2 = lean * rng.range(-1.0, 0.7);
        let gap = r * rng.range(2.5, 5.0) * (1.0 + lean * lean).sqrt() * lean.signum() * [1.0, 1.0, -1.0][rng.below(3)];
        let o = way(gap);
        more.push((Op::Sub, bar(add(c, [0.0, o[1], o[2]]), unit(way(l2)), r * rng.range(0.6, 1.4), back)));
    }
    let half = r * (1.0 + lean * lean).sqrt() / lean.abs();
    let mut does = vec![];
    for k in [0.6, 1.3, 2.2, 3.5, 6.0] {
        for s in [1.0, -1.0] { does.push(Do::Flat(0, s * half * k * rng.range(0.8, 1.2))); }
    }
    for k in [-0.7, 0.5] { does.push(Do::Flat(if top { 4 } else { 2 }, k * r)); }
    for _ in 0..3 {
        // The hinge a way off, so that the wall moves there by about that.
        let far = [0.5, 1.0, 2.0, -0.5][rng.below(4)];
        let deg = (half * rng.range(1.0, 5.0) / f64::abs(far)).atan() / DEG * [1.0, -1.0][rng.below(2)];
        does.push(Do::Draft(vec![0], c[2] - far, deg.clamp(-50.0, 50.0)));
    }
    does.push(Do::Shell(half.min(0.25) * rng.range(0.3, 1.0)));
    (Solid::slab([4.0, 3.0, 2.0], more), does, name)
}
/// A notch in the wall's top edge that leans along it, and a small hole or
/// notch beside it that does not lean: the wall moves out until the first
/// has passed wholly over the second, and their bores cross on the way.
fn overtaking(rng: &mut Rng, make: usize) -> (Solid, Vec<Do>, &'static str) {
    let r = rng.range(0.08, 0.2);
    let small = r * rng.range(0.15, 0.4);
    let lean = rng.range(0.8, 2.5);
    let gap = (r + small) * 1.15 * (1.0 + lean * lean).sqrt();
    let c = [4.0, 1.2, 2.0 + r * rng.range(-0.3, 0.3)];
    let w = unit([1.0, lean, 0.0]);
    let bar = |c: V, w: V, r: f64| Sh::P(Prim::Cyl { from: sub(c, mul(w, 0.3)), to: add(c, mul(w, 5.0)), r });
    let (z, name) = match make % 3 {
        0 => (c[2] - r * 0.6 - small * 1.2, "over a hole"),
        1 => (2.0, "over a notch"),
        // Clear below it: the bores do not cross.
        _ => (c[2] - r - small * 1.3, "past a hole"),
    };
    let z = if make % 3 == 0 { z.min(2.0 - small * 1.2) } else { z };
    let other = bar([4.0, 1.2 + gap, z], [1.0, 0.0, 0.0], small);
    let mut does = vec![];
    for k in [1.0, 1.6, 2.0, 2.4, 3.0] { does.push(Do::Flat(0, gap * k / lean)); }
    for k in [1.0, 2.0, 2.6] { does.push(Do::Draft(vec![0], 0.0, -(gap * k / lean / 2.0).atan() / DEG)); }
    (Solid::slab([4.0, 3.0, 2.0], vec![(Op::Sub, bar(c, w, r)), (Op::Sub, other)]), does, name)
}
#[test]
#[ignore = "a review probe"]
fn review3_overtaking_f64() { sweep3::<f64>("overtaking", 3, 45, ROOM, overtaking); }

/// The same in round numbers, a hole that overtakes one in place of the
/// notch too, and how each moved body answers.
fn named_overtaking<T: Lane>() {
    let x = [1.0, 0.0, 0.0];
    let lean = unit([1.0, 1.0, 0.0]);
    let bar = |c: V, w: V, r: f64| Sh::P(Prim::Cyl { from: sub(c, mul(w, 1.5)), to: add(c, mul(w, 5.0)), r });
    let parts = [
        ("a notch over a hole", vec![(Op::Sub, bar([4.0, 1.2, 2.0], lean, 0.1)), (Op::Sub, bar([4.0, 1.45, 1.93], x, 0.04))]),
        ("a notch over a notch", vec![(Op::Sub, bar([4.0, 1.2, 2.0], lean, 0.1)), (Op::Sub, bar([4.0, 1.45, 2.0], x, 0.04))]),
        ("a hole over a hole", vec![(Op::Sub, bar([4.0, 1.2, 1.5], lean, 0.1)), (Op::Sub, bar([4.0, 1.45, 1.5], x, 0.04))]),
        ("a boss's half over a boss, inwards", vec![(Op::Add, bar([4.0, 1.7, 2.0], lean, 0.1)), (Op::Add, bar([4.0, 1.45, 1.93], x, 0.04))]),
    ];
    for (name, more) in parts {
        let solid = Solid::slab([4.0, 3.0, 2.0], more);
        let Some(done) = solid.body::<T>().and_then(T::finish_raw) else { println!("{name}: unbuilt"); continue };
        let operand: Body<T> = { let b: &Body<T> = &done; b.clone() };
        for what in [Do::Flat(0, 0.5), Do::Flat(0, -0.5), Do::Flat(4, 0.03), Do::Draft(vec![0], 0.0, -14.0), Do::Draft(vec![0], 4.0, 14.0)] {
            let mut rng = Rng::from_seed(3);
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act::<T>(&solid, &operand, &done, &what, ROOM, &mut rng)));
            println!("{name}, {what:?}: {got:?}");
            if let (Do::Flat(i, d), Ok((says, _))) = (&what, &got) {
                if says != "served" { continue; }
                let Sh::Half(n, at) = &solid.opened().0[*i].1 else { continue };
                let mut moved: Body<T> = operand.clone();
                let faces = on_plane(&operand, (*n, *at), &Pose::HOME);
                topo::replace_faces_offset(&mut moved, &faces, T::from_f64(*d), tol(), WorkAllowance::ONE).unwrap();
                let whole = T::finish_raw(moved).unwrap();
                let m = topo::mass_properties(&whole, tol(), topo::test_support::pinned_resolution(tol())).ok().map(|m| (mid(m.enclosure.volume), mid(m.enclosure.volume_pad)));
                let mut new = solid.opened();
                new.0[*i].1 = new.0[*i].1.grown(*d);
                // What the tools take about the wall alone, finely.
                let about = ([3.5, 0.4, 1.3], [4.6, 2.4, 2.1]);
                let cut = volume(&|p| new.off(p).0, about, 4_000_000);
                println!("    volume {m:?}; the formula's within {about:?} {cut}");
            }
        }
    }
}
#[test]
#[ignore = "a review probe"]
fn review3_named_f64() { named_overtaking::<f64>(); }
#[test]
#[ignore = "a review probe"]
fn review3_named_interval() { named_overtaking::<Interval>(); }

/// A ring that the wall cuts in two places by its top edge: the edge crosses
/// the one surface four times, and the wall's move slides all four.
fn ringed(rng: &mut Rng, _: usize) -> (Solid, Vec<Do>, &'static str) {
    let big = rng.range(0.4, 0.9);
    let r = big * rng.range(0.06, 0.3);
    let from = big * rng.range(0.1, 0.95);
    let side = [1.0, -1.0][rng.below(2)];
    let c = [4.0 - side * from, 1.5, 2.0 + r * rng.range(-0.8, 0.8)];
    let along = unit([rng.range(-0.2, 0.2), rng.range(-0.2, 0.2), 1.0]);
    let along = if rng.below(2) == 0 { [0.0, 0.0, 1.0] } else { along };
    let mut does = vec![];
    for to in [0.05, 0.3, 0.6, 0.8, 0.95] {
        does.push(Do::Flat(0, side * (big * to - from)));
        does.push(Do::Draft(vec![0], 1.0, (side * (big * to - from)).atan() / DEG));
    }
    does.push(Do::Flat(4, r * rng.range(-0.8, 0.8)));
    does.push(Do::Side(6, r * rng.range(-0.5, 0.5)));
    (Solid::slab([4.0, 3.0, 2.0], vec![(Op::Sub, Sh::P(Prim::Torus { c, along, big, r }))]), does, "ring")
}
#[test]
#[ignore = "a review probe"]
fn review3_ringed_f64() { sweep3::<f64>("ringed", 1, 60, ROOM, ringed); }

#[test]
#[ignore = "a review probe"]
fn review3_sliding_f64() { sweep3::<f64>("sliding", 4, 200, ROOM, sliding); }
#[test]
#[ignore = "a review probe"]
fn review3_sliding_interval() { sweep3::<Interval>("sliding I", 4, 60, ROOM, sliding); }

/// Loops that are marched, and that a wall cuts.
fn marched(rng: &mut Rng, make: usize) -> (Solid, Vec<Do>, &'static str) {
    let z = [0.0, 0.0, 1.0];
    let post = Sh::P(Prim::Cyl { from: [0.0, 0.0, -2.0], to: [0.0, 0.0, 2.0], r: 1.0 });
    let ang = rng.range(0.0, 6.28);
    let out = [ang.cos(), ang.sin(), 0.0];
    let side = [-ang.sin(), ang.cos(), 0.0];
    let op = [Op::Sub, Op::Add][rng.below(2)];
    let (tool, name) = match make {
        // Nearly as wide as the post: near a node.
        0 => {
            let r = 1.0 - [0.003, 0.02, 0.1][rng.below(3)];
            let c = mul(out, if op == Op::Add { 0.0 } else { 0.05 });
            (Prim::Cyl { from: c, to: add(c, mul(out, 3.0)), r }, "near a node")
        }
        // Off the axis: a long, bent or kidney loop.
        1 => {
            let r = rng.range(0.15, 0.7);
            let c = mul(side, (1.0 - r) * rng.range(0.6, 0.98));
            let w = unit(add(out, mul(z, rng.range(-0.8, 0.8))));
            (Prim::Cyl { from: c, to: add(c, mul(w, 3.0)), r }, "off the axis")
        }
        // Nearly along the post: a long thin loop.
        2 => {
            let r = rng.range(0.08, 0.3);
            let w = unit(add(z, mul(out, rng.range(0.15, 0.5))));
            let c = mul(out, 1.0);
            (Prim::Cyl { from: sub(c, mul(w, 0.9)), to: add(c, mul(w, 0.9)), r }, "long thin")
        }
        // A small ball or bar just grazing the post's side, or one that all
        // but leaves it in two: a bent loop, thin at its waist.
        5 => {
            let r = rng.range(0.4, 0.95);
            let c = mul(side, 1.0 - r + [0.004, 0.02, 0.06][rng.below(3)]);
            (Prim::Cyl { from: sub(c, mul(out, 3.0)), to: add(c, mul(out, 3.0)), r }, "thin waist")
        }
        3 => (Prim::Ball { c: add(mul(out, rng.range(0.6, 1.2)), mul(side, rng.range(-0.3, 0.3))), r: rng.range(0.3, 0.9) }, "ball"),
        _ => {
            let big = rng.range(0.5, 1.2);
            (Prim::Torus { c: mul(out, rng.range(0.8, 1.3)), along: unit(add(z, mul(side, rng.range(0.0, 1.0)))), big, r: big * rng.range(0.15, 0.4) }, "torus")
        }
    };
    // A wall through the loop: by its middle, or leaving nearly all of it.
    let n = unit(match rng.below(3) { 0 => z, 1 => add(side, mul(z, rng.range(-0.4, 0.4))), _ => add(z, mul(side, rng.range(-1.0, 1.0))) });
    let n = if rng.below(2) == 0 { mul(n, -1.0) } else { n };
    let d = dot(n, out) + [rng.range(-0.1, 0.6), rng.range(-1.0, 1.0)][rng.below(2)];
    let solid = Solid(vec![(Op::And, post), (op, Sh::P(tool)), (Op::And, Sh::Half(n, d))]);
    let mut does = vec![];
    let amount = |rng: &mut Rng| [1.0, -1.0][rng.below(2)] * [0.01, 0.04, 0.12, 0.3][rng.below(4)];
    for _ in 0..2 { does.push(Do::Side(1, amount(rng))); }
    for _ in 0..2 { does.push(Do::Side(0, amount(rng) * 0.5)); }
    for _ in 0..2 { does.push(Do::Flat(2, amount(rng))); }
    does.push(Do::Shell([0.01, 0.04, 0.1][rng.below(3)]));
    if n[2].abs() < 0.9 {
        does.push(Do::Draft(vec![2], rng.range(-0.5, 0.5), rng.range(-25.0, 25.0)));
    }
    (solid, does, name)
}

/// One loop with a waist, near a figure of eight, of which a wall leaves a
/// little, a part or nearly all.
fn waisted(rng: &mut Rng, _: usize) -> (Solid, Vec<Do>, &'static str) {
    let r = rng.range(0.4, 0.9);
    let z = [0.0, 0.0, 1.0];
    let ang = rng.range(0.0, 6.28);
    let (out, side) = ([ang.cos(), ang.sin(), 0.0], [-ang.sin(), ang.cos(), 0.0]);
    let over = [0.01, 0.04, 0.12][rng.below(3)];
    let c = mul(side, 1.0 - r + over);
    let post = Sh::P(Prim::Cyl { from: mul(z, -2.0), to: mul(z, 2.0), r: 1.0 });
    let tool = Sh::P(Prim::Cyl { from: sub(c, mul(out, 3.0)), to: add(c, mul(out, 3.0)), r });
    // Across one lobe, at its end, by its middle, or past the waist.
    let n = unit(add(add(mul(out, rng.range(-1.0, 1.0)), mul(side, rng.range(-1.0, 1.0))), mul(z, rng.range(-1.0, 1.0))));
    let at = add(mul(out, rng.range(0.0, 0.9)), mul(z, r * rng.range(-0.95, 0.95)));
    let solid = Solid(vec![(Op::And, post), (Op::Sub, tool), (Op::And, Sh::Half(n, dot(n, at)))]);
    let d = |rng: &mut Rng| [1.0, -1.0][rng.below(2)] * [0.003, 0.01, 0.03, 0.08][rng.below(4)];
    let does = vec![Do::Side(1, d(rng)), Do::Side(1, d(rng)), Do::Side(0, d(rng)), Do::Side(0, d(rng)), Do::Flat(2, d(rng)), Do::Flat(2, d(rng))];
    (solid, does, "waist")
}
#[test]
#[ignore = "a review probe"]
fn review3_waisted_f64() { sweep3::<f64>("waisted", 1, 120, POST, waisted); }

/// A post cut by leaning caps, and by one flat from nearly none of it to
/// nearly all: the flat's edges run on circles and long ellipses.
fn conic(rng: &mut Rng, _: usize) -> (Solid, Vec<Do>, &'static str) {
    let ang = [0.0, 1.570_796_326_794_896_6, 3.141_592_653_589_793, rng.range(0.0, 6.28), rng.range(0.0, 6.28)][rng.below(5)];
    let w = [ang.cos(), ang.sin(), 0.0];
    let a = [-0.97, -0.8, -0.3, 0.0, 0.3, 0.8, 0.97][rng.below(7)];
    let post = Sh::P(Prim::Cyl { from: [0.0, 0.0, -8.0], to: [0.0, 0.0, 8.0], r: 1.0 });
    let steep = [0.0, 0.5, 1.5, 4.0][rng.below(4)];
    let t = rng.range(0.0, 6.28);
    let top = unit([steep * t.cos(), steep * t.sin(), 1.0]);
    let solid = Solid(vec![(Op::And, post), (Op::And, Sh::Half(top, 1.0 / (1.0 + steep * steep).sqrt())), (Op::And, Sh::Half([0.0, 0.0, -1.0], 5.0)), (Op::And, Sh::Half(w, a))]);
    let mut does = vec![];
    for b in [-0.95, -0.5, 0.1, 0.5, 0.95] { if f64::abs(b - a) > 0.01 { does.push(Do::Flat(3, b - a)); } }
    for _ in 0..4 {
        does.push(Do::Draft(vec![3], rng.range(-5.0, 1.0), rng.range(-35.0, 35.0)));
    }
    does.push(Do::Draft(vec![3], rng.range(-5.0, 1.0), rng.range(-6.0, 6.0)));
    does.push(Do::Side(0, [-0.02, 0.1, 0.5][rng.below(3)]));
    does.push(Do::Shell([0.01, 0.05][rng.below(2)]));
    (solid, does, "post")
}

fn env(name: &str, or: u64) -> u64 { std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(or) }

fn sweep3<T: Lane>(label: &str, makes: usize, count: u64, span: (V, V), make: fn(&mut Rng, usize) -> (Solid, Vec<Do>, &'static str)) {
    let seed = env("REVIEW_SEED", 1);
    let count = env("REVIEW_CASES", count);
    let started = std::time::Instant::now();
    let budget = env("REVIEW_SECS", 900);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    for case in 0..count {
        if started.elapsed().as_secs() > budget { println!("stopped at {case}"); break; }
        if std::env::var("REVIEW_ONLY").is_ok_and(|o| o.parse::<u64>().ok() != Some(case)) { continue; }
        let mut rng = Rng::from_seed(seed * 1_000_003 + case);
        let (solid, does, kind) = make(&mut rng, (case % makes as u64) as usize);
        let Some(done) = solid.body::<T>().and_then(T::finish_raw) else {
            *tally.entry(format!("{kind}: unbuilt")).or_default() += 1;
            continue;
        };
        let operand: Body<T> = { let b: &Body<T> = &done; b.clone() };
        // A tool that the body does not touch says nothing of it, and a wall may reach it.
        let there = solid.0.iter().all(|(_, s)| match s {
            Sh::P(Prim::Cone { .. }) => operand.faces().any(|(f, _)| matches!(operand.face_surface(f), Ok(Surface::Cone { .. }))),
            Sh::P(_) => operand.faces().any(|(f, _)| operand.face_surface(f).is_ok_and(|q| s.is_side(q))),
            _ => true,
        });
        if !there {
            *tally.entry(format!("{kind}: a tool untouched")).or_default() += 1;
            continue;
        }
        for what in &does {
            let verb = word(format!("{what:?}"));
            let hits = || topo::review_hooks::HITS.iter().map(|h| h.load(Relaxed)).collect::<Vec<_>>();
            let was = hits();
            let mut one = Rng::from_seed(case);
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act::<T>(&solid, &operand, &done, what, span, &mut one)));
            let now = hits();
            let d: Vec<usize> = (0..9).map(|i| now[i] - was[i]).collect();
            let (says, wrong) = got.unwrap_or_else(|_| ("PANIC".into(), Some("panic".into())));
            let mut by = String::new();
            for (i, n) in [(3, "spline"), (4, "no facts"), (5, "engine"), (7, "unfed")] {
                if d[i] > 0 { by += &format!(" [passed: {n}]"); }
            }
            let second = 0;
            if says.starts_with("MovedFacesMeet") || says.starts_with("Interf") {
                topo::review_hooks::NOCHECK.store(true, Relaxed);
                let mut one = Rng::from_seed(case);
                let without = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act::<T>(&solid, &operand, &done, what, span, &mut one)));
                topo::review_hooks::NOCHECK.store(false, Relaxed);
                by = match without {
                    Ok((s, None)) if s == "served" => {
                        println!("?? REFUSED THOUGH RIGHT {label} seed {seed} case {case} {kind} {what:?} {says}\n   {solid:?}");
                        " [RIGHT without the check]".into()
                    }
                    Ok((s, Some(_))) if s == "served" => " [wrong without]".into(),
                    Ok((s, _)) => format!(" [without: {s}]"),
                    Err(_) => " [without: panic]".into(),
                };
            }
            if std::env::var("REVIEW_SAY").is_ok() { println!("case {case} {what:?}: {says}{by}"); }
            let says: String = says.chars().take(60).collect();
            *tally.entry(format!("{kind} {verb}: {says}{by}")).or_default() += 1;
            if let Some(w) = wrong {
                bad += 1;
                println!("!! WRONG {label} seed {seed} case {case} {kind} {what:?}{by}: {w}\n   {solid:?}");
            } else if second > 0 && says == "raw served, unfinished" {
                println!("-- unfinished after a second crossing, case {case} {kind} {what:?}\n   {solid:?}");
            }
        }
    }
    println!("---- {label}, eps {:e}, seed {seed}, {:.0}s", tol().eps(), started.elapsed().as_secs_f64());
    for (k, v) in &tally { println!("{v:6} {k}"); }
    println!("BAD {bad}");
}

const X: V = [1.0, 0.0, 0.0];
const Y: V = [0.0, 1.0, 0.0];
const Z: V = [0.0, 0.0, 1.0];
fn neg(a: V) -> V { mul(a, -1.0) }

/// Pockets that face or cross each other, voids, and a part on the top.
fn facing_pockets(rng: &mut Rng, make: usize) -> (Solid, Vec<Do>, &'static str) {
    let s = rng.range(0.2, 0.5);
    let (y, z) = (rng.range(0.9, 2.1), rng.range(0.7, 1.3));
    let (a, b) = (rng.range(2.3, 3.0), rng.range(1.0, 1.9));
    // Open at x = 4 with its floor at `a`, and at x = 0 with its floor at `b`.
    let right = |a: f64, y: f64, z: f64, s: f64| Sh::Box([(a + 6.0) / 2.0, y, z], [X, Y, Z], [(6.0 - a) / 2.0, s, s]);
    let left = |b: f64, y: f64, z: f64, s: f64| Sh::Box([(b - 2.0) / 2.0, y, z], [neg(X), Y, neg(Z)], [(b + 2.0) / 2.0, s, s]);
    let cyl = |from: V, to: V, r: f64| Sh::P(Prim::Cyl { from, to, r });
    let gap = a - b;
    let past = |rng: &mut Rng| gap * [0.5, 1.2, 1.6, 2.0][rng.below(4)] * rng.range(0.9, 1.1);
    let mut does = vec![];
    let (more, name): (Vec<(Op, Sh)>, _) = match make {
        0 => (vec![(Op::Sub, right(a, y, z, s)), (Op::Sub, left(b, y, z, s))], "one section"),
        1 => {
            let t = s * rng.range(0.4, 0.95);
            (vec![(Op::Sub, right(a, y, z, s)), (Op::Sub, left(b, y + rng.range(-0.3, 0.3), z, t))], "two sections")
        }
        2 => (vec![(Op::Sub, cyl([a, y, z], [6.0, y, z], s)), (Op::Sub, cyl([b, y, z], [-2.0, y, z], s))], "one bore"),
        3 => {
            let t = s * rng.range(0.4, 0.95);
            (vec![(Op::Sub, cyl([a, y, z], [6.0, y, z], s)), (Op::Sub, cyl([b, y + rng.range(-0.3, 0.3), z], [-2.0, y, z], t))], "two bores")
        }
        4 => (vec![(Op::Sub, right(a, y, z, s)), (Op::Sub, cyl([b, y, z], [-2.0, y, z], s * rng.range(0.5, 1.4)))], "a box and a bore"),
        5 => {
            // A void, a box, and the wall through it and past it.
            let c = [rng.range(1.5, 3.0), y, z];
            (vec![(Op::Sub, Sh::Box(c, [X, Y, Z], [s, s, s * 0.9]))], "a void box")
        }
        6 => (vec![(Op::Sub, Sh::P(Prim::Ball { c: [rng.range(1.5, 3.2), y, z], r: s }))], "a void ball"),
        7 => {
            let w = rand_dir(rng, Y, 0.6);
            let c = [rng.range(1.5, 3.2), 1.5, z];
            (vec![(Op::Sub, cyl(sub(c, mul(w, 0.5)), add(c, mul(w, 0.5)), s * 0.8))], "a void rod")
        }
        8 => {
            // Two voids in a row.
            let (c, e) = ([2.9, y, z], [1.4, y, z]);
            (vec![(Op::Sub, Sh::Box(c, [X, Y, Z], [0.3, s, s])), (Op::Sub, Sh::Box(e, [X, Y, Z], [0.2, s * 0.6, s * 0.6]))], "two voids")
        }
        9 => {
            // A boss on the top, beside the wall, and its like at a slant.
            let w = unit([rng.range(-0.5, 0.5), rng.range(-0.3, 0.3), 1.0]);
            let c = [4.0 - s * rng.range(1.3, 2.5), 1.5, 2.0];
            (vec![(Op::Add, cyl(sub(c, mul(w, 1.0)), add(c, mul(w, 0.8)), s * 0.9))], "a boss on the top")
        }
        _ => {
            // A hole down beside the wall, or near it at a slant.
            let w = unit([rng.range(-0.3, 0.3), rng.range(-0.3, 0.3), 1.0]);
            let c = [4.0 - s * rng.range(1.4, 2.5), 1.5, 1.0];
            (vec![(Op::Sub, cyl(sub(c, mul(w, [3.0, 0.5][rng.below(2)])), add(c, mul(w, 3.0)), s * 0.9))], "a hole beside the wall")
        }
    };
    for _ in 0..3 {
        let d = past(rng);
        does.push(Do::Floor(6, d));
    }
    if more.len() > 1 { does.push(Do::Floor(7, past(rng))); }
    for k in [0.4, 1.0, 1.8, 2.6, 3.5] { does.push(Do::Flat(0, -k * rng.range(0.7, 1.1))); }
    for d in [5.0, 15.0, 30.0, 45.0, 60.0] {
        let sign = [1.0, -1.0][rng.below(2)];
        does.push(Do::Draft([vec![0], vec![0, 1], vec![0, 2]][rng.below(3)].clone(), [0.0, 1.0, 2.0][rng.below(3)], (sign * d * rng.range(0.6, 1.1)).clamp(-58.0, 58.0)));
    }
    does.push(Do::Side(6, s * rng.range(0.2, 1.5)));
    does.push(Do::Shell(rng.range(0.03, 0.3)));
    (Solid::slab([4.0, 3.0, 2.0], more), does, name)
}
#[test]
#[ignore = "a review probe"]
fn review4_facing_f64() { sweep3::<f64>("facing", 11, 220, WIDE, facing_pockets); }
#[test]
#[ignore = "a review probe"]
fn review4_facing_interval() { sweep3::<Interval>("facing I", 11, 44, WIDE, facing_pockets); }

/// Bores that only just cross behind a moved wall: a little of one in the
/// other, or one much thinner.
fn grazing(rng: &mut Rng, _: usize) -> (Solid, Vec<Do>, &'static str) {
    let r = rng.range(0.1, 0.3);
    let small = r * [1.0, 0.3, 0.1, 0.03][rng.below(4)];
    let lean = rng.range(0.6, 2.0);
    let apart = (r + small) * 1.2 * (1.0 + lean * lean).sqrt();
    let w = unit([1.0, lean, 0.0]);
    let deep = [0.5, 0.1, 0.03, 0.01, 0.003, 1e-3, 1e-4][rng.below(7)] * small;
    let z = 1.0 + r + small - deep;
    let bar = |c: V, w: V, r: f64| Sh::P(Prim::Cyl { from: sub(c, mul(w, 0.3)), to: add(c, mul(w, 5.0)), r });
    let more = vec![(Op::Sub, bar([4.0, 1.0, 1.0], w, r)), (Op::Sub, bar([4.0, 1.0 + apart, z], X, small))];
    let does = vec![Do::Flat(0, apart * 1.7 / lean), Do::Flat(0, apart * 2.3 / lean), Do::Flat(0, apart * 0.1 / lean), Do::Draft(vec![0], 0.0, -(apart * 2.3 / lean).atan() / DEG)];
    (Solid::slab([4.0, 3.0, 2.0], more), does, "grazing")
}
#[test]
#[ignore = "a review probe"]
fn review4_grazing_f64() { sweep3::<f64>("grazing", 1, 120, ROOM, grazing); }

/// A drafted part beside other solids: what the draft says of the material
/// it adds, against points in both.
fn beside_solids<T: Lane>(count: u64) {
    use crate::common::beside::{Said, said};
    let seed = env("REVIEW_SEED", 1);
    let count = env("REVIEW_CASES", count);
    let started = std::time::Instant::now();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for case in 0..count {
        if started.elapsed().as_secs() > env("REVIEW_SECS", 600) { println!("stopped at {case}"); break; }
        if std::env::var("REVIEW_ONLY").is_ok_and(|o| o.parse::<u64>().ok() != Some(case)) { continue; }
        let mut rng = Rng::from_seed(seed * 1_000_003 + case);
        let rng = &mut rng;
        let r = rng.range(0.15, 0.5);
        let c = [4.0, 1.5, 1.0];
        let cyl = |from: V, to: V, r: f64| Sh::P(Prim::Cyl { from, to, r });
        let w = rand_dir(rng, X, 0.3);
        let (own, kind): (Vec<(Op, Sh)>, _) = match case % 6 {
            0 => (vec![], "plain"),
            1 => (vec![(Op::Sub, cyl(sub(c, mul(w, 9.0)), add(c, mul(w, 5.0)), r))], "bored"),
            2 => (vec![(Op::Sub, cyl(sub(c, mul(w, 0.7)), add(c, mul(w, 5.0)), r))], "pocketed"),
            3 => (vec![(Op::Add, cyl(sub(c, mul(w, 1.5)), add(c, mul(w, 1.2)), r))], "bossed"),
            4 => (vec![(Op::Sub, Sh::P(Prim::Ball { c: [4.0 + 0.4 * r, 1.5, 1.0], r }))], "dimpled"),
            _ => (vec![(Op::Sub, Sh::Box([2.0, 1.5, 1.0], [X, Y, Z], [1.4, 1.1, 0.7]))], "hollow"),
        };
        let at = |rng: &mut Rng| [rng.range(4.05, 5.2), rng.range(0.3, 2.7), rng.range(0.2, 2.2)];
        let (other, by) = match (case % 6, rng.below(5)) {
            (1 | 2, 0 | 1) => (cyl(sub(c, mul(w, 0.5)), add(c, mul(w, 1.5)), r * rng.range(0.5, 0.95)), "a rod in the bore"),
            (5, _) => (Sh::Box([rng.range(1.5, 2.5), 1.5, 1.0], [X, Y, Z], [rng.range(0.1, 0.85), 0.3, 0.3]), "a block in the hollow"),
            (_, 2) => (Sh::P(Prim::Ball { c: at(rng), r: rng.range(0.03, 0.4) }), "a ball"),
            (_, 3) => { let p = at(rng); let v = rand_dir(rng, Z, 1.0); (cyl(sub(p, mul(v, 0.5)), add(p, mul(v, 0.5)), rng.range(0.03, 0.3)), "a rod") }
            _ => (Sh::Box(at(rng), [X, Y, Z], [rng.range(0.03, 0.4), rng.range(0.03, 0.4), rng.range(0.03, 0.4)]), "a block"),
        };
        let solid = Solid::slab([4.0, 3.0, 2.0], own);
        // Apart before, by points.
        let apart = |s: &Solid, rng: &mut Rng, old: Option<&Solid>| -> usize {
            (0..40_000).filter(|i| {
                let p = match &other {
                    Sh::Box(c, _, h) => [0, 1, 2].map(|k| rng.range(c[k] - h[k], c[k] + h[k])),
                    _ => { let mut p = [0, 1, 2].map(|k| rng.range(-0.5, 6.5)); if i % 2 == 0 { let o = other.off(p); let e = 1e-6; let g = [0, 1, 2].map(|i| { let mut q = p; q[i] += e; (other.off(q) - o) / e }); p = sub(p, mul(g, (o + 0.01) / dot(g, g).max(0.1))); } p }
                };
                other.off(p) < -1e-3 && s.off(p).0 < -1e-3 && old.is_none_or(|o| o.off(p).0 > 1e-3)
            }).count()
        };
        if apart(&solid, rng, None) > 0 { *tally.entry(format!("{kind} {by}: meets before")).or_default() += 1; continue; }
        let Some(x) = solid.body::<T>().and_then(T::finish_raw) else { *tally.entry(format!("{kind}: unbuilt")).or_default() += 1; continue };
        let Some(y) = T::finish_raw(other.body::<T>()) else { continue };
        let Ok(both) = topo::union(&x, &y, tol()) else { *tally.entry(format!("{kind} {by}: no union")).or_default() += 1; continue };
        let Some(both) = both.body().map(|b| b.body.clone()) else { continue };
        let body: &Body<T> = &both;
        if body.solids().count() != 2 { *tally.entry(format!("{kind} {by}: one solid")).or_default() += 1; continue; }
        let walls: Vec<V> = if case % 6 == 5 { vec![neg(X)] } else { vec![X] };
        for deg in [-5.0, -20.0, -40.0, 15.0] {
            let deg = deg * rng.range(0.7, 1.2);
            let z0 = if case % 6 == 5 { [0.35, 1.0, 1.65][rng.below(3)] } else { [0.0, 1.0, 2.0][rng.below(3)] };
            let ask = Ask { pull: Z, at: [0.0, 0.0, z0], normal: Z, angle: deg * DEG };
            let flat = if case % 6 == 5 { (walls[0], -3.4) } else { (X, 4.0) };
            let faces = on_plane(body, flat, &Pose::HOME);
            if faces.is_empty() { continue; }
            let got = match draft_faces(&both, &faces, draft_of(&ask, &Pose::HOME), tol()) {
                Ok(got) => got,
                Err(e) => { *tally.entry(format!("{kind} {by}: {}", arm(&e).chars().take(50).collect::<String>())).or_default() += 1; continue }
            };
            let Some((n, d)) = turned_plane(flat, &ask) else { continue };
            let mut new = solid.opened();
            if case % 6 == 5 {
                // The hollow's wall: its box opened into halves, which are taken off together.
                let (c, h) = ([2.0, 1.5, 1.0], [1.4, 1.1, 0.7]);
                let now = |p: V| {
                    let mut o = dot(neg(n), p) + d;
                    for (k, s) in [(0, -1.0), (1, 1.0), (1, -1.0), (2, 1.0), (2, -1.0)] { o = f64::max(o, s * (p[k] - c[k]) - h[k]); }
                    o
                };
                let hit = (0..40_000).filter(|_| { let Sh::Box(c, _, h) = &other else { return false }; let p = [0, 1, 2].map(|k| rng.range(c[k] - h[k], c[k] + h[k])); now(p) > 1e-3 }).count();
                let verdict = said(&got.made);
                let tag = match (hit, verdict) { (0, Said::Overlap) => "!! FALSE OVERLAP", (h, Said::Clear) if h > 0 => "!! MISSED", (0, Said::Undecided) => "undecided, clear", (_, Said::Undecided) => "undecided, overlaps", (0, _) => "clear", _ => "overlap" };
                if tag.starts_with("!!") { println!("{tag} seed {seed} case {case} {kind} {by} {deg} at {z0}, {hit}: {other:?}"); }
                *tally.entry(format!("{kind} {by}: {tag}")).or_default() += 1;
                continue;
            }
            new.0[0].1 = Sh::Half(n, d);
            let hit = apart(&new, rng, Some(&solid));
            let tag = match (hit, said(&got.made)) { (0, Said::Overlap) => "!! FALSE OVERLAP", (h, Said::Clear) if h > 0 => "!! MISSED", (0, Said::Undecided) => "undecided, clear", (_, Said::Undecided) => "undecided, overlaps", (0, _) => "clear", _ => "overlap" };
            if tag.starts_with("!!") { println!("{tag} seed {seed} case {case} {kind} {by} {deg} at {z0}, {hit}: {other:?}\n   {solid:?}"); }
            *tally.entry(format!("{kind} {by}: {tag}")).or_default() += 1;
        }
    }
    println!("---- beside, eps {:e}, seed {seed}, {:.0}s", tol().eps(), started.elapsed().as_secs_f64());
    for (k, v) in &tally { println!("{v:6} {k}"); }
}
#[test]
#[ignore = "a review probe"]
fn review4_beside_f64() { beside_solids::<f64>(240); }
#[test]
#[ignore = "a review probe"]
fn review4_beside_interval() { beside_solids::<Interval>(60); }

fn named4<T: Lane>() {
    let right = |a: f64, s: f64| Sh::Box([(a + 6.0) / 2.0, 1.5, 1.0], [X, Y, Z], [(6.0 - a) / 2.0, s, s]);
    let left = |b: f64, s: f64| Sh::Box([(b - 2.0) / 2.0, 1.5, 1.0], [neg(X), Y, neg(Z)], [(b + 2.0) / 2.0, s, s]);
    let void = |a: f64, b: f64, s: f64| Sh::Box([(a + b) / 2.0, 1.5, 1.0], [X, Y, Z], [(b - a) / 2.0, s, s]);
    let rod = |a: f64, b: f64, r: f64| Sh::P(Prim::Cyl { from: [a, 1.5, 1.0], to: [b, 1.5, 1.0], r });
    let cases: Vec<(&str, Vec<(Op, Sh)>, Vec<Do>)> = vec![
        ("pockets of one section", vec![(Op::Sub, right(2.5, 0.4)), (Op::Sub, left(1.5, 0.4))], vec![Do::Floor(6, 0.5), Do::Floor(6, 1.0), Do::Floor(6, 1.5), Do::Floor(6, 2.0)]),
        ("a narrow pocket before a wide one", vec![(Op::Sub, right(2.5, 0.2)), (Op::Sub, left(1.5, 0.4))], vec![Do::Floor(6, 1.0), Do::Floor(6, 1.5), Do::Floor(7, 1.5)]),
        ("bores of one radius", vec![(Op::Sub, rod(2.5, 6.0, 0.4)), (Op::Sub, Sh::P(Prim::Cyl { from: [1.5, 1.5, 1.0], to: [-2.0, 1.5, 1.0], r: 0.4 }))], vec![Do::Floor(6, 0.5), Do::Floor(6, 1.0), Do::Floor(6, 1.5)]),
        ("a wide and a narrow bore", vec![(Op::Sub, rod(2.5, 6.0, 0.4)), (Op::Sub, Sh::P(Prim::Cyl { from: [1.5, 1.5, 1.0], to: [-2.0, 1.5, 1.0], r: 0.2 }))], vec![Do::Floor(6, 1.0), Do::Floor(6, 1.5), Do::Side(7, 0.2), Do::Floor(7, 1.5)]),
        ("a void box", vec![(Op::Sub, void(2.0, 3.0, 0.4))], vec![Do::Flat(0, -0.5), Do::Flat(0, -1.0), Do::Flat(0, -1.5), Do::Flat(0, -2.0), Do::Flat(0, -2.5), Do::Draft(vec![0], 2.0, -30.0), Do::Draft(vec![0], 0.0, 50.0), Do::Draft(vec![0], -2.0, 50.0), Do::Floor(6, 1.9), Do::Floor(6, 2.0), Do::Floor(6, 2.5)]),
        ("a void rod", vec![(Op::Sub, rod(2.0, 3.0, 0.4))], vec![Do::Flat(0, -0.5), Do::Flat(0, -1.0), Do::Flat(0, -1.5), Do::Flat(0, -2.0), Do::Flat(0, -2.5), Do::Draft(vec![0], 0.0, 50.0), Do::Side(6, 0.55), Do::Side(6, 0.6), Do::Side(6, 0.7), Do::Side(6, 2.0)]),
        ("two voids", vec![(Op::Sub, void(2.5, 3.0, 0.4)), (Op::Sub, void(1.0, 1.5, 0.2))], vec![Do::Floor(6, 0.5), Do::Floor(6, 1.0), Do::Floor(6, 1.3), Do::Floor(6, 1.5), Do::Floor(6, 2.0)]),
        ("a void ball", vec![(Op::Sub, Sh::P(Prim::Ball { c: [2.5, 1.5, 1.0], r: 0.4 }))], vec![Do::Flat(0, -1.0), Do::Flat(0, -1.5), Do::Flat(0, -2.0), Do::Side(6, 0.55), Do::Side(6, 0.7), Do::Side(6, 3.0)]),
        ("a boss on the top", vec![(Op::Add, Sh::P(Prim::Cyl { from: [3.5, 1.5, 1.0], to: [3.5, 1.5, 3.0], r: 0.3 }))], vec![Do::Flat(0, -0.1), Do::Flat(0, -0.5), Do::Flat(0, -1.5), Do::Draft(vec![0], 0.0, 14.0), Do::Draft(vec![0], 0.0, 40.0)]),
    ];
    for (name, more, does) in cases {
        let solid = Solid::slab([4.0, 3.0, 2.0], more);
        let Some(done) = solid.body::<T>().and_then(T::finish_raw) else { println!("{name}: unbuilt"); continue };
        let operand: Body<T> = { let b: &Body<T> = &done; b.clone() };
        for what in does {
            let mut say = |tag: &str| {
                let mut rng = Rng::from_seed(3);
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act::<T>(&solid, &operand, &done, &what, ROOM, &mut rng)));
                println!("{name}, {what:?}{tag}: {}", match got { Ok((s, w)) => format!("{} {}", s.chars().take(70).collect::<String>(), w.map_or(String::new(), |w| format!("WRONG {w}"))), Err(_) => "PANIC".into() });
            };
            say("");
            topo::review_hooks::NOCHECK.store(true, Relaxed);
            say(" [no check]");
            topo::review_hooks::NOCHECK.store(false, Relaxed);
        }
    }
}
/// A wall drafted flush onto, short of and past the flat end of a void rod that leans as the
/// wall comes to lean.
fn flush4<T: Lane>() {
    for deg in [10.0_f64, 30.0] {
        let (s, c) = (deg * DEG).sin_cos();
        // The wall pivots on z = 0 and leans in by `deg`.
        let n = [c, 0.0, s];
        let on = |t: f64| { let p = [4.0 * c * c, 1.5, 4.0 * s * c]; let z = 1.0_f64; let x = 4.0 - z * s / c; add([x, 1.5, z], mul(n, t)) };
        for past in [0.3, 1e-3, 1e-6, 1e-8, 0.0, -1e-8, -1e-6, -1e-3, -0.3] {
            let end = on(-past);
            for round in [true, false] {
                let w = if round { Sh::P(Prim::Cyl { from: sub(end, mul(n, 0.8)), to: end, r: 0.3 }) } else { Sh::Box(sub(end, mul(n, 0.4)), [n, Y, cross(n, Y)], [0.4, 0.3, 0.3]) };
                let solid = Solid::slab([4.0, 3.0, 2.0], vec![(Op::Sub, w)]);
                let Some(done) = solid.body::<T>().and_then(T::finish_raw) else { println!("unbuilt"); continue };
                let operand: Body<T> = { let b: &Body<T> = &done; b.clone() };
                let what = Do::Draft(vec![0], 0.0, deg);
                let mut rng = Rng::from_seed(3);
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act::<T>(&solid, &operand, &done, &what, ROOM, &mut rng)));
                println!("lean {deg}, {past:e} short, {}: {}", if round { "a rod" } else { "a box" }, match got { Ok((s, w)) => format!("{} {}", s.chars().take(90).collect::<String>(), w.map_or(String::new(), |w| format!("WRONG {w}"))), Err(_) => "PANIC".into() });
            }
        }
    }
}
/// Crossings far smaller than the faces that cross, where the offset's budget may end first.
fn fine4<T: Lane>() {
    let mut served = vec![];
    for r in [0.3, 0.1, 0.03, 0.01, 0.003, 1e-3, 1e-4] {
        for deep in [1.0, 0.3, 0.1, 0.03, 0.01, 1e-3, 1e-4, 1e-5] {
            // A hole down through the slab, and a pocket whose floor comes onto its side.
            let hole = Sh::P(Prim::Cyl { from: [1.5, 1.5, -1.0], to: [1.5, 1.5, 3.0], r: 0.4 });
            let pin = Sh::P(Prim::Cyl { from: [2.5, 1.5, 1.0], to: [6.0, 1.5, 1.0], r });
            let ball = Sh::P(Prim::Ball { c: [1.5, 1.5, 1.0], r: 0.4 });
            let rod = Sh::P(Prim::Cyl { from: [1.2, 1.2, 0.4], to: [1.8, 1.8, 1.6], r: 0.2 });
            for (name, other, reach) in [("a hole", hole, 1.9), ("a void ball", ball, 1.9)] {
                let solid = Solid::slab([4.0, 3.0, 2.0], vec![(Op::Sub, pin.clone()), (Op::Sub, other)]);
                let Some(done) = solid.body::<T>().and_then(T::finish_raw) else { println!("unbuilt"); continue };
                let operand: Body<T> = { let b: &Body<T> = &done; b.clone() };
                let what = Do::Floor(6, 2.5 - reach + deep * 0.3);
                let mut rng = Rng::from_seed(3);
                let was: Vec<usize> = topo::review_hooks::HITS.iter().map(|h| h.load(Relaxed)).collect();
                let (said, wrong) = act::<T>(&solid, &operand, &done, &what, ROOM, &mut rng);
                let now: Vec<usize> = topo::review_hooks::HITS.iter().map(|h| h.load(Relaxed)).collect();
                if !said.starts_with("MovedFacesMeet") { served.push(format!("a pin of {r:e} {:e} into {name}: {} {:?}, engine refused {}", deep * 0.3, said.chars().take(40).collect::<String>(), wrong, now[5] - was[5])); }
            }
            let _ = rod;
        }
        // A wall of a void ball grown through the wall by `deep`.
        for deep in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
            let c = [4.0 - 2.0 * r - 1e-3, 1.5, 1.0];
            for (name, tool) in [("a void ball", Sh::P(Prim::Ball { c, r })), ("a void rod", Sh::P(Prim::Cyl { from: sub(c, [0.0, 0.5, 0.0]), to: add(c, [0.0, 0.5, 0.0]), r }))] {
                let solid = Solid::slab([4.0, 3.0, 2.0], vec![(Op::Sub, tool)]);
                let Some(done) = solid.body::<T>().and_then(T::finish_raw) else { println!("unbuilt"); continue };
                let operand: Body<T> = { let b: &Body<T> = &done; b.clone() };
                let was: Vec<usize> = topo::review_hooks::HITS.iter().map(|h| h.load(Relaxed)).collect();
                for what in [Do::Flat(0, -(r + 1e-3 + deep)), Do::Side(6, r + 1e-3 + deep)] {
                    let mut rng = Rng::from_seed(3);
                    let (said, wrong) = act::<T>(&solid, &operand, &done, &what, ROOM, &mut rng);
                    if !said.starts_with("MovedFacesMeet") { served.push(format!("{name} of {r:e}, {what:?} {deep:e} through the wall: {} {wrong:?}", said.chars().take(40).collect::<String>())); }
                }
            }
        }
    }
    println!("eps {:e}: {} passed by", tol().eps(), served.len());
    for s in served { println!("{s}"); }
}
#[test]
#[ignore = "a review probe"]
fn review4_fine_f64() { fine4::<f64>(); }
#[test]
#[ignore = "a review probe"]
fn review4_fine_interval() { fine4::<Interval>(); }
/// A pocket's floor sunk onto, into and past a hole whose wall is splines, and its like of a round
/// wall.
fn splined4() {
    use crate::common::draft_scene::{at_rest, boxed, cut, less};
    let raw = sweep::test_support::lofted_cylinder(6.0, tol());
    let origin = Point3::new(0.0, 0.0, 0.0);
    let turn = geom_core::Affine3::rotation_about_axis(origin, Vec3::unit_y(), core::f64::consts::FRAC_PI_2);
    let raw = topo::transform_rigid(&raw, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let to = geom_core::RigidMotion::translation(Vec3::new(-1.0, 2.0, 2.0)).unwrap();
    let splined = topo::transform_rigid(&raw, &to).unwrap();
    let round: Body<f64> = Sh::P(Prim::Cyl { from: [-1.0, 2.0, 2.0], to: [5.0, 2.0, 2.0], r: 1.0 }).body::<f64>();
    for (name, hole) in [("splines", splined), ("a cylinder", round)] {
        for (pocket, tool) in [
            ("a box", boxed::<f64>((1.5, 2.5), (1.5, 2.5), (3.5, 6.0))),
            ("a bore", Sh::P(Prim::Cyl { from: [2.0, 2.0, 3.5], to: [2.0, 2.0, 6.0], r: 0.5 }).body::<f64>()),
        ] {
            let body = less(less(boxed::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 4.0)), hole.clone()), tool);
            let operand = at_rest(body);
            let faces = on_plane(&operand, ([0.0, 0.0, 1.0], 3.5), &Pose::HOME);
            for down in [0.3, 0.45, 0.7, 1.0, 1.5, 2.5, 3.2] {
                let t0 = std::time::Instant::now();
                let mut moved: Body<f64> = { let b: &Body<f64> = &operand; b.clone() };
                
                let said = match topo::replace_faces_offset(&mut moved, &faces, -down, tol(), WorkAllowance::ONE) {
                    Err(e) => word(format!("{e:?}")),
                    Ok(_) => match f64::finish_raw(moved) {
                        None => "served raw, unfinished".into(),
                        Some(done) => {
                            let b: &Body<f64> = &done;
                            let band = Band::linear(tol()).unwrap();
                            let mut rng = Rng::from_seed(7);
                            let mut wrong = 0;
                            let mut asked = 0;
                            for _ in 0..400 {
                                let q = [rng.range(1.0, 3.0), rng.range(1.0, 3.0), rng.range(0.1, 3.9)];
                                let hole = (q[1] - 2.0).hypot(q[2] - 2.0) - 1.0;
                                let side = if pocket == "a box" { (q[0] - 2.0).abs().max((q[1] - 2.0).abs()) - 0.5 } else { (q[0] - 2.0).hypot(q[1] - 2.0) - 0.5 };
                                let out = hole.min(side.max(3.5 - down - q[2]));
                                if out.abs() < 1e-3 { continue; }
                                                                if let Ok(c) = topo::point_in_solid(b, Point3::new(q[0], q[1], q[2]), band, tol()) {
                                    asked += 1;
                                    if (c == SolidContainment::In) != (out > 0.0) { wrong += 1; }
                                }
                            }
                            format!("SERVED AND FINISHED, {wrong} of {asked} points wrong")
                        }
                    },
                };
                println!("{pocket} sunk {down} over {name}: {said} ({:.1}s)", t0.elapsed().as_secs_f64());
            }
        }
    }
}
#[test]
#[ignore = "a review probe"]
fn review4_splined_f64() { splined4(); }
#[test]
#[ignore = "a review probe"]
fn review4_flush_f64() { flush4::<f64>(); }
#[test]
#[ignore = "a review probe"]
fn review4_flush_interval() { flush4::<Interval>(); }
#[test]
#[ignore = "a review probe"]
fn review4_named_f64() { named4::<f64>(); }
#[test]
#[ignore = "a review probe"]
fn review4_named_interval() { named4::<Interval>(); }

const WIDE: (V, V) = ([-5.0, -0.8, -0.8], [9.0, 7.0, 2.8]);
const ROOM: (V, V) = ([-0.8, -0.8, -0.8], [6.2, 5.2, 3.6]);
const POST: (V, V) = ([-3.2, -3.2, -2.6], [3.2, 3.2, 2.6]);
const TALL: (V, V) = ([-1.7, -1.7, -5.4], [1.7, 1.7, 7.8]);

#[test]
#[ignore = "a review probe"]
fn review3_passing_f64() { sweep3::<f64>("passing", 9, 270, ROOM, passing); }
#[test]
#[ignore = "a review probe"]
fn review3_passing_interval() { sweep3::<Interval>("passing I", 9, 90, ROOM, passing); }
#[test]
#[ignore = "a review probe"]
fn review3_marched_f64() { sweep3::<f64>("marched", 6, 150, POST, marched); }
#[test]
#[ignore = "a review probe"]
fn review3_marched_interval() { sweep3::<Interval>("marched I", 6, 40, POST, marched); }
#[test]
#[ignore = "a review probe"]
fn review3_conic_f64() { sweep3::<f64>("conic", 1, 90, TALL, conic); }
#[test]
#[ignore = "a review probe"]
fn review3_conic_interval() { sweep3::<Interval>("conic I", 1, 30, TALL, conic); }

