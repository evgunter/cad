//! Review probes of PR 11067: random assemblies of lattice solids, the
//! census's records and findings held to a membership oracle, and the ops
//! after it compared with the merge base's loop (`PROBE` 100).
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use crate::common;
use geom_core::{Interval, Point3, RigidMotion, Tol, Vec3};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;
use topo::{
    AtRestPolicy, Body, BooleanOp, Built, Cell, CensusContact, FinishedBody, SweepStrategy,
    ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

type P = [f64; 3];

#[derive(Clone, Debug)]
struct Prim {
    /// 0: along z; 1: local (x,y,z) at world (z,x,y); 2: at world (y,z,x).
    axis: u8,
    ring: Vec<(f64, f64)>,
    z: (f64, f64),
}
impl Prim {
    fn local(&self, p: P) -> P {
        match self.axis {
            0 => p,
            1 => [p[1], p[2], p[0]],
            _ => [p[2], p[0], p[1]],
        }
    }
    fn holds(&self, p: P) -> bool {
        let q = self.local(p);
        if q[2] <= self.z.0 || q[2] >= self.z.1 {
            return false;
        }
        let n = self.ring.len();
        (0..n).all(|i| {
            let (a, b) = (self.ring[i], self.ring[(i + 1) % n]);
            (b.0 - a.0) * (q[1] - a.1) - (b.1 - a.1) * (q[0] - a.0) > 0.0
        })
    }
    fn build<T: AtRestPolicy>(&self) -> Option<T::Finished> {
        let body = common::prism_z::<T>(&self.ring, self.z.0, self.z.1, tol()).body;
        let at = topo::finish(Built::of(body), tol()).ok()?;
        let o = Point3::new(T::zero(), T::zero(), T::zero());
        let m = match self.axis {
            0 => return Some(at),
            1 => RigidMotion::axes_yz(o),
            _ => RigidMotion::axes_zx(o),
        };
        FinishedBody::moved_by(&at, &topo::Isometry::Proper(m), tol()).ok()
    }
}

/// A union of prims less others.
#[derive(Clone, Debug)]
struct Part {
    first: Prim,
    more: Vec<(bool, Prim)>,
}
impl Part {
    fn holds(&self, p: P) -> bool {
        let mut h = self.first.holds(p);
        for (add, q) in &self.more {
            h = if *add {
                h || q.holds(p)
            } else {
                h && !q.holds(p)
            };
        }
        h
    }
    fn build<T: AtRestPolicy + geom_core::Bounds + Mid>(&self) -> Option<T::Finished> {
        let mut at = self.first.build::<T>()?;
        for (add, q) in &self.more {
            let q = q.build::<T>()?;
            let op = if *add {
                BooleanOp::Union
            } else {
                BooleanOp::Subtract
            };
            at = match topo::boolean_op_with(op, &at, &q, SweepStrategy::Realized, tol()).ok()? {
                topo::BooleanResult::Empty => return None,
                topo::BooleanResult::Body(b) => b.body,
            };
        }
        Some(at)
    }
}

const N: u64 = 6;
fn span(r: &mut Rng, max: u64) -> (f64, f64) {
    let a = r.below(N);
    let b = (a + 1 + r.below(max)).min(N);
    (a as f64 / 2.0, b as f64 / 2.0)
}
fn boxed(r: &mut Rng, max: u64) -> Prim {
    let (x, y) = (span(r, max), span(r, max));
    Prim {
        axis: 0,
        ring: vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        z: span(r, max),
    }
}
/// A box, or a triangular prism on lattice corners along any axis.
fn prim(r: &mut Rng, slanted: bool) -> Prim {
    if !slanted || r.below(3) == 0 {
        return boxed(r, 5);
    }
    loop {
        let c = |r: &mut Rng| (r.below(N + 1) as f64 / 2.0, r.below(N + 1) as f64 / 2.0);
        let (a, b, d) = (c(r), c(r), c(r));
        let area = (b.0 - a.0) * (d.1 - a.1) - (b.1 - a.1) * (d.0 - a.0);
        if area.abs() < 0.4 {
            continue;
        }
        let ring = if area > 0.0 {
            vec![a, b, d]
        } else {
            vec![a, d, b]
        };
        return Prim {
            axis: r.below(3) as u8,
            ring,
            z: span(r, 4),
        };
    }
}
fn part(r: &mut Rng, slanted: bool, cuts: bool) -> Part {
    let first = prim(r, slanted);
    let n = r.below(3);
    let more = (0..n)
        .map(|_| {
            let add = !(cuts && r.below(3) == 0);
            (add, if add { prim(r, slanted) } else { boxed(r, 3) })
        })
        .collect();
    Part { first, more }
}

struct Asm<T: AtRestPolicy> {
    body: T::Finished,
    rows: Vec<topo::OwnRow>,
    findings: Vec<ValidationError>,
    arrival: BTreeMap<topo::SolidKey, u32>,
}
fn assemble<T: AtRestPolicy + geom_core::Bounds + Mid>(
    parts: &[&T::Finished],
    old: bool,
) -> Option<Asm<T>> {
    topo::PROBE.store(if old { 100 } else { fault() }, Relaxed);
    let mut a = topo::Assembled::<T>::new();
    for p in parts {
        a.graft_finished(p, None, tol()).ok()?;
    }
    let arrival = a
        .body()
        .solids()
        .map(|(s, _)| (s, a.arrival_of(s).unwrap()))
        .collect();
    let c = topo::finish_assembled(a, tol()).ok()?;
    topo::PROBE.store(fault(), Relaxed);
    Some(Asm {
        body: c.body,
        rows: c.rows,
        findings: c.findings,
        arrival,
    })
}
fn fault() -> u32 {
    std::env::var("CAD_PROBE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

trait Mid: Copy {
    fn mid(self) -> f64;
}
impl Mid for f64 {
    fn mid(self) -> f64 {
        self
    }
}
impl Mid for Interval {
    fn mid(self) -> f64 {
        use geom_core::Bounds;
        let v = self.ends().unwrap();
        (v.lo() + v.hi()) / 2.0
    }
}
fn at<T: Mid + geom_core::Real>(body: &Body<T>, v: topo::VertexKey) -> P {
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let m = |x: T| x.mid();
    let q = |x: f64| {
        if (x * 4.0 - (x * 4.0).round()).abs() < 1e-9 {
            (x * 4.0).round() / 4.0
        } else {
            x
        }
    };
    [q(m(p.x)), q(m(p.y)), q(m(p.z))]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
const E: f64 = 1e-6;
/// 0 out, 1 on the boundary, 2 inside the segment.
fn on_segment(p: P, a: P, b: P) -> u8 {
    let d = sub(b, a);
    let w = sub(p, a);
    let c = cross(d, w);
    if dot(c, c).sqrt() > E {
        return 0;
    }
    let t = dot(w, d) / dot(d, d);
    if t < -E || t > 1.0 + E {
        0
    } else if t < E || t > 1.0 - E {
        1
    } else {
        2
    }
}
/// A cell as its closed point set: 0 out, 1 on its rim, 2 inside it.
enum Shape {
    Point(P),
    Seg(P, P),
    Poly(P, P, Vec<Vec<P>>),
}
impl Shape {
    fn loops(&self) -> &[Vec<P>] {
        match self {
            Self::Poly(_, _, l) => l,
            _ => &[],
        }
    }
    /// The even-odd reading of `p`, a point of the plane, with no rim.
    fn parity(n: P, loops: &[Vec<P>], p: P) -> bool {
        let k = (0..3)
            .max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs()))
            .unwrap();
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let mut inside = false;
        for l in loops {
            for s in 0..l.len() {
                let (a, b) = (l[s], l[(s + 1) % l.len()]);
                if (a[j] > p[j]) != (b[j] > p[j])
                    && p[i] < (b[i] - a[i]) * (p[j] - a[j]) / (b[j] - a[j]) + a[i]
                {
                    inside = !inside;
                }
            }
        }
        inside
    }
    fn of<T: Mid + geom_core::Real>(body: &Body<T>, c: Cell) -> Self {
        match c {
            Cell::Vertex(v) => Self::Point(at(body, v)),
            Cell::Edge(e) => {
                let (a, b) = body.edge_vertices(e).unwrap();
                Self::Seg(at(body, a), at(body, b))
            }
            Cell::Face(f) => {
                let mut loops = Vec::new();
                for (_, l, _) in body.face(f).unwrap().loops() {
                    let topo::LoopBoundary::Cycle { first } = l.boundary else {
                        continue;
                    };
                    loops.push(
                        body.loop_cycle(first)
                            .unwrap()
                            .into_iter()
                            .map(|h| at(body, body.get_half_edge(h).unwrap().start))
                            .collect::<Vec<_>>(),
                    );
                }
                let mut n = [0.0; 3];
                let r = &loops[0];
                for i in 0..r.len() {
                    let c = cross(sub(r[i], r[0]), sub(r[(i + 1) % r.len()], r[0]));
                    n = [n[0] + c[0], n[1] + c[1], n[2] + c[2]];
                }
                Self::Poly(r[0], n, loops)
            }
        }
    }
    fn holds(&self, p: P) -> u8 {
        match self {
            Self::Point(q) => {
                let d = sub(p, *q);
                if dot(d, d) < E * E { 2 } else { 0 }
            }
            Self::Seg(a, b) => on_segment(p, *a, *b),
            Self::Poly(o, n, loops) => {
                if dot(sub(p, *o), *n).abs() > E {
                    return 0;
                }
                for l in loops {
                    for i in 0..l.len() {
                        if on_segment(p, l[i], l[(i + 1) % l.len()]) > 0 {
                            return 1;
                        }
                    }
                }
                if Self::parity(*n, loops, p) { 2 } else { 0 }
            }
        }
    }
}

/// One solid's faces, membership by the parity of a generic ray.
struct Faces(Vec<(P, P, Shape)>);
impl Faces {
    fn of<T: Mid + geom_core::Real>(body: &Body<T>, solid: topo::SolidKey) -> Self {
        Self(
            body.faces_of_solid(solid)
                .unwrap()
                .into_iter()
                .map(|f| {
                    let s = Shape::of(body, Cell::Face(f));
                    let Shape::Poly(o, n, _) = &s else {
                        unreachable!()
                    };
                    (*o, *n, s)
                })
                .collect(),
        )
    }
    fn touches(&self, p: P) -> bool {
        self.0.iter().any(|(_, _, s)| s.holds(p) > 0)
    }
    fn holds(&self, q: P) -> bool {
        let d = [0.317_231, 0.532_117, 0.785_009];
        let mut inside = false;
        for (o, n, s) in &self.0 {
            let k = dot(d, *n);
            if k.abs() < 1e-12 {
                continue;
            }
            let t = dot(sub(*o, q), *n) / k;
            if t > 0.0
                && Shape::parity(
                    *n,
                    s.loops(),
                    [q[0] + t * d[0], q[1] + t * d[1], q[2] + t * d[2]],
                )
            {
                inside = !inside;
            }
        }
        inside
    }
}

struct Oracle {
    dirs: Vec<P>,
    many: Vec<P>,
    pts: Vec<P>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Local {
    Apart,
    Rest,
    Crossing,
}
impl Oracle {
    fn new() -> Self {
        let mut r = Rng(77);
        let dirs = (0..500)
            .map(|_| [r.f(), r.f(), r.f()].map(|x| x * 0.012))
            .collect();
        let many = (0..20000)
            .map(|_| [r.f(), r.f(), r.f()].map(|x| x * 0.012))
            .collect();
        let m = 4 * N / 2;
        let mut pts = Vec::new();
        for i in 0..=m {
            for j in 0..=m {
                for k in 0..=m {
                    pts.push([i as f64 / 4.0, j as f64 / 4.0, k as f64 / 4.0]);
                }
            }
        }
        Self { dirs, many, pts }
    }
    fn local(&self, a: &dyn Fn(P) -> bool, b: &dyn Fn(P) -> bool, p: P) -> Local {
        Self::read(&self.dirs, a, b, p)
    }
    fn closely(&self, a: &dyn Fn(P) -> bool, b: &dyn Fn(P) -> bool, p: P) -> Local {
        Self::read(&self.many, a, b, p)
    }
    fn read(dirs: &[P], a: &dyn Fn(P) -> bool, b: &dyn Fn(P) -> bool, p: P) -> Local {
        let (mut x, mut y) = (false, false);
        for d in dirs {
            let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            let (ia, ib) = (a(q), b(q));
            if ia && ib {
                return Local::Crossing;
            }
            x |= ia;
            y |= ib;
        }
        if x && y { Local::Rest } else { Local::Apart }
    }
}

fn kind(e: &ValidationError) -> String {
    let s = format!("{e:?}");
    let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    match e {
        ValidationError::UnrecordedContact { contact, .. } => {
            let c = format!("{contact:?}");
            let name: String = c.chars().take_while(|c| c.is_alphanumeric()).collect();
            let side = if let CensusContact::EdgeEdgeCross { side, .. } = contact {
                format!("{side:?}")
            } else {
                String::new()
            };
            format!("{head}/{name}{side}")
        }
        ValidationError::CensusUndecidable { reason, .. } => format!("{head}/{reason:?}"),
        _ => head,
    }
}
fn is_between(s: &BTreeMap<topo::SolidKey, u32>, x: topo::SolidKey, y: topo::SolidKey) -> bool {
    s.get(&x) != s.get(&y)
}
fn says_overlap<T: AtRestPolicy>(a: &Asm<T>, f: &ValidationError) -> bool {
    topo::census_interference_solids(&a.body, f).is_some_and(|(x, y)| is_between(&a.arrival, x, y))
}
fn touch_cells(f: &ValidationError) -> Option<[Cell; 2]> {
    topo::census_contact_row(f).map(|r| r.cells)
}

#[derive(Default, Debug)]
struct Tally(BTreeMap<String, (usize, Vec<u64>)>);
impl Tally {
    fn add(&mut self, k: impl Into<String>, seed: u64) {
        let e = self.0.entry(k.into()).or_default();
        e.0 += 1;
        if e.1.len() < 5 && !e.1.contains(&seed) {
            e.1.push(seed);
        }
    }
    fn print(&self) {
        for (k, (n, s)) in &self.0 {
            println!("{n:7}  {k}   e.g. {s:?}");
        }
    }
}

fn env(k: &str, d: u64) -> u64 {
    std::env::var(k)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(d)
}

/// The scene of a seed.
fn scene(seed: u64, slanted: bool, cuts: bool) -> [Part; 2] {
    let mut r = Rng(seed.wrapping_mul(7919) ^ 0x5151);
    [part(&mut r, slanted, cuts), part(&mut r, slanted, cuts)]
}

fn show<T: AtRestPolicy + geom_core::Bounds + Mid>(a: &Asm<T>) {
    let cell = |c: Cell| match Shape::of(&a.body, c) {
        Shape::Point(p) => format!("V{p:?}"),
        Shape::Seg(p, q) => format!("E{p:?}-{q:?}"),
        Shape::Poly(_, _, l) => format!("F{:?}", l),
    };
    for r in &a.rows {
        println!("  ROW {} | {}", cell(r.cells[0]), cell(r.cells[1]));
    }
    for f in &a.findings {
        println!("  FINDING {}", kind(f));
        if let Some([x, y]) = touch_cells(f) {
            println!("       {} | {}", cell(x), cell(y));
        }
    }
}

fn judge<T: AtRestPolicy + geom_core::Bounds + Mid>(
    seed: u64,
    o: &Oracle,
    parts: &[Part; 2],
    new: &Asm<T>,
    old: &Asm<T>,
    t: &mut Tally,
) -> (bool, bool) {
    let (ia, ib) = (|p: P| parts[0].holds(p), |p: P| parts[1].holds(p));
    let locals: Vec<Local> = o.pts.iter().map(|&p| o.local(&ia, &ib, p)).collect();
    let overlap = locals.contains(&Local::Crossing);
    let rests = locals.contains(&Local::Rest);
    let class = match (overlap, rests) {
        (true, true) => "both",
        (true, false) => "overlap only",
        (false, true) => "touch only",
        _ => "apart",
    };
    t.add(format!("0 scene {class}"), seed);
    // The overlap, said.
    let said = new.findings.iter().any(|f| says_overlap(new, f));
    if said != overlap {
        t.add(format!("BAD overlap {overlap} said {said}"), seed);
    }
    let said_old = old.findings.iter().any(|f| says_overlap(old, f));
    if said_old != overlap {
        t.add(format!("BAD(old) overlap {overlap} said {said_old}"), seed);
    }
    // Against the merge base.
    let same =
        format!("{:?}{:?}", new.rows, new.findings) == format!("{:?}{:?}", old.rows, old.findings);
    if class != "both" && !same {
        t.add(format!("DIFF from base, scene {class}"), seed);
    }
    if class == "both" && same {
        t.add("both: same as base", seed);
    }
    if class == "both" && !old.rows.is_empty() {
        t.add("both: base recorded", seed);
    }
    for f in &old.findings {
        if !new.findings.contains(f) {
            let recorded = touch_cells(f).is_some_and(|c| {
                new.rows
                    .iter()
                    .any(|r| r.cells == c || r.cells == [c[1], c[0]])
            });
            if !recorded {
                t.add(
                    format!("LOST finding of base, unrecorded: {}", kind(f)),
                    seed,
                );
            }
        }
    }
    for f in &new.findings {
        if !old.findings.contains(f) {
            t.add(format!("GAINED finding: {}", kind(f)), seed);
        }
    }
    // Each record a rest.
    let records = new.body.records();
    let mut cells: Vec<[Cell; 2]> = Vec::new();
    for r in records.rows() {
        cells.push(r.record.cells());
    }
    let mut seen = Vec::new();
    for c in &cells {
        if seen.contains(c) || seen.contains(&[c[1], c[0]]) {
            t.add("BAD a record twice", seed);
        }
        seen.push(*c);
    }
    if !cells.is_empty() && overlap {
        t.add("both: records something", seed);
    }
    let shapes: Vec<[Shape; 2]> = cells
        .iter()
        .map(|c| c.map(|c| Shape::of(&new.body, c)))
        .collect();
    let faces: BTreeMap<_, Faces> = new
        .arrival
        .keys()
        .map(|&s| (s, Faces::of(&*new.body, s)))
        .collect();
    let from_new = cells.len() - new.rows.len();
    for (k, (c, s)) in cells.iter().zip(&shapes).enumerate() {
        if k < from_new {
            continue;
        }
        let name = format!("{:?}", c)
            .split('(')
            .next()
            .unwrap()
            .trim_start_matches('[')
            .to_owned()
            + "-"
            + format!("{:?}", c[1]).split('(').next().unwrap();
        t.add(format!("1 record {name} in {class}"), seed);
        let mut inner = 0;
        let solid = |c: Cell| topo::census_cell_solid(&*new.body, c).unwrap();
        let (fa, fb) = (&faces[&solid(c[0])], &faces[&solid(c[1])]);
        // The sampled points, and the corners of the two cells with the
        // points halfway between any two of them.
        let mut corners: Vec<P> = Vec::new();
        for s in s {
            match s {
                Shape::Point(p) => corners.push(*p),
                Shape::Seg(p, q) => corners.extend([*p, *q]),
                Shape::Poly(_, _, l) => corners.extend(l.iter().flatten().copied()),
            }
        }
        let mut pts: Vec<P> = o.pts.clone();
        for i in 0..corners.len() {
            for j in 0..=i {
                let (p, q) = (corners[i], corners[j]);
                pts.push([
                    (p[0] + q[0]) / 2.0,
                    (p[1] + q[1]) / 2.0,
                    (p[2] + q[2]) / 2.0,
                ]);
            }
        }
        for p in &pts {
            let (x, y) = (s[0].holds(*p), s[1].holds(*p));
            if x == 2 && y == 2 {
                inner += 1;
                let l = o.closely(&|q| fa.holds(q), &|q| fb.holds(q), *p);
                if l != Local::Rest {
                    t.add(
                        format!("BAD record {name} with {l:?} of its two solids inside both cells"),
                        seed,
                    );
                    println!("seed {seed} {name} {l:?} at {p:?}");
                }
            }
        }
        if inner == 0 {
            t.add(format!("note record {name}: no sample inside both"), seed);
        }
        if new
            .findings
            .iter()
            .any(|f| touch_cells(f).is_some_and(|f| f == *c || f == [c[1], c[0]]))
        {
            t.add(
                format!("TWICE a record {name} whose touch is a finding too, in {class}"),
                seed,
            );
        }
    }
    for r in &old.rows {
        if old.findings.iter().any(|f| touch_cells(f) == Some(r.cells)) {
            t.add(
                format!("(old) a record whose touch is a finding too, in {class}"),
                seed,
            );
        }
    }
    // Each rest said.
    let found: Vec<([Shape; 2], &ValidationError)> = new
        .findings
        .iter()
        .filter_map(|f| touch_cells(f).map(|c| (c.map(|c| Shape::of(&new.body, c)), f)))
        .collect();
    let band = geom_core::Band::linear(tol()).unwrap();
    let flush = T::flush_at_rest(&new.body, &|s| new.arrival.get(&s).copied(), band, tol());
    let flushes: Vec<[Shape; 2]> = flush
        .rows
        .iter()
        .map(|r| r.cells.map(|c| Shape::of(&new.body, c)))
        .collect();
    let both = |s: &[Shape; 2], p: P| s[0].holds(p) > 0 && s[1].holds(p) > 0;
    let mut pts: Vec<P> = o.pts.clone();
    let ends: Vec<[P; 2]> = new
        .body
        .edges()
        .map(|(e, _)| {
            let (a, b) = new.body.edge_vertices(e).unwrap();
            [at(&*new.body, a), at(&*new.body, b)]
        })
        .collect();
    for [a, b] in ends {
        pts.extend([
            a,
            b,
            [
                (a[0] + b[0]) / 2.0,
                (a[1] + b[1]) / 2.0,
                (a[2] + b[2]) / 2.0,
            ],
        ]);
    }
    let mut told = std::collections::BTreeSet::new();
    for (&sa, fa) in &faces {
        for (&sb, fb) in &faces {
            if new.arrival[&sa] >= new.arrival[&sb] {
                continue;
            }
            for &p in &pts {
                if !fa.touches(p) || !fb.touches(p) || shapes.iter().any(|s| both(s, p)) {
                    continue;
                }
                let (ia, ib) = (|q: P| fa.holds(q), |q: P| fb.holds(q));
                if o.local(&ia, &ib, p) != Local::Rest || o.closely(&ia, &ib, p) != Local::Rest {
                    continue;
                }
                let f: Vec<_> = found
                    .iter()
                    .filter(|(s, _)| both(s, p))
                    .map(|(_, f)| kind(f))
                    .collect();
                if !f.is_empty() {
                    told.insert(format!("2 rest in {class} said by findings alone: {f:?}"));
                } else if flushes.iter().any(|s| both(s, p)) {
                    told.insert("2 rest said by a flush row alone".into());
                } else {
                    println!("seed {seed} SILENT at {p:?} in {class}");
                    told.insert(format!("BAD silent rest of two solids in {class}"));
                }
            }
        }
    }
    for k in told {
        t.add(k, seed);
    }
    // Lookers that could not.
    for f in &new.findings {
        if !says_overlap(new, f) && touch_cells(f).is_none() {
            t.add(format!("other finding in {class}: {}", kind(f)), seed);
        }
    }
    (overlap, rests)
}

fn run<T: AtRestPolicy + geom_core::Bounds + Mid>(slanted: bool, cuts: bool) {
    let (from, n) = (env("FROM", 0), env("COUNT", 300));
    let o = Oracle::new();
    let mut t = Tally::default();
    for seed in from..from + n {
        let parts = scene(seed, slanted, cuts);
        let (Some(a), Some(b)) = (parts[0].build::<T>(), parts[1].build::<T>()) else {
            t.add("0 part not built", seed);
            continue;
        };
        let (Some(new), Some(old)) = (
            assemble::<T>(&[&a, &b], false),
            assemble::<T>(&[&a, &b], true),
        ) else {
            t.add("0 not assembled", seed);
            continue;
        };
        judge(seed, &o, &parts, &new, &old, &mut t);
        if env("SHOW", 0) == 1 {
            println!("{parts:?}\nNEW");
            show(&new);
            println!("OLD");
            show(&old);
        }
    }
    t.print();
}

#[test]
#[ignore = "review fuzz"]
fn r11067_boxes_f64() {
    run::<f64>(false, true);
}
#[test]
#[ignore = "review fuzz"]
fn r11067_slanted_f64() {
    run::<f64>(true, true);
}
#[test]
#[ignore = "review fuzz"]
fn r11067_boxes_interval() {
    run::<Interval>(false, true);
}
#[test]
#[ignore = "review fuzz"]
fn r11067_slanted_interval() {
    run::<Interval>(true, true);
}

/// The census at f64 and at Interval, compared.
#[test]
#[ignore = "review fuzz"]
fn r11067_lanes_agree() {
    let (from, n) = (env("FROM", 0), env("COUNT", 300));
    let mut t = Tally::default();
    for slanted in [false, true] {
        for seed in from..from + n {
            let parts = scene(seed, slanted, true);
            let a = (parts[0].build::<f64>(), parts[1].build::<f64>());
            let b = (parts[0].build::<Interval>(), parts[1].build::<Interval>());
            let ((Some(a0), Some(a1)), (Some(b0), Some(b1))) = (a, b) else {
                t.add("not built", seed);
                continue;
            };
            let (Some(x), Some(y)) = (
                assemble::<f64>(&[&a0, &a1], false),
                assemble::<Interval>(&[&b0, &b1], false),
            ) else {
                t.add("not assembled", seed);
                continue;
            };
            let rows = |r: &[topo::OwnRow]| {
                let mut v: Vec<_> = r.iter().map(|r| format!("{:?}", r.cells)).collect();
                v.sort();
                v
            };
            let kinds = |f: &[ValidationError]| {
                let mut v: Vec<_> = f.iter().map(kind).collect();
                v.sort();
                v
            };
            let same = rows(&x.rows) == rows(&y.rows);
            let samef = kinds(&x.findings) == kinds(&y.findings);
            t.add(
                format!("slanted {slanted}: rows same {same}, finding kinds same {samef}"),
                seed,
            );
            if !samef || !same {
                t.add(
                    format!(
                        "slanted {slanted}: f64 {:?} iv {:?}",
                        kinds(&x.findings),
                        kinds(&y.findings)
                    ),
                    seed,
                );
            }
        }
    }
    t.print();
}

fn after(a: &Asm<f64>, seed: u64) -> BTreeMap<&'static str, String> {
    let mut r = Rng(seed ^ 0xABCD);
    let mut out = BTreeMap::new();
    let mut keep = |k, v: Result<String, String>| {
        out.insert(
            k,
            v.unwrap_or_else(|e| format!("REFUSED {}", e.chars().take(170).collect::<String>())),
        );
    };
    let z = |x: f64| x;
    let v = |x: f64, y: f64, w: f64| Vec3::new(z(x), z(y), z(w));
    let sum = |b: &topo::AtRestBody<f64>| {
        format!(
            "{} solids {} records",
            b.solids().count(),
            b.records().len()
        )
    };
    let slide = topo::Isometry::Proper(RigidMotion::axes_yz(Point3::new(z(3.0), z(-2.0), z(0.5))));
    keep(
        "moved",
        a.body
            .moved_by(&slide, tol())
            .map(|b| sum(&b))
            .map_err(|e| format!("{e:?}")),
    );
    let flip = topo::Isometry::Improper(
        topo::Reflection::across(
            Point3::new(z(0.25), z(0.0), z(0.0)),
            v(1.0, 0.0, 0.0),
            tol(),
        )
        .unwrap(),
    );
    keep(
        "mirrored",
        a.body
            .moved_by(&flip, tol())
            .map(|b| sum(&b))
            .map_err(|e| format!("{e:?}")),
    );
    for (name, n) in [
        ("split axis", [1.0, 0.0, 0.0]),
        ("split diagonal", [1.0, 1.0, 0.0]),
        ("split slant", [1.0, -1.0, 2.0]),
    ] {
        let k = r.below(3) as usize;
        let n = [n[k], n[(k + 1) % 3], n[(k + 2) % 3]];
        let q = |r: &mut Rng| r.below(5) as f64 / 2.0 + 0.5;
        let p = Point3::new(z(q(&mut r)), z(q(&mut r)), z(q(&mut r)));
        let plane = common::split_plane(p, v(n[0], n[1], n[2]), tol());
        keep(
            name,
            topo::split(&a.body, &plane, tol())
                .map(|s| {
                    [&s.above, &s.below]
                        .map(|s| s.body().map_or("empty".to_owned(), |b| sum(b)))
                        .join(" / ")
                })
                .map_err(|e| format!("{e:?}")),
        );
    }
    let block = boxed(&mut r, 5).build::<f64>().unwrap();
    for (name, op) in [
        ("subtract", BooleanOp::Subtract),
        ("union", BooleanOp::Union),
        ("intersect", BooleanOp::Intersect),
    ] {
        keep(
            name,
            topo::boolean_op_with(op, &a.body, &block, SweepStrategy::Realized, tol())
                .map(|b| match b {
                    topo::BooleanResult::Empty => "empty".to_owned(),
                    topo::BooleanResult::Body(b) => sum(&b.body),
                })
                .map_err(|e| format!("{e:?}")),
        );
    }
    keep(
        "shell",
        topo::shell(&a.body, z(0.1), tol(), geom_core::WorkAllowance::ONE)
            .map(|s| sum(&s.body))
            .map_err(|e| format!("{e:?}")),
    );
    out
}

/// What each op says after the `⊔`, with and without the PR.
#[test]
#[ignore = "review fuzz"]
fn r11067_ops_after() {
    let (from, n) = (env("FROM", 0), env("COUNT", 150));
    let mut t = Tally::default();
    for slanted in [false, true] {
        for seed in from..from + n {
            let parts = scene(seed, slanted, false);
            let (Some(a), Some(b)) = (parts[0].build::<f64>(), parts[1].build::<f64>()) else {
                continue;
            };
            let (Some(new), Some(old)) = (
                assemble::<f64>(&[&a, &b], false),
                assemble::<f64>(&[&a, &b], true),
            ) else {
                continue;
            };
            if !new.findings.iter().any(|f| says_overlap(&new, f)) || new.rows.is_empty() {
                t.add(format!("{slanted} not both"), seed);
                continue;
            }
            t.add(format!("{slanted} BOTH"), seed);
            let (x, y) = (after(&new, seed), after(&old, seed));
            for (k, now) in &x {
                let was = &y[k];
                let bad = |s: &str| s.starts_with("REFUSED");
                let word = match (bad(was), bad(now)) {
                    (false, false) => "builds both",
                    (true, true) if was == now => "refuses both alike",
                    (true, true) => "refuses both, differently",
                    (true, false) => "NEWLY BUILDS",
                    (false, true) => "NEWLY REFUSES",
                };
                t.add(format!("{slanted} {k}: {word}"), seed);
                if word.contains("NEWLY") || word.contains("differently") {
                    let mask = |s: &str| {
                        let mut out = String::new();
                        let mut digit = false;
                        for c in s.chars() {
                            if c.is_ascii_digit() {
                                if !digit {
                                    out.push('#');
                                }
                                digit = true;
                            } else {
                                digit = false;
                                out.push(c);
                            }
                        }
                        out
                    };
                    t.add(
                        format!("{slanted} {k} {word}: was {} NOW {}", mask(was), mask(now)),
                        seed,
                    );
                }
                if word == "builds both" {
                    let solids = |s: &str| s.split(' ').next().unwrap().to_owned();
                    if solids(was) != solids(now) {
                        t.add(format!("{slanted} {k} OTHER SOLIDS {was} -> {now}"), seed);
                    }
                }
            }
        }
    }
    t.print();
}

/// One scene of [`r11067_ops_after`], said in full.
#[test]
#[ignore = "review probe"]
fn r11067_one_scene_after() {
    let (seed, slanted) = (env("FROM", 241), env("SLANTED", 1) == 1);
    let parts = scene(seed, slanted, false);
    let (a, b) = (
        parts[0].build::<f64>().unwrap(),
        parts[1].build::<f64>().unwrap(),
    );
    println!("{parts:?}");
    for old in [false, true] {
        let asm = assemble::<f64>(&[&a, &b], old).unwrap();
        println!("==== base loop: {old}");
        show(&asm);
        for (k, v) in after(&asm, seed) {
            println!("   {k}: {v}");
        }
        // `after`'s own draws, up to its block.
        let mut r = Rng(seed ^ 0xABCD);
        for _ in 0..12 {
            r.next();
        }
        let block = boxed(&mut r, 5);
        println!("block {block:?}");
        let block = block.build::<f64>().unwrap();
        for op in [BooleanOp::Subtract, BooleanOp::Union] {
            match topo::boolean_op_with(op, &asm.body, &block, SweepStrategy::Realized, tol()) {
                Ok(topo::BooleanResult::Body(b)) => {
                    println!(
                        "  {op:?} builds {} solids, tier 3' with its records: {:?}",
                        b.body.solids().count(),
                        topo::validate_pseudomanifold(&b.body, b.body.records(), tol())
                            .map_err(|e| e.iter().map(kind).collect::<Vec<_>>())
                    );
                }
                Ok(_) => println!("  {op:?} empty"),
                Err(e) => println!("  {op:?} {e:?}\n     says: {e}"),
            }
        }
    }
}

/// A block, and one solid pinched along a line in its top: one part rests
/// on the block, the other is sunk in it, and a bridge joins them past the
/// block's side. `gap` lifts the resting part off the pinched line.
#[test]
#[ignore = "review probe"]
fn r11067_pinched_line() {
    let bx = |x: [f64; 2], y: [f64; 2], z: [f64; 2]| Prim {
        axis: 0,
        ring: vec![(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])],
        z: (z[0], z[1]),
    };
    let block = Part {
        first: bx([0.0, 4.0], [0.0, 4.0], [0.0, 2.0]),
        more: vec![],
    };
    // The part that rests: over the top, or beyond the block's side.
    for (name, high) in [(
        "rests on the top beside the line",
        bx([1.0, 2.0], [1.0, 6.0], [2.0, 3.0]),
    )] {
        let other = Part {
            first: high,
            more: vec![
                (true, bx([2.0, 3.0], [1.0, 6.0], [1.0, 2.0])),
                (true, bx([1.0, 3.0], [5.0, 6.0], [1.0, 3.0])),
            ],
        };
        let (a, b) = (block.build::<f64>().unwrap(), other.build::<f64>().unwrap());
        println!("=== {name}: b is {} solid(s)", b.solids().count());
        for old in [false, true] {
            println!("-- base loop: {old}");
            show(&assemble::<f64>(&[&a, &b], old).unwrap());
        }
    }
    // The part that would rest stands clear of the block's side: the
    // pinched line is the block's own top edge.
    let edge = Part {
        first: bx([4.0, 5.0], [1.0, 6.0], [2.0, 3.0]),
        more: vec![
            (true, bx([3.0, 4.0], [1.0, 6.0], [1.0, 2.0])),
            (true, bx([3.0, 5.0], [5.0, 6.0], [1.0, 3.0])),
        ],
    };
    let (a, b) = (block.build::<f64>().unwrap(), edge.build::<f64>().unwrap());
    println!(
        "=== pinched along the block's own top edge: b is {} solid(s)",
        b.solids().count()
    );
    for old in [false, true] {
        println!("-- base loop: {old}");
        show(&assemble::<f64>(&[&a, &b], old).unwrap());
    }
}
