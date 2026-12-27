//! Round 3's probes: offsets, shells and drafts whose corners pass their old
//! places wholly, against a formula. They never merge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::all)]

use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;

use geom_core::{Band, Interval, Point3, Vec3, WorkAllowance};
use geom::Surface;
use test_utils::fuzz::Rng;
use topo::{Body, FaceKey, SolidContainment, draft_faces};

use super::draft_plane_walls::{DEG, Lane, mid, rect, slab, tol};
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
                    vec![super::draft_plane_walls::ring(&r)],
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
            Sh::Box(c, w, h) => Sh::Box(*c, *w, [h[0], h[1] + t, h[2] + t]),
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

fn check<T: Lane>(done: &super::draft_plane_walls::Done<T>, f: &dyn Fn(V) -> (f64, f64), of: &[Solid], span: (V, V), rng: &mut Rng, n: usize) -> Option<String> {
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
    Draft(Vec<usize>, f64, f64),
}

fn word(s: String) -> String { s.chars().take_while(|c| c.is_alphanumeric()).collect() }

/// How `what` answers, and what is wrong with it.
fn act<T: Lane>(solid: &Solid, operand: &Body<T>, done: &super::draft_plane_walls::Done<T>, what: &Do, span: (V, V), rng: &mut Rng) -> (String, Option<String>) {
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
            let (back, second, own) = (now[0] - was[0], now[1] - was[1], now[2] - was[2]);
            let (says, wrong) = got.unwrap_or_else(|_| ("PANIC".into(), Some("panic".into())));
            let mut by = String::new();
            if back > 0 {
                topo::review_hooks::AS_MAIN.store(true, Relaxed);
                let mut one = Rng::from_seed(case);
                let main = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| act::<T>(&solid, &operand, &done, what, span, &mut one)));
                topo::review_hooks::AS_MAIN.store(false, Relaxed);
                by = format!(" [turned back {}; as main: {}]", if second > 0 { "and placed" } else { "none" }, main.map_or("PANIC".into(), |m| m.0));
            } else if own > 0 { by = " [own]".into(); }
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

/// `kept_root` alone on a conic: a chord followed step by step from the old
/// plane to the new, against the turn and the place that it names.
fn chords<T: Lane + geom_brep::ScalarLanes>() {
    let band = Band::linear(tol()).unwrap();
    let mut rng = Rng::from_seed(env("REVIEW_SEED", 1));
    let (mut n, mut refused, mut bad, mut worst) = (0, BTreeMap::<String, usize>::new(), 0, 0.0_f64);
    let v = |a: V| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
    for _ in 0..env("REVIEW_CASES", 200_000) {
        let (a, b) = (1.0, [1.0, 0.7, 0.2, 0.05, 1.5, 12.0][rng.below(6)]);
        let half = |rng: &mut Rng| match rng.below(4) {
            0 => rng.range(0.002, 0.05),
            1 => core::f64::consts::PI - rng.range(0.002, 0.05),
            _ => rng.range(0.05, 3.09),
        };
        let (h0, h1) = (half(&mut rng), half(&mut rng));
        let phi = [0.0, core::f64::consts::PI, 1e-7, rng.range(-3.2, 3.2), rng.range(-3.2, 3.2)][rng.below(5)];
        let turn = [1.0, -1.0][rng.below(2)] * match rng.below(4) {
            0 => rng.range(0.0, 0.01),
            1 => core::f64::consts::PI - rng.range(0.001, 0.05),
            _ => rng.range(0.0, 3.13),
        };
        // The plane with middle `m` and half arc `h` in the conic's own angle.
        let lean = [0.0, 0.3, -2.0][rng.below(3)];
        let plane = |m: f64, h: f64| {
            let n = [m.cos() / a, m.sin() / b, 0.0];
            let l = len(n);
            let nn = unit(add(mul(n, 1.0 / l), [0.0, 0.0, lean]));
            let o = mul(n, h.cos() / (l * l));
            let u = unit([-n[1], n[0], 0.0]);
            Surface::Plane { frame: geom::Frame::new(Point3::new(o[0], o[1], o[2]).map(T::from_f64), v(nn), v(u)) }
        };
        let s = [1.0, -1.0][rng.below(2)];
        let copy = [0.0, 1.0, -1.0][rng.below(3)] * core::f64::consts::TAU;
        let seed = phi + s * h0 + copy;
        let want = phi + turn + s * h1 + copy;
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), v([0.0, 0.0, 1.0]), v([1.0, 0.0, 0.0])),
            geom_core::Size::fixture(T::from_f64(a)),
            geom_core::Size::fixture(T::from_f64(b)),
        ));
        let (old, new) = (plane(phi, h0), plane(phi + turn, h1));
        let (p, d) = carrier.ders1(T::from_f64(seed));
        let g = geom_brep::implicit_gradient(&old, p);
        let was = g.dot(d) / (g.norm() * d.norm());
        // The edge that ends here: either arc, or a piece of one.
        let run = [1.0, -1.0][rng.below(2)] * rng.range(0.01, 6.2);
        let span = if run > 0.0 { (seed, seed + run) } else { (seed + run, seed) };
        n += 1;
        match topo::review_hooks::kept_root([&old, &new], &carrier, (T::from_f64(seed), was), (T::from_f64(span.0), T::from_f64(span.1)), band) {
            Err(e) => *refused.entry(word(e)).or_default() += 1,
            Ok(t) => {
                let e = (mid(t) - want).abs();
                worst = worst.max(e);
                if e > 1e-5 {
                    bad += 1;
                    if bad < 12 { println!("!! semi {a} {b} phi {phi} h {h0}->{h1} turn {turn} side {s} lean {lean} span {span:?}: {} for {want}", mid(t)); }
                }
            }
        }
    }
    println!("chords: {n} asked, {bad} wrong, worst {worst:e}, refused {refused:?}");
}
#[test]
#[ignore = "a review probe"]
fn review3_chords_f64() { chords::<f64>(); }
#[test]
#[ignore = "a review probe"]
fn review3_chords_interval() { chords::<Interval>(); }

/// `centre_moved` alone: an open spline arc of a bent closed loop onto the
/// loop grown and slid, by how near its carried middle's foot comes to its
/// own middle there, in shares of the turn.
#[test]
#[ignore = "a review probe"]
fn review3_carried() {
    let tau = core::f64::consts::TAU;
    let shapes: [(&str, fn(f64) -> [f64; 2]); 4] = [
        ("oval 20:1", |t| [t.cos(), 0.05 * t.sin()]),
        ("kidney", |t| { let r = 1.0 + 0.6 * t.cos(); [r * t.cos() - 0.3, 0.5 * r * t.sin() + 0.7 * (r * t.cos()).powi(2)] }),
        ("bean", |t| [t.cos(), 0.25 * t.sin() + 0.8 * t.cos().powi(2)]),
        ("near a node", |t| [t.sin(), 0.6 * (2.0 * t).sin() + 0.02 * t.cos()]),
    ];
    let fit = |f: &dyn Fn(f64) -> [f64; 2], lo: f64, hi: f64| {
        let n = 200;
        let mut knots = vec![0.0, 0.0];
        knots.extend((1..n).map(|i| f64::from(i) / f64::from(n)));
        knots.extend([1.0, 1.0]);
        let pts = (0..=n).map(|i| { let p = f(lo + (hi - lo) * f64::from(i) / f64::from(n)); Point3::new(p[0], p[1], 0.0) }).collect::<Vec<_>>();
        geom::NurbsCurve3::new(geom_core::KnotVector::clamped(knots, 1).unwrap(), pts, vec![1.0; n as usize + 1]).unwrap()
    };
    for (name, f) in shapes {
        let (mut far, mut n, mut worst) = (0, 0, String::new());
        for grow in [0.9, 1.0, 1.1, 1.3] {
            for slide in [[0.0, 0.0], [0.1, 0.0], [0.0, 0.1], [0.5, 0.2], [0.0, 1.0]] {
                let g = |t: f64| { let p = f(t); [grow * p[0] + slide[0], grow * p[1] + slide[1]] };
                let whole = fit(&g, 0.0, tau);
                let ring = geom::Curve3::Nurbs(std::sync::Arc::new(whole));
                for at in 0..16 {
                    for share in [0.1, 0.4, 0.7, 0.95] {
                        let m = tau * f64::from(at) / 16.0;
                        let arc = geom::Curve3::Nurbs(std::sync::Arc::new(fit(&|t| f(t), m - tau * share / 2.0, m + tau * share / 2.0)));
                        let by = topo::review_hooks::carried((&arc, (0.0, 1.0)), (&ring, (0.0, 1.0)));
                        let p = f(m);
                        let c = [p[0] + by.x, p[1] + by.y];
                        let (mut best, mut foot) = (f64::INFINITY, 0.0);
                        for k in 0..2000 {
                            let t = tau * f64::from(k) / 2000.0;
                            let q = g(t);
                            let e = (q[0] - c[0]).hypot(q[1] - c[1]);
                            if e < best { best = e; foot = t; }
                        }
                        let off = ((foot - m + tau / 2.0).rem_euclid(tau) - tau / 2.0).abs() / tau;
                        n += 1;
                        if off > 0.25 { far += 1; if worst.is_empty() { worst = format!("grow {grow} slide {slide:?} mid {at}/16 share {share}: off by {off:.2} of the turn"); } }
                    }
                }
            }
        }
        println!("{name}: {far} of {n} on another side; {worst}");
    }
}
