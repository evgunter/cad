//! Review probes for PR 11087.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{
    BASE, Cells, block, cell, copy_of, cut, empty, flag, plane, pose, prism, stands, stood_base,
    v, values, written,
};
use editor_core::mate::finer_mate;
use editor_core::pose::{PoseDef, PoseRole as R, RoleRead};
use editor_core::{
    Coord, EditError, Mate, MateFault, MateSense, Mating, Operand, Orientation, PoseValue,
    ProfileDoc, RecipeNodeId, Sensed, StableName, VarKind as K,
};
use geom_core::linalg::{Affine3, Point3, Vec3};

struct Rng(u64);
impl Rng {
    fn n(&mut self, k: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % k
    }
    fn b(&mut self) -> bool {
        self.n(2) == 1
    }
    fn f(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * (self.n(1_000_000) as f64 / 1e6)
    }
}

/// A tree of definitions; `flips` says whether the flips are written.
#[derive(Debug, Clone)]
enum T {
    Face(usize),
    Edge(usize),
    Flag,
    Spin(Box<T>, Option<R>, usize, f64),
    Slide(Box<T>, Option<R>, usize, f64),
    Flip(Box<T>, Option<R>),
    Cut(Box<T>, Option<R>, Box<T>, Option<R>),
    Through(Box<T>, Option<R>, Box<T>, Option<R>),
    Corner,
}
type Read = (Box<T>, Option<R>);

struct C {
    faces: Vec<StableName>,
    edges: Vec<StableName>,
    corner: StableName,
}
impl C {
    fn of(doc: &ProfileDoc, b: RecipeNodeId) -> Self {
        let c = Cells::of(doc, b);
        C {
            faces: vec![
                c.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
                c.face([0.0; 3], [0.0, -1.0, 0.0]),
                c.face([1.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
            ],
            edges: vec![
                c.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
                c.edge([4.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
                c.edge([1.0, 3.0, 0.0], [0.0, 0.0, 1.0]),
            ],
            corner: c.vertex([4.0, 0.0, 1.0]),
        }
    }
    fn op(&self, b: RecipeNodeId, t: &T, flips: bool) -> Operand {
        let rd = |t: &T, r: Option<R>| RoleRead { read: self.op(b, t, flips), role: r };
        match t {
            T::Face(k) => plane(b, &self.faces[*k]),
            T::Edge(k) => fixture::axis(cell(b, &self.edges[*k])),
            T::Flag => flag(b, &self.faces[0], &self.edges[0]),
            T::Corner => fixture::point_of(cell(b, &self.corner)),
            T::Spin(t, r, k, by) => pose(PoseDef::Spin {
                pose: rd(t, *r),
                about: fixture::axis(cell(b, &self.edges[*k])).into(),
                by: ang(*by),
            }),
            T::Slide(t, r, k, by) => pose(PoseDef::Slide {
                pose: rd(t, *r),
                along: RoleRead::through(plane(b, &self.faces[*k]), R::Normal),
                by: len(*by),
            }),
            T::Flip(t, r) if flips => pose(PoseDef::Flip { pose: rd(t, *r) }),
            // same thing with no flip: a slide by nothing
            T::Flip(t, r) => pose(PoseDef::Slide {
                pose: rd(t, *r),
                along: RoleRead::through(plane(b, &self.faces[0]), R::Normal),
                by: len(0.0),
            }),
            T::Cut(p, r, q, s) => pose(PoseDef::Cut { pose: rd(p, *r), by: rd(q, *s) }),
            T::Through(p, r, q, s) => pose(PoseDef::Through { axis: rd(p, *r), point: rd(q, *s) }),
        }
    }
}
fn leaf(r: &mut Rng, k: K) -> T {
    match k {
        K::Plane => T::Face(r.n(3) as usize),
        K::Axis => T::Edge(r.n(3) as usize),
        K::Flag => T::Flag,
        K::Point => T::Corner,
        K::Pivot => T::Cut(Box::new(T::Face(0)), None, Box::new(T::Edge(2)), None),
        K::Frame => T::Cut(Box::new(T::Flag), None, Box::new(T::Face(2)), None),
        _ => unreachable!(),
    }
}
/// a read of kind `k`, possibly through a role of a finer pose.
fn read(r: &mut Rng, k: K, d: u32) -> Read {
    if d > 0 && r.n(3) == 0 {
        let roles: Vec<R> = R::ALL
            .into_iter()
            .filter(|x| x.kind() == k && matches!(x.of(), K::Frame | K::Pivot | K::Flag))
            .collect();
        if !roles.is_empty() {
            let role = roles[r.n(roles.len() as u64) as usize];
            return (Box::new(tree(r, role.of(), d)), Some(role));
        }
    }
    (Box::new(tree(r, k, d)), None)
}
fn tree(r: &mut Rng, k: K, d: u32) -> T {
    if d == 0 {
        return leaf(r, k);
    }
    let c = r.n(10);
    if c < 3 && k != K::Point {
        let (t, role) = read(r, k, d - 1);
        // no flip of a flip: a door form of its own
        return if matches!(*t, T::Flip(..)) { T::Slide(t, role, 0, 0.0) } else { T::Flip(t, role) };
    }
    if c == 3 {
        let (t, role) = read(r, k, d - 1);
        return T::Spin(t, role, r.n(3) as usize, r.f(-1.2, 1.2));
    }
    if c == 4 {
        let (t, role) = read(r, k, d - 1);
        return T::Slide(t, role, r.n(3) as usize, r.f(-1.0, 1.0));
    }
    let two = |r: &mut Rng, a, b, f: fn(Box<T>, Option<R>, Box<T>, Option<R>) -> T| {
        let (p, q) = (read(r, a, d - 1), read(r, b, d - 1));
        f(p.0, p.1, q.0, q.1)
    };
    match k {
        K::Flag => two(r, K::Plane, K::Plane, T::Cut),
        K::Pivot if r.b() => two(r, K::Plane, K::Axis, T::Cut),
        K::Pivot => two(r, K::Axis, K::Plane, T::Cut),
        K::Frame if r.n(4) == 0 => two(r, K::Axis, K::Point, T::Through),
        K::Frame => two(r, K::Flag, K::Plane, T::Cut),
        _ => leaf(r, k),
    }
}
fn facing(value: &PoseValue<f64>, role: R) -> Vec3<f64> {
    match role.read(value) {
        Some(PoseValue::Axis(line)) => line.dir().get(),
        Some(PoseValue::Plane { normal, .. }) => normal.get(),
        Some(PoseValue::Direction { dir }) => dir.get(),
        other => panic!("{role}: {other:?}"),
    }
}

/// Claim 1, by random trees four deep over every role of every part.
#[test]
fn rv_sense_walk() {
    let mut r = Rng(0x9E3779B97F4A7C15);
    let (doc, base, stood) = stood_base(empty("rv_senses"));
    let (doc, body, copy) = block(doc);
    let c = C::of(&doc, base);
    let own = Cells::of(&doc, body);
    let edge = own.edge([0.0; 3], [1.0, 0.0, 0.0]);
    let foot = own.face([0.0; 3], [0.0, 0.0, -1.0]);
    let (mut seen, mut skipped, mut other, mut bad) = ([0, 0], 0, 0, 0);
    let rounds: u32 = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    for _ in 0..rounds {
        let mut asked = Vec::new();
        for _ in 0..25 {
            let k = [K::Flag, K::Pivot, K::Frame, K::Frame][r.n(4) as usize];
            let depth = 2 + r.n(3) as u32;
            let t = tree(&mut r, k, depth);
            let roles: Vec<R> = R::ALL
                .into_iter()
                .filter(|x| x.of() == k && x.kind() != K::Point)
                .collect();
            let role = roles[r.n(roles.len() as u64) as usize];
            asked.push((t, role));
        }
        // each alone first: a refusal at the door fails the batch
        for (t, role) in asked {
            let defs = [
                (c.op(base, &t, true), role),
                (c.op(base, &t, false), role),
            ];
            let role_v = |x: R| if matches!(x.kind(), K::Plane) { None } else { Some(x) };
            let vals = {
                // `values` slides along a role: a plane role is read as its line/axis
                let alt = match (role.of(), role) {
                    (K::Flag, _) => R::Line,
                    (K::Frame, _) => R::X,
                    (_, x) => role_v(x).unwrap(),
                };
                let ds = [(defs[0].0.clone(), alt), (defs[1].0.clone(), alt)];
                values(&doc, base, &ds)
            };
            let [Ok(a), Ok(b)] = &vals[..] else {
                skipped += 1;
                continue;
            };
            let turned = facing(a, role).dot(facing(b, role));
            if (turned.abs() - 1.0).abs() > 1e-6 {
                other += 1;
                continue;
            }
            let on = match role.kind() {
                K::Plane => plane(body, &foot),
                _ => fixture::axis(cell(body, &edge)),
            };
            let mate = Mate {
                on: on.into(),
                to: RoleRead::through(c.op(stood, &t, true), role),
                sensed: Some(Sensed::new(MateSense::Same)),
            };
            let placed = editor_core::Placed::of(&doc, vec![mate], Vec::new());
            let answer = written(&doc, copy, placed.mates, placed.values);
            let reversed = matches!(&answer, Err(EditError::MateRefused { fault, .. })
                if matches!(**fault, MateFault::Reversed { .. }));
            if !(reversed || answer.is_ok()) {
                println!("DOOR {role} {t:?}: {answer:?}");
                bad += 1;
                continue;
            }
            seen[usize::from(reversed)] += 1;
            if reversed != (turned < 0.0) {
                println!("MISMATCH {role} turned {turned} reversed {reversed}: {t:?}");
                bad += 1;
            }
        }
    }
    println!("seen {seen:?} skipped {skipped} not comparable {other} bad {bad}");
    assert_eq!(bad, 0);
}

/// Value of an `on`/`to` of a mate, carried by a motion.
fn carried(val: &PoseValue<f64>, at: &Affine3<f64>) -> (Vec<Vec3<f64>>, Point3<f64>, K) {
    let l = |d: Vec3<f64>| at.linear * d;
    let q = |x: Point3<f64>| at.transform_point(x);
    match val {
        PoseValue::Plane { normal, offset } => (
            vec![l(normal.get())],
            q(Point3::origin() + normal.get() * *offset),
            K::Plane,
        ),
        PoseValue::Axis(a) => (vec![l(a.dir().get())], q(a.foot()), K::Axis),
        PoseValue::Pivot { point, dir } => (vec![l(dir.get())], q(*point), K::Pivot),
        PoseValue::Flag(f) => (
            vec![l(f.line().dir().get()), l(f.side().get()), l(f.normal().get())],
            q(f.line().foot()),
            K::Flag,
        ),
        PoseValue::Frame(f) => (
            vec![l(f.u().get()), l(f.v().get()), l(f.w().get())],
            q(f.origin()),
            K::Frame,
        ),
        PoseValue::Point { position } => (vec![], q(*position), K::Point),
        o => panic!("{o:?}"),
    }
}
/// How far a copy at `at` is off holding `on ≡ to` in `opposed`.
fn off(on: &PoseValue<f64>, at: &Affine3<f64>, to: &PoseValue<f64>, st: &Affine3<f64>, opp: bool) -> f64 {
    let (d, p, k) = carried(on, at);
    let (e, q, k2) = carried(to, st);
    assert_eq!(k, k2);
    let s = if opp { -1.0 } else { 1.0 };
    let turn = d.iter().zip(&e).map(|(a, b)| (*a - *b * s).norm()).fold(0.0, f64::max);
    let w = p - q;
    let shift = match k {
        K::Plane => w.dot(e[0]).abs(),
        K::Axis => w.cross(e[0]).norm(),
        K::Flag => w.cross(e[0]).norm(),
        _ => w.norm(),
    };
    turn.max(shift)
}

/// Claim 2: every pair of kinds, senses, and flips; square and tilted.
#[test]
fn rv_finer_mate() {
    let (doc, base, stood) = stood_base(empty("rv_finer"));
    // An oblique body: a wedge in plan, extruded.
    let wedge = [(0.0, 0.0), (2.0, 0.3), (1.6, 1.5), (-0.4, 1.1)];
    let mut cache = std::collections::HashMap::<String, PoseValue<f64>>::new();
    let mut tally = std::collections::BTreeMap::<String, [u32; 5]>::new();
    for (shape, tilt) in [("square", 0.0), ("tilted", 0.35), ("tilted2", -0.8)] {
        if std::env::var("RV_SHAPE").is_ok_and(|s| s != shape) { continue; }
        let (doc, body) = if shape == "tilted2" {
            prism(doc.clone(), &wedge, 0.5)
        } else {
            prism(doc.clone(), &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)], 0.5)
        };
        let (doc, copy) = copy_of(doc, body);
        let st = stands(&doc, stood);
        let bc = Cells::of(&doc, body);
        let bf = if shape == "tilted2" {
            let d = |a: (f64, f64), b: (f64, f64)| {
                let (x, y) = (b.0 - a.0, b.1 - a.1);
                let n = x.hypot(y);
                [y / n, -x / n, 0.0]
            };
            vec![
                bc.face([0.0; 3], [0.0, 0.0, -1.0]),
                bc.face([0.0; 3], d(wedge[0], wedge[1])),
                bc.face([0.0; 3], d(wedge[3], wedge[0])),
            ]
        } else {
            vec![
                bc.face([0.0; 3], [0.0, 0.0, -1.0]),
                bc.face([0.0; 3], [0.0, -1.0, 0.0]),
                bc.face([0.0; 3], [-1.0, 0.0, 0.0]),
            ]
        };
        let be = if shape == "tilted2" {
            vec![
                bc.edge([0.0; 3], { let n = 2f64.hypot(0.3); [2.0 / n, 0.3 / n, 0.0] }),
                bc.edge([0.0; 3], [0.0, 0.0, 1.0]),
            ]
        } else {
            vec![bc.edge([0.0; 3], [1.0, 0.0, 0.0]), bc.edge([0.0; 3], [0.0, 0.0, 1.0])]
        };
        let bp = bc.vertex([wedge[2].0, wedge[2].1, 0.0].map(|x| if shape == "tilted2" { x } else { x * 0.0 }));
        let bp2 = if shape == "tilted2" { bp } else { bc.vertex([2.0, 1.5, 0.5]) };
        let c = C::of(&doc, base);
        let spun = |b, p: Operand, k: usize| {
            if tilt == 0.0 { return p; }
            pose(PoseDef::Spin { pose: p.into(), about: fixture::axis(cell(b, &c.edges[k])).into(), by: ang(tilt) })
        };
        let on = |k: K, nth: usize| match k {
            K::Plane => plane(body, &bf[nth]),
            K::Axis => fixture::axis(cell(body, &be[nth % 2])),
            K::Flag => flag(body, &bf[0], &be[0]),
            _ => fixture::point_of(cell(body, &bp2)),
        };
        let to = |b, k: K, nth: usize| match k {
            K::Plane => spun(b, plane(b, &c.faces[nth]), (nth + 1) % 3),
            K::Axis => fixture::axis(cell(b, &c.edges[[0, 2][nth % 2]])),
            K::Flag => flag(b, &c.faces[0], &c.edges[0]),
            _ => fixture::point_of(cell(b, &c.corner)),
        };
        // held kind+pick, by kind+pick
        let pairs: Vec<((K, usize), (K, usize))> = vec![
            ((K::Plane, 0), (K::Plane, 1)),
            ((K::Plane, 1), (K::Plane, 0)),
            ((K::Plane, 1), (K::Plane, 2)),
            ((K::Plane, 0), (K::Axis, 1)),
            ((K::Plane, 1), (K::Axis, 1)),
            ((K::Axis, 1), (K::Plane, 0)),
            ((K::Axis, 0), (K::Plane, 2)),
            ((K::Flag, 0), (K::Plane, 2)),
            ((K::Axis, 1), (K::Point, 0)),
            ((K::Axis, 0), (K::Point, 0)),
        ];
        for (h, b) in pairs {
            let bits = if matches!(b.0, K::Point) { 8 } else { 64 };
            for f in 0..bits {
                let bit = |k: u32| f >> k & 1 == 1;
                let mk = |(k, nth): (K, usize), sense: bool, fon: bool, fto: bool| {
                    let fl = |x: Operand, t: bool| if t && k != K::Point { fixture::flip(x) } else { x };
                    let sens = editor_core::mate::holds_sense(k);
                    let m = |tb| Mate {
                        on: RoleRead::plain(fl(on(k, nth), fon)),
                        to: RoleRead::plain(fl(to(tb, k, nth), fto)),
                        sensed: sens.then(|| Sensed::new(if sense { MateSense::Opposed } else { MateSense::Same })),
                    };
                    (m(stood), m(base), sens && sense)
                };
                let (m1, v1, o1) = mk(h, bit(0), bit(1), bit(2));
                let (m2, v2, o2) = mk(b, bit(3), bit(4), bit(5));
                let key = format!("{shape} {}[{}] by {}[{}]", h.0, h.1, b.0, b.1);
                let t = tally.entry(key.clone()).or_default();
                let Some(one) = finer_mate(&doc, &Mating::from(m1.clone()), &Mating::from(m2.clone())) else {
                    t[4] += 1;
                    continue;
                };
                let one = one.oriented(Orientation::IDENTITY);
                let kind = match (h.0, b.0) { (K::Plane, K::Plane) => K::Flag, (K::Flag, _) | (_, K::Point) => K::Frame, _ => K::Pivot };
                let vals = match kind {
                    K::Pivot => vec![(Coord::SPIN, ang(0.3))],
                    K::Flag => vec![(Coord::SLIDE, len(0.4))],
                    _ => vec![],
                };
                let doc2 = match written(&doc, copy, vec![one.clone()], vals) {
                    Ok(d) => d,
                    Err(EditError::MateRefused { fault, .. }) if matches!(*fault, MateFault::Reversed { .. }) => {
                        // right only where the held mate alone refuses so.
                        let alone = editor_core::Placed::of(&doc, vec![m1.clone()], vec![]);
                        let alone = written(&doc, copy, alone.mates, alone.values);
                        assert!(alone.is_err(), "{key} {f:b}: reversed though the held is admitted");
                        t[3] += 1;
                        continue;
                    }
                    Err(e) => panic!("{key} {f:b}: {e:?}"),
                };
                let poses = fixture::solve(&doc2, &editor_core::EvalOptions::default(), geom_core::Tol::witness());
                if let Some(fault) = poses.fault(copy) {
                    if f == 0 { println!("{key} fault: {fault}"); }
                    t[2] += 1;
                    continue;
                }
                let at = poses.relative_map(copy).unwrap();
                let role = |k: K| match k { K::Plane => R::Normal, K::Axis => R::Direction, K::Flag => R::Line, _ => R::Origin };
                let mut val = |body, m: &Mate<editor_core::Formula>, on: bool, k: K| {
                    let r = if on { &m.on } else { &m.to };
                    if k == K::Point {
                        let q = if on { if shape == "tilted2" { [1.6, 1.5, 0.0] } else { [2.0, 1.5, 0.5] } } else { [4.0, 0.0, 1.0] };
                        return PoseValue::Point { position: Point3::origin() + v(q) };
                    }
                    cache.entry(format!("{shape}{body:?}{:?}", r.read)).or_insert_with(|| values(&doc, body, &[(r.read.clone(), role(k))]).remove(0).unwrap()).clone()
                };
                let (h_on, h_to) = (val(body, &v1, true, h.0), val(base, &v1, false, h.0));
                let (b_on, b_to) = (val(body, &v2, true, b.0), val(base, &v2, false, b.0));
                let e = off(&h_on, &at, &h_to, &st, o1);
                assert!(e < 1e-9, "{key} {f:b}: the held is off by {e}");
                let e2 = off(&b_on, &at, &b_to, &st, o2);
                // Could one copy hold both? (dirs compare)
                let id = Affine3::identity();
                let dirs = |x: &PoseValue<f64>| { let (d, _, k) = carried(x, &id); if k == K::Flag { d[0] } else { *d.first().unwrap_or(&v([0.0; 3])) } };
                let s = |o: bool| if o { -1.0 } else { 1.0 };
                let both = match b.0 {
                    K::Point => false,
                    _ => (dirs(&h_on).dot(dirs(&b_on)) - dirs(&h_to).dot(dirs(&b_to)) * s(o1) * s(o2)).abs() < 1e-9,
                };
                if both && e2 > 1e-9 {
                    t[1] += 1;
                    if t[1] == 1 { println!("{key} {f:b}: could hold both, `by` is off by {e2}"); }
                } else {
                    t[0] += 1;
                }
            }
        }
    }
    println!("[ok, by-not-held-though-possible, fault, reversed-as-held, none]");
    for (k, t) in tally {
        println!("{k}: {t:?}");
    }
}

/// Claim 3: how far a cut's flag is off its own plane as the planes near parallel.
#[test]
fn rv_near_parallel_flag() {
    let (doc, body) = prism(empty("rv_near"), &BASE, 1.0);
    let c = C::of(&doc, body);
    let sp = |p: Operand, k: usize, by: f64| pose(PoseDef::Spin { pose: p.into(), about: fixture::axis(cell(body, &c.edges[k])).into(), by: ang(by) });
    for by in [1e-1, 1e-3, 1e-5, 1e-6, 1e-7, 2e-8] {
        let a = || sp(sp(plane(body, &c.faces[0]), 1, 0.4), 2, 0.7);
        let b = sp(a(), 0, by);
        let vals = values(&doc, body, &[(a(), R::Normal), (b.clone(), R::Normal), (cut(a(), b.clone()), R::Line)]);
        let (PoseValue::Plane { normal: n, offset: o }, PoseValue::Plane { normal: m, offset: q }) = (vals[0].as_ref().unwrap(), vals[1].as_ref().unwrap()) else { panic!() };
        match &vals[2] {
            Ok(PoseValue::Flag(f)) => {
                let p = f.line().foot() - Point3::origin();
                println!("angle {by:e}: foot {p:?} off a {:e}, off b {:e}, foot.dir {:e}, sine {:e}", p.dot(n.get()) - o, p.dot(m.get()) - q, p.dot(f.line().dir().get()), n.get().cross(m.get()).norm());
            }
            e => println!("angle {by:e}: {e:?}"),
        }
    }
}

/// Claim 6: the meeting line of random planes, printed to compare trees.
#[test]
fn rv_meet_dump() {
    let mut r = Rng(0xD1B54A32D192ED03);
    let (doc, body) = prism(empty("rv_meet"), &BASE, 1.0);
    let c = C::of(&doc, body);
    let sp = |p: Operand, k: usize, by: f64| pose(PoseDef::Spin { pose: p.into(), about: fixture::axis(cell(body, &c.edges[k])).into(), by: ang(by) });
    let mut asked = Vec::new();
    for i in 0..120 {
        let mut pl = || {
            let mut p = plane(body, &c.faces[r.n(3) as usize]);
            for _ in 0..r.n(3) { p = sp(p, r.n(3) as usize, r.f(-2.0, 2.0)); }
            if r.n(4) == 0 { p = fixture::flip(p); }
            p
        };
        let a = pl();
        let b = match i % 6 {
            // near parallel, across the band
            0 => sp(a.clone(), 0, [0.0, 0.5e-9, 5e-9, 2e-8, 1e-6][i / 6 % 5]),
            // a plane spun about the line it meets in: the claimed line
            1 => { let q = pl(); sp(a.clone(), 0, 0.3); let l = line_of(a.clone(), q); pose(PoseDef::Spin { pose: a.clone().into(), about: l, by: ang(0.5) }) }
            _ => pl(),
        };
        asked.push(line_read(a, b));
    }
    for (i, v) in values(&doc, body, &asked).iter().enumerate() {
        match v {
            Ok(PoseValue::Axis(l)) => { let (d, f) = (l.dir().get(), l.foot()); println!("L {i} {:?} {:?}", [d.x, d.y, d.z], [f.x, f.y, f.z]) }
            Ok(PoseValue::Flag(l)) => { let l = l.line(); let (d, f) = (l.dir().get(), l.foot()); println!("L {i} {:?} {:?}", [d.x, d.y, d.z], [f.x, f.y, f.z]) }
            Err(e) => println!("L {i} {}", format!("{e:?}").split('{').next().unwrap()),
            o => println!("L {i} {o:?}"),
        }
    }
}
fn line_read(a: Operand, b: Operand) -> (Operand, R) { (cut(a, b), R::Line) }
fn line_of(a: Operand, b: Operand) -> RoleRead<Operand> { RoleRead::through(cut(a, b), R::Line) }

/// Claims 4 and 7: other cuts than the author's, on a base turned about all
/// three axes, their tangents beside differences and their boxes over members.
#[test]
fn rv_tangents_and_boxes() {
    use editor_core::Dimension::{Angle, Length};
    use editor_core::TargetAxis as X;
    let made = |dim, stand: &dyn Fn(editor_core::Formula) -> Vec<(Coord<Operand>, editor_core::Formula)>| {
        use crate::flag_and_pivot_mates::named;
        let (doc, q) = named(empty("rv_lanes"), "q", dim, 0.0);
        let (doc, s) = named(doc, "s", Length, 0.8);
        let (doc, t) = named(doc, "t", Angle, 0.4);
        let (doc, base) = prism(doc, &BASE, 1.0);
        let (doc, stood) = copy_of(doc, base);
        let placed = editor_core::Placed::unmated(stand(q.clone()));
        let (doc, _) = fixture::write_bundle(doc, stood, placed.bundle());
        let (doc, body, c1) = block(doc);
        let (doc, c2) = copy_of(doc, body);
        let (doc, c3) = copy_of(doc, body);
        let (doc, c4) = copy_of(doc, body);
        let c = C::of(&doc, base);
        let w = Cells::of(&doc, body);
        let bf = [w.face([0.0; 3], [0.0, 0.0, -1.0]), w.face([0.0; 3], [0.0, -1.0, 0.0]), w.face([0.0; 3], [-1.0, 0.0, 0.0])];
        let up = w.edge([0.0; 3], [0.0, 0.0, 1.0]);
        let sp = |p: Operand, k: usize, by| pose(PoseDef::Spin { pose: p.into(), about: fixture::axis(cell(stood, &c.edges[k])).into(), by });
        let mv = |p: Operand, k: usize| pose(PoseDef::Slide { pose: p.into(), along: RoleRead::through(plane(stood, &c.faces[k]), R::Normal), by: s.clone() });
        let f = |k: usize| plane(stood, &c.faces[k]);
        let b = |k: usize| plane(body, &bf[k]);
        // a flag of a plane turned by t, cut by one stood off by s
        let m1 = fixture::mate(cut(b(0), b(1)), cut(fixture::flip(sp(f(0), 1, t.clone())), mv(f(1), 1)));
        // a frame: that flag cut by a leaning riser
        let m2 = fixture::mate(cut(cut(b(0), b(1)), b(2)), cut(cut(fixture::flip(sp(f(0), 1, t.clone())), mv(f(1), 1)), sp(f(2), 0, ang(0.3))));
        // a pivot of a line that is itself a cut's, by a leaning plane
        let l = RoleRead::through(cut(sp(f(1), 0, ang(0.2)), sp(f(2), 1, t.clone())), R::Line);
        let m3 = fixture::same(pose(PoseDef::Cut { pose: fixture::axis(cell(body, &up)).into(), by: b(0).into() }), pose(PoseDef::Cut { pose: l, by: mv(sp(f(0), 0, ang(0.35)), 0).into() }));
        // a plane cut by that line
        let l = RoleRead::through(cut(sp(f(1), 0, ang(0.2)), sp(f(2), 1, t)), R::Line);
        let m4 = fixture::opposed(pose(PoseDef::Cut { pose: b(0).into(), by: fixture::axis(cell(body, &up)).into() }), pose(PoseDef::Cut { pose: mv(sp(f(0), 0, ang(0.35)), 0).into(), by: l }));
        let doc = written(&doc, c1, vec![m1], vec![(Coord::SLIDE, len(0.3))]).unwrap();
        let doc = written(&doc, c2, vec![m2], vec![]).unwrap();
        let doc = written(&doc, c3, vec![m3], vec![(Coord::SPIN, ang(0.2))]).unwrap();
        let doc = written(&doc, c4, vec![m4], vec![(Coord::SPIN, ang(0.2))]).unwrap();
        crate::flag_and_pivot_mates::Driven::<4> { doc, copies: [c1, c2, c3, c4] }
    };
    made(Angle, &|q| vec![
        (Coord::slide(X::X), len(0.3)), (Coord::slide(X::Y), len(-2.0)), (Coord::slide(X::Z), len(1.1)),
        (Coord::spin(X::X), ang(0.6)), (Coord::spin(X::Z), q.clone()), (Coord::spin(X::Y), q),
    ]).carries_its_tangents();
    println!("tangents ok");
    made(Length, &|q| vec![
        (Coord::slide(X::X), q.clone()), (Coord::slide(X::Y), q),
        (Coord::spin(X::X), ang(0.6)), (Coord::spin(X::Z), ang(0.37)), (Coord::spin(X::Y), ang(-0.8)),
    ]).encloses_its_members();
}

/// What this tree says of the two documents the merge base saved.
#[test]
fn rv_load_old() {
    for name in ["through", "meet"] {
        let Ok(text) = std::fs::read_to_string(format!("/tmp/rv_{name}.pncad")) else { continue };
        match editor_core::persist::load(&text, geom_core::Tol::witness()) {
            Ok(old) => {
                let doc = old;
                for id in doc.placements() {
                    let poses = fixture::solve(&doc, &editor_core::EvalOptions::default(), geom_core::Tol::witness());
                    println!("{name} {id:?}: {:?} {:?}", poses.fault(id).map(|f| f.to_string()), poses.relative_map(id));
                }
            }
            Err(e) => println!("{name}: {e}"),
        }
    }
}

/// A cut whose two planes are of two bodies, each stood its own way.
#[test]
fn rv_cut_across_bodies() {
    use editor_core::TargetAxis as X;
    let (doc, base, stood) = stood_base(empty("rv_across"));
    let (doc, other) = copy_of(doc, base);
    let placed = editor_core::Placed::unmated(vec![(Coord::slide(X::X), len(5.0)), (Coord::spin(X::Z), ang(1.0)), (Coord::spin(X::Y), ang(0.3))]);
    let (doc, _) = fixture::write_bundle(doc, other, placed.bundle());
    let (doc, body, copy) = block(doc);
    let c = C::of(&doc, base);
    let w = Cells::of(&doc, body);
    let b = |n: [f64; 3]| plane(body, &w.face([0.0; 3], n));
    let on = cut(cut(b([0.0, 0.0, -1.0]), b([0.0, -1.0, 0.0])), b([-1.0, 0.0, 0.0]));
    let to = cut(cut(plane(stood, &c.faces[0]), plane(other, &c.faces[1])), plane(other, &c.faces[2]));
    let doc = written(&doc, copy, vec![fixture::mate(on, to)], vec![]).unwrap();
    let (at, st, ot) = (stands(&doc, copy), stands(&doc, stood), stands(&doc, other));
    let corner = at.transform_point(Point3::origin());
    let off = |m: &Affine3<f64>, q: [f64; 3], n: [f64; 3]| (corner - m.transform_point(Point3::origin() + v(q))).dot(m.linear * v(n)).abs();
    let e = [off(&st, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]), off(&ot, [0.0; 3], [0.0, 1.0, 0.0]), off(&ot, [1.0, 1.0, 0.0], [1.0, 0.0, 0.0])];
    println!("{e:?}");
    assert!(e.iter().all(|e| *e < 1e-9));
}

/// Widths over one box of an axis mated on a meeting line, and of a flag, to
/// compare trees; and the tangents of the first.
#[test]
fn rv_box_line() {
    use crate::flag_and_pivot_mates::{Driven, named};
    use editor_core::Dimension::{Angle, Length};
    use editor_core::TargetAxis as X;
    let (doc, q) = named(empty("rv_box"), "q", Length, 0.0);
    let (doc, s) = named(doc, "s", Length, 0.8);
    let (doc, t) = named(doc, "t", Angle, 0.4);
    let (doc, base) = prism(doc, &BASE, 1.0);
    let (doc, stood) = copy_of(doc, base);
    let placed = editor_core::Placed::unmated(vec![
        (Coord::slide(X::X), q.clone()), (Coord::slide(X::Y), q),
        (Coord::spin(X::X), ang(0.6)), (Coord::spin(X::Z), ang(0.37)), (Coord::spin(X::Y), ang(-0.8)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, placed.bundle());
    let (doc, body, c1) = block(doc);
    let (doc, c2) = copy_of(doc, body);
    let (doc, c3) = copy_of(doc, body);
    let c = C::of(&doc, base);
    let w = Cells::of(&doc, body);
    let f = |k: usize| plane(stood, &c.faces[k]);
    let sp = |p: Operand, k: usize, by| pose(PoseDef::Spin { pose: p.into(), about: fixture::axis(cell(stood, &c.edges[k])).into(), by });
    let mv = |p: Operand, k: usize| pose(PoseDef::Slide { pose: p.into(), along: RoleRead::through(f(k), R::Normal), by: s.clone() });
    let edge = fixture::axis(cell(body, &w.edge([0.0; 3], [1.0, 0.0, 0.0])));
    let b = |n: [f64; 3]| plane(body, &w.face([0.0; 3], n));
    let mates = [
        fixture::same(RoleRead::plain(edge.clone()), line_of(sp(f(0), 1, t.clone()), mv(f(1), 1))),
        fixture::same(RoleRead::plain(edge), line_of(mv(sp(f(1), 0, ang(0.2)), 1), sp(f(2), 1, t.clone()))),
        fixture::mate(cut(b([0.0, 0.0, -1.0]), b([0.0, -1.0, 0.0])), cut(sp(f(0), 1, t), mv(f(1), 1))),
    ];
    let mut doc = doc;
    for (m, k) in mates.into_iter().zip([c1, c2, c3]) {
        let placed = editor_core::Placed::of(&doc, vec![m], vec![]);
        doc = written(&doc, k, placed.mates, placed.values).unwrap();
    }
    let driven: Driven<4> = Driven { doc, copies: [c1, c2, c3, c1] };
    let half: f64 = std::env::var("RV_HALF").ok().and_then(|s| s.parse().ok()).unwrap_or(0.01);
    let axes = ["q", "s", "t"].map(|n| (driven.doc.var_named(n).unwrap(), editor_core::BoxAxis::Varying { lo: -half, hi: half }));
    let boxed = editor_core::EvalOptions {
        param_box: Some(std::sync::Arc::new(editor_core::ParamBox::from_axes(std::collections::BTreeMap::from(axes)))),
        ..Default::default()
    };
    use geom_core::test_support::RawEnds as _;
    for h in driven.held(&boxed).iter().take(3) {
        println!("W {:?}", h.iter().map(|b| ((b.hi() - b.lo()) / half * 1e2).round() / 1e2).collect::<Vec<_>>());
    }
    for h in fixture_lane(&driven).iter().take(3) {
        println!("V {h:?}");
    }
}
fn fixture_lane(d: &crate::flag_and_pivot_mates::Driven<4>) -> [[f64; 12]; 4] {
    crate::flag_and_pivot_mates::lane::<4, f64>(&d.doc, d.copies, &Default::default())
}
