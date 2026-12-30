//! Reviewer probe (PR 12287): tips that lie in a floor and run past its rim, judged
//! by volume, by every order, and by the names.
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports, unused_variables)]

use crate::fixture::{self, along_y, ang, axes_at, desc, in_world, insert, len, len2, out, revolve_about, scl};
use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::{
    Bodies, Evaluation, Formula, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, ProgramArcData,
    ProgramStep, ProgramTarget, RecipeNodeId, StableName, VarId,
};
use geom_core::Tol;
use std::collections::BTreeMap;
use std::io::Write;

type P3 = [f64; 3];

struct Ed {
    name: StableName,
    pts: Vec<P3>,
    straight: bool,
    len: f64,
    closed: bool,
    fp: String,
    line: String,
    walls: String,
    key: EntityRef,
}

fn r(x: f64) -> String {
    let s = format!("{:.4}", x);
    if s == "-0.0000" { "0.0000".into() } else { s }
}
fn rp(p: P3) -> String {
    p.iter().map(|x| r(*x)).collect::<Vec<_>>().join(",")
}
/// A direction up to sign.
fn axis_of(a: P3) -> (P3, f64) {
    let big = a.iter().position(|x| x.abs() > 1e-6).unwrap_or(0);
    let s = if a[big] < 0.0 { -1.0 } else { 1.0 };
    (a.map(|x| x * s), s)
}
fn foot(o: P3, a: P3) -> P3 {
    let t: f64 = (0..3).map(|i| o[i] * a[i]).sum();
    [0, 1, 2].map(|i| o[i] - t * a[i])
}
fn wall(body: &topo::Body<f64>, f: topo::FaceKey) -> String {
    let Ok(kind) = topo::readback::face_carrier_kind(body, f) else { return "?".into() };
    let Ok(p) = topo::readback::face_pose(body, f) else { return format!("{kind:?}") };
    let n = geom_brep::OutwardNormal::from_chart(p.axis, p.sense).vec().to_array();
    let o = p.origin.to_array();
    let (a, _) = axis_of(p.axis.to_array());
    match kind {
        geom::SurfaceKind::Plane => {
            let d: f64 = (0..3).map(|i| n[i] * o[i]).sum();
            format!("P({};{})", rp(n), r(d))
        }
        geom::SurfaceKind::Cylinder => format!("C({};{};{:?})", rp(a), rp(foot(o, a)), p.sense),
        k => format!("{k:?}({};{};{:?})", rp(a), rp(o), p.sense),
    }
}

fn edges(ev: &Evaluation<f64>, read: VarId) -> Vec<Ed> {
    let mut v = Vec::new();
    let Some(table) = ev.table(read) else { return v };
    let mut bodies = BTreeMap::new();
    for (name, entry) in table.iter() {
        let es: Vec<EntityRef> = match entry {
            Entry::Unique(e) => vec![*e],
            Entry::Tied(es) => es.iter().copied().collect(),
        };
        for er in es {
            let EntityKey::Edge(e) = er.key else { continue };
            let body = bodies
                .entry(er.body)
                .or_insert_with(|| fixture::in_space(ev.read_body(read, er.body).unwrap().unwrap()));
            let c = body.stored_curve(e).unwrap();
            let (t0, t1) = c.params();
            let pts: Vec<P3> = (0..=64)
                .map(|i| c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 64.0).to_array())
                .collect();
            let l: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
            let straight = matches!(c.carrier(), geom::Curve3::Line(_));
            let line = match topo::readback::edge_pose(body, e) {
                Ok(p) => {
                    let (a, _) = axis_of(p.axis.to_array());
                    let o = p.origin.to_array();
                    if straight {
                        format!("L({};{})", rp(a), rp(foot(o, a)))
                    } else {
                        let rad = dist(o, pts[0]);
                        let circle = matches!(c.carrier(), geom::Curve3::Circle(_));
                        format!("O({};{};{})", rp(a), rp(o), if circle { r(rad) } else { "e".into() })
                    }
                }
                Err(_) => "N".into(),
            };
            let s = topo::readback::edge_sides(body, e).unwrap();
            let (fa, fb) = s.faces(); let fs = [fa, fb];
            let mut ws = fs.map(|f| wall(body, f));
            ws.sort();
            let closed = dist(pts[0], pts[64]) < 1e-7 && l > 1e-3;
            let mut ends = [rp(pts[0]), rp(pts[64])];
            ends.sort();
            let fp = if closed {
                format!("{line}~closed")
            } else {
                format!("{}|{}|{}", ends[0], ends[1], rp(pts[32]))
            };
            v.push(Ed { name: name.clone(), pts, straight, len: l, closed, fp, line, walls: ws.join("&"), key: er });
        }
    }
    v
}
fn dist(p: P3, q: P3) -> f64 {
    (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt()
}
fn seg(p: P3, a: P3, b: P3) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l2: f64 = ab.iter().map(|x| x * x).sum();
    if l2 < 1e-18 {
        return dist(p, a);
    }
    let t = (0..3).map(|k| (p[k] - a[k]) * ab[k]).sum::<f64>() / l2;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]])
}
/// Share of `a` that lies on `b`.
fn on(a: &Ed, b: &Ed) -> f64 {
    let tol = 1e-6 + if b.straight { 0.0 } else { b.len * 1e-3 };
    a.pts[1..64].iter().filter(|p| b.pts.windows(2).any(|w| seg(**p, w[0], w[1]) < tol)).count() as f64
        / 63.0
}
fn same_line(a: &Ed, b: &Ed) -> bool {
    a.line == b.line && a.walls == b.walls
}
fn touch(a: &Ed, b: &Ed) -> bool {
    same_line(a, b) && (on(a, b) > 0.04 || on(b, a) > 0.04)
}
/// The name with each id's digest off, for a compare across two documents.
fn norm(n: &str) -> String {
    let b = n.as_bytes();
    let mut o = String::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b':' && i + 17 <= b.len() && b[i + 1..i + 17].iter().all(u8::is_ascii_hexdigit) {
            i += 17;
            continue;
        }
        o.push(b[i] as char);
        i += 1;
    }
    o
}
fn js(n: &StableName) -> String {
    serde_json::to_string(n).unwrap()
}

fn fv(ev: &Evaluation<f64>, read: VarId) -> Vec<(String, String)> {
    let mut v = Vec::new();
    let Some(table) = ev.table(read) else { return v };
    let mut bodies = BTreeMap::new();
    for (name, entry) in table.iter() {
        let es: Vec<EntityRef> = match entry {
            Entry::Unique(e) => vec![*e],
            Entry::Tied(es) => es.iter().copied().collect(),
        };
        for er in es {
            let body = bodies
                .entry(er.body)
                .or_insert_with(|| fixture::in_space(ev.read_body(read, er.body).unwrap().unwrap()));
            let body = &*body;
            let fp = match er.key {
                EntityKey::Face(f) => {
                    let mut p: Vec<String> = fixture::face_vertices(body, f)
                        .into_iter()
                        .map(|v| rp(fixture::point(body, v).to_array()))
                        .collect();
                    p.sort();
                    format!("F{}:{}", wall(body, f), p.join("|"))
                }
                EntityKey::Vertex(v) => format!("V{}", rp(fixture::point(body, v).to_array())),
                _ => continue,
            };
            v.push((fp, js(name)));
        }
    }
    v
}


struct Rng(u64);
impl Rng {
    fn n(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % m
    }
    fn pick<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.n(of.len())].clone()
    }
    fn f(&mut self) -> f64 {
        self.n(1 << 40) as f64 / (1u64 << 40) as f64
    }
}

/// A part about its own origin, its axis z.
#[derive(Clone, Debug)]
enum Part {
    Ball(f64),
    Rod(f64, f64),
    Pipe(f64, f64, f64),
    Post(f64, f64, f64),
    Tri(f64, f64),
    Cone(f64, f64, f64),
    Ring(f64, f64),
    /// An outline in x and y, so high about the middle.
    Prism(Vec<(f64, f64)>, f64),
    /// A V turned about z: its tip at the radius, so wide at each side, so deep.
    VRing(f64, f64, f64),
}
/// Columns x, y; origin.
#[derive(Clone, Debug)]
struct At {
    o: P3,
    x: P3,
    y: P3,
}
#[derive(Clone, Debug)]
enum T {
    P(Part, At),
    Cut(Box<T>, Box<T>),
    /// The first less the others, as one tool of several solids.
    CutBy(Box<T>, Vec<T>),
    Join(Vec<T>),
    Meet(Vec<T>),
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn holds(t: &T, p: P3) -> bool {
    match t {
        T::Cut(a, b) => holds(a, p) && !holds(b, p),
        T::Join(v) => v.iter().any(|t| holds(t, p)),
        T::CutBy(a, v) => holds(a, p) && !v.iter().any(|t| holds(t, p)),
        T::Meet(v) => v.iter().all(|t| holds(t, p)),
        T::P(s, at) => {
            let d = [p[0] - at.o[0], p[1] - at.o[1], p[2] - at.o[2]];
            let z = cross(at.x, at.y);
            let (x, y, z) = (dot(d, at.x), dot(d, at.y), dot(d, z));
            let q = x.hypot(y);
            match *s {
                Part::Ball(r) => q.hypot(z) < r,
                Part::Rod(r, h) => q < r && z.abs() < h / 2.0,
                Part::Pipe(r, i, h) => q < r && q > i && z.abs() < h / 2.0,
                Part::Post(a, b, h) => x.abs() < a / 2.0 && y.abs() < b / 2.0 && z.abs() < h / 2.0,
                Part::Tri(a, h) => {
                    z.abs() < h / 2.0
                        && [90.0f64, 210.0, 330.0].iter().all(|t| {
                            let (s, c) = t.to_radians().sin_cos();
                            x * c + y * s < a / 2.0
                        })
                }
                Part::Cone(r0, r1, h) => {
                    z.abs() < h / 2.0 && q < r0 + (r1 - r0) * (z / h + 0.5)
                }
                Part::Ring(big, small) => (q - big).hypot(z) < small,
                Part::Prism(ref o, h) => {
                    let mut odd = false;
                    for i in 0..o.len() {
                        let (a, b) = (o[i], o[(i + 1) % o.len()]);
                        if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                            odd = !odd;
                        }
                    }
                    odd && z.abs() < h / 2.0
                }
                Part::VRing(r, w, d) => z < 0.0 && z > -d && (q - r).abs() < w * -z / d,
            }
        }
    }
}
fn part(doc: ProfileDoc, s: &Part, at: &At) -> (ProfileDoc, RecipeNodeId) {
    let z = cross(at.x, at.y);
    let down = |h: f64| [0, 1, 2].map(|i| at.o[i] - z[i] * h / 2.0);
    let ext = |doc: ProfileDoc, p: ProfileProgram<Formula>, h: f64| {
        let (doc, p) = insert(doc, Node::Profile(p));
        let (doc, e) = insert(
            doc,
            Node::Extrude { profile: p.into(), distance: len(h), slide: editor_core::straight() },
        );
        in_world(doc, Operand::from(e), &axes_at(down(h), at.x, at.y))
    };
    let prof = |loops: Vec<LoopProgram<Formula>>| ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    };
    let circle = |r: f64| LoopProgram::circle(0.0, 0.0, r).unwrap();
    // Turned about the sketch's y, which is the part's z.
    let turned = |doc: ProfileDoc, l: LoopProgram<Formula>| {
        let (doc, p) = insert(doc, Node::Profile(prof(vec![l])));
        let (doc, r) = insert(doc, revolve_about(p, (0.0, 0.0), along_y(), ang(std::f64::consts::TAU)));
        let minus = [0, 1, 2].map(|i| -at.y[i]);
        in_world(doc, Operand::output(r, 0), &axes_at(at.o, at.x, z))
    };
    match *s {
        Part::Ball(r) => turned(
            doc,
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, -r])),
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([0.0, r])),
                    b: scl(1.0),
                }),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]),
        ),
        Part::Rod(r, h) => ext(doc, prof(vec![circle(r)]), h),
        Part::Pipe(r, i, h) => ext(doc, prof(vec![circle(r), circle(i)]), h),
        Part::Post(a, b, h) => {
            let (a, b) = (a / 2.0, b / 2.0);
            ext(doc, desc(vec![vec![(-a, -b), (a, -b), (a, b), (-a, b)]]), h)
        }
        Part::Tri(a, h) => {
            let v = [30.0f64, 150.0, 270.0].map(|t| (a * t.to_radians().cos(), a * t.to_radians().sin()));
            ext(doc, desc(vec![v.to_vec()]), h)
        }
        Part::Cone(r0, r1, h) => turned(
            doc,
            LoopProgram::polygon([(0.0, -h / 2.0), (r0, -h / 2.0), (r1, h / 2.0), (0.0, h / 2.0)]).unwrap(),
        ),
        Part::Prism(ref o, h) => ext(doc, desc(vec![o.clone()]), h),
        Part::VRing(r, w, d) => turned(doc, LoopProgram::polygon([(r - w, -d), (r + w, -d), (r, 0.0)]).unwrap()),
        Part::Ring(big, small) => {
            let (doc, t) = insert(
                doc,
                Node::Tube {
                    major_radius: len(big),
                    window: editor_core::TubeWindow::Full,
                    minor_radius: len(small),
                },
            );
            in_world(doc, Operand::from(t), &axes_at(at.o, at.x, at.y))
        }
    }
}
fn build(doc: ProfileDoc, t: &T, perm: &[usize]) -> (ProfileDoc, RecipeNodeId) {
    let mut doc = doc;
    let mut all = |v: &[T], perm: &[usize]| {
        let mut ids: Vec<RecipeNodeId> = Vec::new();
        for t in v {
            let (d, id) = build(doc.clone(), t, &[]);
            doc = d;
            ids.push(id);
        }
        if perm.is_empty() { ids } else { perm.iter().map(|&i| ids[i]).collect() }
    };
    let spelled = |ids: Vec<RecipeNodeId>| Bodies::spelled(ids.into_iter().map(Into::into).collect());
    let node = match t {
        T::P(s, at) => return part(doc, s, at),
        T::Cut(a, b) => {
            let v = all(&[(**a).clone(), (**b).clone()], &[]);
            Node::Subtract { from: v[0].into(), tool: v[1].into() }
        }
        T::CutBy(a, v) => {
            let from = all(&[(**a).clone()], &[])[0];
            Node::Subtract { from: from.into(), tool: spelled(all(v, perm)) }
        }
        T::Join(v) => Node::Union { members: spelled(all(v, perm)) },
        T::Meet(v) => Node::Intersect { members: spelled(all(v, perm)) },
    };
    insert(doc, node)
}

#[derive(Clone, Debug)]
struct Got {
    said: String,
    volume: Option<f64>,
    names: Vec<(String, String)>,
    tied: usize,
    sizes: [usize; 3],
    mesh: String,
}
/// What the tree is, built: its volume and names, or its words, or its panic.
fn got(t: &T, perm: &[usize]) -> Got {
    let none = |said: String| Got { said, volume: None, names: Vec::new(), tied: 0, sizes: [0; 3], mesh: String::new() };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let doc = ProfileDoc::empty_derived("review 12287", Tol::witness());
        let (doc, id) = build(doc, t, perm);
        let _ = topo::test_support::take_cut_ins();
        let ev = fixture::run(&doc, &Default::default());
        println!("CUTS {:?}", topo::test_support::take_cut_ins());
        if let Some(e) = fixture::own_failure(&ev, id) {
            return none(format!("refuses: {:?}", e.kind).chars().take(260).collect());
        }
        let Some(o) = doc.output(id, 0) else { return none("no output".into()) };
        if ev.table(o).is_none() {
            return none(format!("poisoned: {:?}", ev.stands().filter_map(|(n, _)| fixture::own_failure(&ev, n)).map(|e| format!("{:?}", e.kind)).next()).chars().take(260).collect());
        }
        let framed = ev.read_body(o, 0).unwrap().unwrap();
        let v = match framed.holding().finished(Tol::witness()) {
            Err(_) => -1.0,
            Ok(it) => {
                use geom_core::test_support::RawEnds as _;
                match topo::mass_properties(&*it, Tol::witness(), topo::test_support::pinned_resolution(Tol::witness())) {
                    Ok(p) => 0.5 * (p.enclosure.volume.lo() + p.enclosure.volume.hi()),
                    Err(_) => -2.0,
                }
            }
        };
        let mesh = if std::env::var_os("RB_MESH").is_none() { String::new() } else {
            match framed.holding().finished(Tol::witness()) {
                Err(e) => format!("unfinished {e:?}").chars().take(160).collect(),
                Ok(it) => match mesh::tessellate(&*it, 2e-3, Tol::witness()) {
                    Err(e) => format!("MESH refuses {e:?}").chars().take(160).collect(),
                    Ok(m) => match mesh::validate::check_mesh(&m) {
                        Err(e) => format!("MESH BAD {e:?}").chars().take(160).collect(),
                        Ok(()) => "mesh ok".into(),
                    },
                },
            }
        };
        let mut names: Vec<_> = edges(&ev, o).iter().map(|e| (e.fp.clone(), canon(&norm(&js(&e.name))))).collect();
        names.extend(fv(&ev, o).into_iter().map(|(a, b)| (a, canon(&norm(&b)))));
        names.sort();
        let b = framed.body();
        Got {
            said: "builds".into(),
            volume: Some(v),
            tied: ev.table(o).unwrap().iter().filter(|(_, e)| matches!(e, Entry::Tied(_))).count(),
            names,
            sizes: [b.faces().count(), b.edges().count(), b.vertices().count()],
            mesh,
        }
    }));
    r.unwrap_or_else(|e| {
        let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        none(format!("PANIC {}", m.replace('\n', " ").chars().take(260).collect::<String>()))
    })
}
/// The volume by points of the block's box.
fn count(t: &T, r: &Turn) -> f64 {
    let n = [200usize, 150, 75];
    let mut c = 0usize;
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let p = [(i as f64 + 0.37) * 0.04, (j as f64 + 0.61) * 0.04, (k as f64 + 0.53) * 0.04];
                c += usize::from(holds(t, r.on(p)));
            }
        }
    }
    c as f64 * 0.04f64.powi(3)
}
/// The scene's turn, by its axes.
#[derive(Clone, Copy, Debug)]
struct Turn([P3; 3]);
impl Turn {
    fn on(&self, p: P3) -> P3 {
        [0, 1, 2].map(|k| (0..3).map(|i| self.0[i][k] * p[i]).sum())
    }
    fn all(&self, t: &T) -> T {
        let v = |v: &Vec<T>| v.iter().map(|t| self.all(t)).collect();
        match t {
            T::P(s, at) => T::P(s.clone(), At { o: self.on(at.o), x: self.on(at.x), y: self.on(at.y) }),
            T::Cut(a, b) => T::Cut(Box::new(self.all(a)), Box::new(self.all(b))),
            T::CutBy(a, w) => T::CutBy(Box::new(self.all(a)), v(w)),
            T::Join(w) => T::Join(v(w)),
            T::Meet(w) => T::Meet(v(w)),
        }
    }
}
fn turn(axis: P3, by: f64) -> At {
    // z along `axis`, x and y turned about it.
    let l = dot(axis, axis).sqrt();
    let z = axis.map(|a| a / l);
    let h = if z[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let u = cross(h, z);
    let l = dot(u, u).sqrt();
    let u = u.map(|a| a / l);
    let v = cross(z, u);
    let (s, c) = by.to_radians().sin_cos();
    At {
        o: [0.0; 3],
        x: [0, 1, 2].map(|i| c * u[i] + s * v[i]),
        y: [0, 1, 2].map(|i| -s * u[i] + c * v[i]),
    }
}
fn along(at: At, d: f64) -> At {
    let z = cross(at.x, at.y);
    At { o: [0, 1, 2].map(|i| at.o[i] + d * z[i]), ..at }
}
fn by(at: At, d: P3) -> At {
    At { o: [0, 1, 2].map(|i| at.o[i] + d[i]), ..at }
}


const FLAT: At = At { o: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0] };
fn post(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> T {
    let m = |a: (f64, f64)| (a.0 + a.1) / 2.0;
    T::P(Part::Post(x.1 - x.0, y.1 - y.0, z.1 - z.0), At { o: [m(x), m(y), m(z)], ..FLAT })
}
fn cut(a: &T, b: &T) -> T {
    T::Cut(Box::new(a.clone()), Box::new(b.clone()))
}
fn perms(n: usize) -> Vec<Vec<usize>> {
    match n {
        1 => vec![vec![0]],
        2 => vec![vec![0, 1], vec![1, 0]],
        _ => vec![vec![0, 1, 2], vec![0, 2, 1], vec![1, 0, 2], vec![1, 2, 0], vec![2, 0, 1], vec![2, 1, 0]],
    }
}
/// A V whose tip runs along `deg` from +y through `at` at the height `tip`, over
/// `run` of it either way.
fn vee(at: (f64, f64), deg: f64, tip: f64, w: (f64, f64), run: (f64, f64)) -> T {
    let (s, c) = deg.to_radians().sin_cos();
    // The run is the part's −z, its section x across and y up.
    let (ax, dir) = ([c, s, 0.0], [-s, c, 0.0]);
    let m = (run.1 - run.0) / 2.0;
    let o = [at.0 + dir[0] * m, at.1 + dir[1] * m, tip];
    T::P(Part::Prism(vec![(-w.0, -2.0), (w.1, -2.0), (0.0, 0.0)], run.0 + run.1), At { o, x: ax, y: [0.0, 0.0, 1.0] })
}

fn pocket(g: &mut Rng) -> (String, T) {
    let up = (1.0, 4.0);
    match g.n(8) {
        0 | 1 => {
            let (x, y) = (1.0 + g.f() * 1.5, 1.0 + g.f());
            ("square".into(), post((x, 7.0 - g.f()), (y, 5.0 - g.f()), up))
        }
        2 | 3 | 4 => {
            let (x, y, r) = (3.0 + 1.5 * g.f(), 2.6 + 0.8 * g.f(), 1.0 + 0.8 * g.f());
            let seam = g.pick(&[0.0, 90.0, 37.0, 180.0]);
            let at = At { o: [x, y, 2.5], ..turn([0.0, 0.0, 1.0], seam) };
            (format!("round {x:.2} {y:.2} {r:.2} seam {seam}"), T::P(Part::Rod(r, 3.0), at))
        }
        5 => {
            let at = At { o: [3.6, 3.0, 2.5], ..turn([0.0, 0.0, 1.0], 90.0 * g.f()) };
            ("three-sided".into(), T::P(Part::Tri(1.2, 3.0), at))
        }
        6 => {
            let at = At { o: [3.6, 3.0, 2.5], ..turn([0.0, 0.0, 1.0], 90.0 * g.f()) };
            ("ring-shaped".into(), T::P(Part::Pipe(2.0, 0.9, 3.0), at))
        }
        _ => ("open at a side".into(), post((-1.0, 5.0), (1.5, 4.5), up)),
    }
}
fn groove(g: &mut Rng, tip: f64) -> (String, T) {
    let w = (0.4 + g.f(), 0.4 + g.f());
    match g.n(7) {
        0 | 1 => ("V".into(), vee((2.8 + 1.4 * g.f(), 3.0), 0.0, tip, w, (6.0, 6.0))),
        2 | 3 => {
            let d = g.f() * 180.0;
            (format!("V at {d:.1}"), vee((3.0 + g.f(), 2.6 + g.f()), d, tip, w, (12.0, 12.0)))
        }
        4 => ("V that stops within".into(), vee((3.4, 3.0), 20.0 * g.f(), tip, w, (0.2 * g.f(), 9.0))),
        _ => {
            let (r, x, y) = (0.8 + 1.4 * g.f(), 2.6 + 2.0 * g.f(), 2.4 + 1.2 * g.f());
            let at = At { o: [x, y, tip], ..turn([0.0, 0.0, 1.0], 360.0 * g.f()) };
            (format!("V turned r {r:.2} at {x:.2} {y:.2}"), T::P(Part::VRing(r, 0.4 + 0.3 * g.f(), 2.0), at))
        }
    }
}

fn say(w: &mut impl Write, tag: &str, forms: &[(String, T)], r: &Turn) {
    let mut by_body: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    for (form, t) in forms {
        let n = match t { T::Join(v) | T::Meet(v) | T::CutBy(_, v) => v.len(), _ => 1 };
        let want = count(t, r);
        let t = r.all(t);
        let mut first: Option<Got> = None;
        for p in perms(n) {
            println!("AT {tag} | {form} {p:?}");
            let g = got(&t, if n == 1 { &[] } else { &p });
            let vol = match g.volume { Some(v) if (v - want).abs() < 0.06 => "VOL ok", Some(_) => "VOL WRONG", None => "-" };
            let same = match &first {
                Some(f) if g.volume.is_some() => if f.names == g.names { "names same" } else { "names differ" },
                _ => "",
            };
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            g.names.hash(&mut h);
            writeln!(w, "R\t{tag}\t{form}\t{p:?}\t{}\t{vol}\t{:.6}\t{want:.3}\t{same}\ttied {}\t{:?}\t{:016x}", g.said, g.volume.unwrap_or(f64::NAN), g.tied, g.sizes, h.finish()).unwrap();
            if g.tied > 0 {
                let mut at: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
                for (a, n) in &g.names {
                    at.entry(n).or_default().push(a);
                }
                for (n, a) in at.iter().filter(|x| x.1.len() > 1) {
                    writeln!(w, "DN\t{tag}\t{form}\ttied {p:?}\t{a:?}\t{n}").unwrap();
                }
            }
            if same == "names differ" {
                let f = first.as_ref().unwrap();
                for x in g.names.iter().filter(|x| !f.names.contains(x)).take(3) {
                    writeln!(w, "DN\t{tag}\t{form}\t{p:?}\t{}\t{}", x.0, x.1).unwrap();
                    for y in f.names.iter().filter(|y| y.0 == x.0) {
                        writeln!(w, "DO\t{tag}\t{form}\t{p:?}\t{}\t{}", y.0, y.1).unwrap();
                    }
                }
            }
            if first.is_none() && g.volume.is_some() {
                first = Some(g);
            }
        }
    }
    let _ = w.flush();
}

/// Three members by hand: a round pocket or a square one, a straight V, a block that
/// ends at `x` or at `y`.
#[test]
fn rk_three() {
    let Ok(path) = std::env::var("RK_THREE") else { return };
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let flat = Turn([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let (b, big) = (post((0.0, 8.0), (0.0, 6.0), (0.0, 3.0)), post((-9.0, 16.0), (-9.0, 15.0), (-1.0, 5.0)));
    for seam in [0.0, 37.0, 90.0, 180.0, -1.0] {
        let p = if seam < 0.0 { post((1.0, 7.0), (1.0, 5.0), (1.0, 4.0)) } else {
            T::P(Part::Rod(1.5, 3.0), At { o: [3.4, 3.0, 2.5], ..turn([0.0, 0.0, 1.0], seam) })
        };
        for tip in [1.0, 1.4] {
            let v = vee((3.0, 3.0), 0.0, tip, (1.0, 1.0), (6.0, 6.0));
            for (n, q) in [
                ("ends right of the tip", post((-1.0, 3.7), (-1.0, 7.0), (-1.0, 4.0))),
                ("ends beyond the pocket", post((-1.0, 5.2), (-1.0, 7.0), (-1.0, 4.0))),
                ("cuts the tip", post((-1.0, 9.0), (-1.0, 3.3), (-1.0, 4.0))),
                ("over all", post((-1.0, 9.0), (-1.0, 7.0), (-1.0, 4.0))),
            ] {
                let forms = vec![("three".to_string(), T::Meet(vec![cut(&b, &p), cut(&big, &v), q.clone()])),
                    ("two, then the third".to_string(), T::Meet(vec![T::Meet(vec![cut(&b, &p), cut(&big, &v)]), q]))];
                say(&mut w, &format!("seam {seam}|tip {tip}|{n}"), &forms, &flat);
            }
        }
    }
    // Two tips across one floor, their grooves in one member or in two.
    for (n, a, d) in [("beside", (4.2, 3.0), 0.0), ("askew, crossing in the floor", (3.6, 3.0), 50.0), ("askew, crossing at a right angle", (3.6, 3.0), 90.0), ("crossing on the rim", (3.0, 5.0), 40.0)] {
        for seam in [-1.0, 0.0, 90.0] {
            let p = if seam < 0.0 { post((1.0, 7.0), (1.0, 5.0), (1.0, 4.0)) } else {
                T::P(Part::Rod(1.5, 3.0), At { o: [3.6, 3.0, 2.5], ..turn([0.0, 0.0, 1.0], seam) })
            };
            let (u, v) = (vee((3.0, 3.0), 0.0, 1.0, (0.4, 0.4), (6.0, 6.0)), vee(a, d, 1.0, (0.4, 0.4), (9.0, 9.0)));
            let forms = vec![
                ("one member".to_string(), T::Meet(vec![cut(&b, &p), cut(&cut(&big, &u), &v)])),
                ("a member each".to_string(), T::Meet(vec![cut(&b, &p), cut(&big, &u), cut(&big, &v)])),
                ("cut one after another".to_string(), cut(&cut(&cut(&b, &p), &u), &v)),
                ("both in one cut".to_string(), T::CutBy(Box::new(cut(&b, &p)), vec![u.clone(), v.clone()])),
                ("the pocket last".to_string(), cut(&cut(&cut(&b, &u), &v), &p)),
            ];
            say(&mut w, &format!("two tips {n}|seam {seam}"), &forms, &flat);
        }
    }
    writeln!(w, "DONE").unwrap();
}

#[test]
fn rk_fuzz() {
    let Ok(path) = std::env::var("RK_OUT") else { return };
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let eps = Tol::witness().eps();
    for seed in (get("RK_FROM", 0)..get("RK_TO", 10)).step_by(get("RK_STEP", 1)) {
        let mut g = Rng((seed as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..5 {
            g.n(2);
        }
        let near = get("RK_NEAR", 0) == 1;
        let off = if near { g.pick(&[-30.0, -12.0, -5.0, -1.0, 1.0, 5.0, 12.0, 30.0]) } else { 0.0 };
        let lift: f64 = std::env::var("RK_TIP").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let (pn, p) = pocket(&mut g);
        let (vn, v) = groove(&mut g, 1.0 + lift + off * eps);
        let r = if g.n(3) == 0 {
            Turn([[0.6, 0.0, 0.8], [0.48, 0.8, -0.36], [-0.64, 0.6, 0.48]])
        } else {
            Turn([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
        };
        let b = post((0.0, 8.0), (0.0, 6.0), (0.0, 3.0));
        let big = post((-9.0, 16.0), (-9.0, 15.0), (-1.0, 5.0));
        let (bp, bv) = (cut(&b, &p), cut(&big, &v));
        let mut forms = vec![("met".to_string(), T::Meet(vec![bp.clone(), bv.clone()]))];
        match g.n(5) {
            0 => {
                let (n3, q) = match g.n(3) {
                    0 => ("a block", post((-1.0, 3.0 + 2.0 * g.f()), (-1.0, 7.0), (-1.0, 4.0))),
                    1 => ("a block across", post((-1.0, 9.0), (-1.0, 2.5 + 2.0 * g.f()), (-1.0, 4.0))),
                    _ => ("a rod", T::P(Part::Rod(2.9, 9.0), At { o: [3.5, 3.0, 1.0], ..FLAT })),
                };
                forms = vec![(format!("met with {n3}"), T::Meet(vec![bp, bv, q]))];
            }
            1 => {
                let (n2, v2) = groove(&mut g, 1.0 + lift);
                forms = vec![
                    (format!("two grooves, {n2}"), T::Meet(vec![bp.clone(), cut(&bv, &v2)])),
                    (format!("three, a groove each, {n2}"), T::Meet(vec![bp, bv, cut(&big, &v2)])),
                ];
            }
            2 => {
                forms = vec![
                    ("cut, pocket first".into(), cut(&bp, &v)),
                    ("cut, groove first".into(), cut(&cut(&b, &v), &p)),
                    ("one cut".into(), T::CutBy(Box::new(b), vec![p, v])),
                ];
            }
            3 => {
                let q = match g.n(2) {
                    0 => post((2.0, 5.0), (0.5, 1.0 + 2.0 * g.f()), (0.5, 4.0)),
                    _ => T::P(Part::Rod(0.6, 9.0), At { o: [3.4, 1.6 + g.f(), 1.0], ..FLAT }),
                };
                forms = vec![("met, then a cut".into(), cut(&T::Meet(vec![bp.clone(), bv.clone()]), &q)), ("cut by both, met".into(), T::Meet(vec![cut(&bp, &q), bv]))];
            }
            _ => {}
        }
        let tag = format!("{seed}|{pn}|{vn}|{off}|{}", r.0[0][0] != 1.0);
        say(&mut w, &tag, &forms, &r);
    }
    writeln!(w, "DONE").unwrap();
}

/// A name with every list in it sorted: ids off, two lists differ in order alone.
fn canon(s: &str) -> String {
    fn go(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Array(a) => {
                a.iter_mut().for_each(go);
                a.sort_by_key(|x| x.to_string());
            }
            serde_json::Value::Object(o) => o.values_mut().for_each(go),
            _ => {}
        }
    }
    let mut v: serde_json::Value = serde_json::from_str(s).unwrap();
    go(&mut v);
    v.to_string()
}

/// Beside each other: one arc crossed twice where nothing is parted (a rod's
/// top that a groove's tip touches), and the pocket's floor. And one cut by a
/// pocket and a groove, its two tools in both orders, by pocket and by tip.
#[test]
fn rk_sib() {
    let Ok(path) = std::env::var("RK_SIB") else { return };
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let flat = Turn([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let (b, big) = (post((0.0, 8.0), (0.0, 6.0), (0.0, 3.0)), post((-9.0, 16.0), (-9.0, 15.0), (-1.0, 5.0)));
    for seam in [0.0, 37.0, 90.0, -1.0] {
        let rod = |h: f64, z: f64| if seam < 0.0 { post((1.0, 7.0), (1.0, 5.0), (z - h / 2.0, z + h / 2.0)) } else {
            T::P(Part::Rod(1.5, h), At { o: [3.4, 3.0, z], ..turn([0.0, 0.0, 1.0], seam) })
        };
        let up = |tip: f64| vee((3.0, 3.0), 0.0, tip, (1.0, 1.0), (6.0, 6.0));
        let n = "a rod whose top the tip touches";
        let forms = vec![
            ("met".to_string(), T::Meet(vec![rod(1.0, 0.5), cut(&big, &up(1.0))])),
            ("cut".to_string(), cut(&rod(1.0, 0.5), &up(1.0))),
        ];
        say(&mut w, &format!("seam {seam}|{n}"), &forms, &flat);
        for tip in [1.0, 1.4, 0.7] {
            let (p, v) = (rod(3.0, 2.5), up(tip));
            let forms = vec![
                ("met".to_string(), T::Meet(vec![cut(&b, &p), cut(&big, &v)])),
                ("one cut".to_string(), T::CutBy(Box::new(b.clone()), vec![p.clone(), v.clone()])),
                ("cut, pocket first".to_string(), cut(&cut(&b, &p), &v)),
                ("cut, groove first".to_string(), cut(&cut(&b, &v), &p)),
            ];
            say(&mut w, &format!("seam {seam}|tip {tip}"), &forms, &flat);
        }
    }
    // A third member through a crossing, where nothing is parted.
    for seam in [0.0, 37.0, 90.0, -1.0] {
        let rod = if seam < 0.0 { post((1.0, 7.0), (1.0, 5.0), (0.0, 1.0)) } else {
            T::P(Part::Rod(1.5, 1.0), At { o: [3.4, 3.0, 0.5], ..turn([0.0, 0.0, 1.0], seam) })
        };
        for (n, q) in [
            ("ends right of the tip", post((-1.0, 3.7), (-1.0, 7.0), (-1.0, 4.0))),
            ("cuts the tip", post((-1.0, 9.0), (-1.0, 3.3), (-1.0, 4.0))),
        ] {
            let v = vee((3.0, 3.0), 0.0, 1.0, (1.0, 1.0), (6.0, 6.0));
            let forms = vec![("three".to_string(), T::Meet(vec![rod.clone(), cut(&big, &v), q]))];
            say(&mut w, &format!("seam {seam}|a rod whose top the tip touches|{n}"), &forms, &flat);
        }
    }
    writeln!(w, "DONE").unwrap();
}

/// **Two outlines of the floor that touch on an edge the tip crosses**: the
/// groove's member also has a square hole, a corner of it on the floor's rim or
/// on the tip, so that main's step that joins touching outlines meets an edge
/// that a note names.
#[test]
fn rk_touch() {
    let Ok(path) = std::env::var("RK_TOUCH") else { return };
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let flat = Turn([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let (b, big) = (post((0.0, 8.0), (0.0, 6.0), (0.0, 3.0)), post((-9.0, 16.0), (-9.0, 15.0), (-1.0, 5.0)));
    let d = 0.5_f64.sqrt() * 0.8;
    // A square of half-diagonal 0.4 turned by 45 degrees, its middle at `o`.
    let hole = |x: f64, y: f64| T::P(Part::Post(d, d, 9.0), At { o: [x, y, 1.0], ..turn([0.0, 0.0, 1.0], 45.0) });
    for seam in [-1.0, 0.0, 37.0, 90.0] {
        let p = if seam < 0.0 { post((1.0, 7.0), (1.0, 5.0), (1.0, 4.0)) } else {
            T::P(Part::Rod(1.5, 3.0), At { o: [3.4, 3.0, 2.5], ..turn([0.0, 0.0, 1.0], seam) })
        };
        let v = vee((3.0, 3.0), 0.0, 1.0, (0.5, 0.5), (6.0, 6.0));
        let at: Vec<(&str, T)> = if seam < 0.0 {
            vec![
                ("a corner on the rim, right", hole(5.0, 4.6)),
                ("a corner on the rim, left", hole(1.9, 4.6)),
                ("a corner on the rim from outside", hole(5.0, 5.4)),
                ("both sides", hole(5.0, 4.6)),
                ("a corner on the tip", hole(3.4, 3.0)),
            ]
        } else {
            vec![
                ("a corner on the rim, top", hole(3.4, 4.1)),
                ("a corner on the rim, right", hole(4.5, 3.0)),
                ("a corner on the rim from outside", hole(3.4, 4.9)),
                ("a corner on the tip", hole(3.4, 3.0)),
            ]
        };
        for (n, h) in at {
            let mut m = cut(&cut(&big, &v), &h);
            if n == "both sides" { m = cut(&m, &hole(1.9, 4.6)); }
            let forms = vec![
                ("met".to_string(), T::Meet(vec![cut(&b, &p), m])),
                ("one after another".to_string(), cut(&cut(&cut(&b, &p), &h), &v)),
                ("three".to_string(), T::Meet(vec![cut(&b, &p), cut(&big, &v), cut(&big, &h)])),
            ];
            say(&mut w, &format!("seam {seam}|{n}"), &forms, &flat);
        }
    }
    writeln!(w, "DONE").unwrap();
}

// ---- PR 12306: a flat across holes in a ball.

thread_local! { static HALF: std::cell::Cell<f64> = const { std::cell::Cell::new(1.2) }; static NEAR: std::cell::Cell<f64> = const { std::cell::Cell::new(0.012) }; }
fn countb(t: &T) -> f64 {
    let half = HALF.with(std::cell::Cell::get);
    let (n, h) = (90usize, 2.0 * half / 90.0);
    let mut c = 0usize;
    for i in 0..n { for j in 0..n { for k in 0..n {
        let q = |i: usize, o: f64| -half + (i as f64 + o) * h;
        c += usize::from(holds(t, [q(i, 0.37), q(j, 0.61), q(k, 0.53)]));
    } } }
    c as f64 * h.powi(3)
}
fn unit(v: P3) -> P3 {
    let l = dot(v, v).sqrt();
    v.map(|a| a / l)
}
/// The direction at the latitude and longitude about the ball `at`'s axis.
fn toward(at: &At, lat: f64, lon: f64) -> P3 {
    let z = cross(at.x, at.y);
    let ((sl, cl), (so, co)) = (lat.to_radians().sin_cos(), lon.to_radians().sin_cos());
    [0, 1, 2].map(|i| cl * co * at.x[i] + cl * so * at.y[i] + sl * z[i])
}
/// A hole along `d` from `from` out to 1.5, its middle line moved by `off`.
fn hole(g: &mut Rng, d: P3, from: f64, off: (f64, f64)) -> (String, T) {
    let at = turn(d, 180.0 * g.f());
    let h = 1.5 - from;
    let at = along(by(at.clone(), [0, 1, 2].map(|i| off.0 * at.x[i] + off.1 * at.y[i])), from + h / 2.0);
    let r = 0.03 + 0.15 * g.f();
    match g.n(8) {
        0 | 1 => (format!("round {r:.3}"), T::P(Part::Rod(r, h), at)),
        2 => (format!("cone {r:.3}"), T::P(Part::Cone(r, r * (0.5 + 1.4 * g.f()), h), at)),
        3 => (format!("three-sided {r:.3}"), T::P(Part::Tri(r * 1.7, h), at)),
        4 | 5 => {
            let l = 0.2 + 0.5 * g.f();
            (format!("slot {r:.3} {l:.2}"), T::P(Part::Post(l, r, h), at))
        }
        6 => (format!("ring-shaped {r:.3}"), T::P(Part::Pipe(r + 0.08, r, h), at)),
        _ => (format!("square {r:.3}"), T::P(Part::Post(r * 1.5, r * 1.5, h), at)),
    }
}
fn sayb(w: &mut impl Write, tag: &str, forms: &[(&str, &str, T)]) {
    // Solids that are one body share a want and a volume.
    let mut wants: BTreeMap<&str, f64> = BTreeMap::new();
    for (form, body, t) in forms {
        let want = *wants.entry(body).or_insert_with(|| if (matches!(*body, "less" | "two" | "ball") || body.starts_with('+')) { countb(t) } else { f64::NAN });
        let n = match t { T::Join(v) | T::Meet(v) | T::CutBy(_, v) => v.len(), _ => 1 };
        let ps = if n > 3 { vec![(0..n).collect::<Vec<_>>(), (0..n).rev().collect()] } else { perms(n) };
        let mut first: Option<Vec<(String, String)>> = None;
        for p in ps {
            println!("AT {tag} | {form} {p:?}");
            let from = std::time::Instant::now();
            let g = got(t, if n == 1 { &[] } else { &p });
            let vol = match g.volume { Some(v) if (v - want).abs() < NEAR.with(std::cell::Cell::get) => "VOL ok", Some(_) if want.is_nan() => "VOL ?", Some(_) => "VOL WRONG", None => "-" };
            let same = match &first { Some(f) if g.volume.is_some() => if *f == g.names { "same" } else { "differ" }, _ => "" };
            if std::env::var_os("RB_DUMP").is_some() { for (a, n) in g.names.iter().filter(|x| x.0.starts_with('V')) { println!("PT {a}\t{n}"); } }
            println!("TOOK {:.2}", from.elapsed().as_secs_f64());
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            g.names.hash(&mut h);
            writeln!(w, "R\t{tag}\t{form}\t{p:?}\t{}\t{vol}\t{:.7}\t{want:.4}\t{same}\ttied {}\t{:?}\t{}\t{body}\t{:016x}", g.said, g.volume.unwrap_or(f64::NAN), g.tied, g.sizes, g.mesh, h.finish()).unwrap();
            if same == "differ" || (g.tied > 0 && first.is_none()) {
                let f = first.as_ref();
                let mut at: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
                for (a, n) in &g.names { at.entry(n).or_default().push(a); }
                for (n, a) in at.iter().filter(|x| x.1.len() > 1).take(3) { writeln!(w, "DT\t{tag}\t{form}\t{p:?}\t{a:?}\t{n}").unwrap(); }
                if let Some(f) = f {
                    for x in g.names.iter().filter(|x| !f.contains(x)).take(2) {
                        writeln!(w, "DN\t{tag}\t{form}\t{p:?}\t{}\t{}", x.0, x.1).unwrap();
                        for y in f.iter().filter(|y| y.0 == x.0) { writeln!(w, "DO\t{tag}\t{form}\t{p:?}\t{}\t{}", y.0, y.1).unwrap(); }
                    }
                }
            }
            if first.is_none() && g.volume.is_some() { first = Some(g.names); }
        }
    }
    let _ = w.flush();
}

#[test]
fn rb_fuzz() {
    let Ok(path) = std::env::var("RB_OUT") else { return };
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for seed in (get("RB_FROM", 0)..get("RB_TO", 10)).step_by(get("RB_STEP", 1)) {
        let mut g = Rng((seed as u64 + 1201).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..5 { g.n(2); }
        let pole = if g.n(2) == 0 { [0.0, 0.0, 1.0] } else { [g.f() - 0.5, g.f() - 0.5, g.f()] };
        let ball_at = turn(pole, 360.0 * g.f());
        let ball = T::P(Part::Ball(1.0), ball_at.clone());
        let (lat, lon) = (g.pick(&[0.0, 0.0, 20.0, -35.0, 50.0]) + 8.0 * g.f(), 30.0 + 300.0 * g.f());
        let n = toward(&ball_at, lat, lon);
        let near = 0.45 + 0.45 * g.f();
        let half = (1.0f64 - near * near).sqrt().asin().to_degrees();
        let stood = |lo: f64, hi: f64| T::P(Part::Post(4.0, 4.0, hi - lo), along(turn(n, 20.0), (lo + hi) / 2.0));
        let (flat, keep) = (stood(near, 2.0), stood(-2.0, near));
        let k = 1 + g.n(3);
        let mode = g.n(4);
        let (mut names, mut holes) = (Vec::new(), Vec::new());
        for i in 0..k {
            // One meridian for all, or anywhere about the flat.
            let (dl, dm) = match mode {
                0 => (((i as f64) - (k as f64 - 1.0) / 2.0) * half * 0.7, 0.0),
                1 => ((i as f64 * 0.6 - 0.3) * half, 0.05),
                _ => ((1.6 * g.f() - 0.8) * half, (1.6 * g.f() - 0.8) * half),
            };
            let d = toward(&ball_at, lat + dl, lon + dm / (lat + dl).to_radians().cos().max(0.2));
            let from = g.pick(&[-1.5, 0.2, 0.5]);
            let off = if g.n(3) == 0 { (0.1 * g.f(), 0.1 * g.f()) } else { (0.0, 0.0) };
            let (hn, h) = hole(&mut g, d, from, off);
            names.push(hn);
            holes.push(h);
        }
        let drilled = holes.iter().fold(ball.clone(), |b, h| cut(&b, h));
        let mut tools = holes.clone();
        tools.push(flat.clone());
        let last = holes.iter().fold(cut(&ball, &flat), |b, h| cut(&b, h));
        let tag = format!("{seed}|m{mode} lat {lat:.0} near {near:.9} {names:?}");
        sayb(&mut w, &tag, &[
            ("drilled", "ball", drilled.clone()),
            ("drilled, less the flat", "less", cut(&drilled, &flat)),
            ("the flat first", "less", last),
            ("one cut", "less", T::CutBy(Box::new(ball.clone()), tools)),
            ("met", "less", T::Meet(vec![drilled.clone(), keep])),
            ("joined", "with", T::Join(vec![drilled.clone(), flat.clone()])),
            ("the flat less it", "off", cut(&flat, &drilled)),
        ]);
        if g.n(2) == 0 {
            // A second flat: beside it on one meridian, facing it, or anywhere.
            let (a, b) = match g.n(4) {
                0 => (lat + 60.0 + 30.0 * g.f(), lon),
                1 => (-lat, lon + 180.0),
                2 => (lat, lon + 60.0 + 60.0 * g.f()),
                _ => (120.0 * g.f() - 60.0, 360.0 * g.f()),
            };
            let near = 0.45 + 0.45 * g.f();
            let d = turn(toward(&ball_at, a, b), 20.0);
            let second = T::P(Part::Post(4.0, 4.0, 2.0 - near), along(d, (near + 2.0) / 2.0));
            sayb(&mut w, &format!("{tag} and {a:.0} {b:.0} {near:.9}"), &[
                ("two flats, one after another", "two", cut(&cut(&drilled, &flat), &second)),
                ("two flats in one cut", "two", T::CutBy(Box::new(drilled.clone()), vec![flat.clone(), second.clone()])),
                ("joined with two", "both", T::Join(vec![drilled.clone(), flat.clone(), second.clone()])),
            ]);
        }
    }
    writeln!(w, "DONE").unwrap();
}

// ---- PR 12314: a post as wide as the bore that it crosses.

/// `v` turned about the unit `k` by `deg`.
fn spun(v: P3, k: P3, deg: f64) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    let (x, d) = (cross(k, v), dot(k, v) * (1.0 - c));
    [0, 1, 2].map(|i| v[i] * c + x[i] * s + k[i] * d)
}
fn spun_at(at: &At, k: P3, deg: f64) -> At {
    At { o: spun(at.o, k, deg), x: spun(at.x, k, deg), y: spun(at.y, k, deg) }
}

#[test]
fn rc_fuzz() {
    let Ok(path) = std::env::var("RC_OUT") else { return };
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    HALF.with(|h| h.set(1.65));
    NEAR.with(|h| h.set(0.05));
    let eps = Tol::witness().eps();
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for seed in (get("RC_FROM", 0)..get("RC_TO", 10)).step_by(get("RC_STEP", 1)) {
        let mut g = Rng((seed as u64 + 4021).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..5 { g.n(2); }
        let up = [0.0, 0.0, 1.0];
        let rod = |r: f64, z: (f64, f64), at: (f64, f64), seam: f64| {
            T::P(Part::Rod(r, z.1 - z.0), At { o: [at.0, at.1, (z.0 + z.1) / 2.0], ..turn(up, seam) })
        };
        // What is bored, along z; the bore's radius a half.
        let (bn, whole) = match g.n(7) {
            0 => ("disc".to_string(), rod(1.0 + 0.3 * g.f(), (-0.7, 0.7), (0.0, 0.0), 90.0 * g.f())),
            1 => { let t = g.pick(&[0.3, 0.05, 0.01]); (format!("thin pipe {t}"), rod(0.5 + t, (-0.8, 0.8), (0.0, 0.0), 90.0 * g.f())) }
            2 => ("ball".into(), T::P(Part::Ball(1.1), turn(if g.n(2) == 0 { up } else { [1.0, 0.0, 0.3] }, 90.0 * g.f()))),
            3 => { let t = g.pick(&[0.3, 0.02]); (format!("wall {t}"), post((-0.5 - t, 0.5 + t), (-1.0, 1.0), (-0.6, 0.6))) }
            4 => ("cone".into(), T::P(Part::Cone(1.3, 0.9, 1.4), turn(up, 90.0 * g.f()))),
            _ => ("block".into(), post((-1.0, 1.0), (-1.0, 1.0), (-0.8, 0.8))),
        };
        let seam = g.pick(&[0.0, 30.0, 45.0, 90.0, 137.0, 211.3]);
        let low = g.pick(&[-1.5, -1.5, 0.0, -0.3]);
        let (hn, hole) = match g.n(6) {
            0 => ("a cone on it".to_string(), T::Join(vec![rod(0.5, (low, 0.2), (0.0, 0.0), seam), T::P(Part::Cone(0.5, 0.8, 1.3), At { o: [0.0, 0.0, 0.85], ..turn(up, seam) })])),
            1 if bn == "block" => ("two bores".into(), T::Join(vec![rod(0.25, (low, 1.5), (-0.5, 0.25), seam), rod(0.25, (low, 1.5), (0.5, -0.25), seam)])),
            _ => ("bore".into(), rod(0.5, (low, 1.5), (0.0, 0.0), seam)),
        };
        // The post along x between y = ±1/2, turned about y (slanted in its own two
        // sides' planes) and then about z.
        let off = if get("RC_NEAR", 0) == 1 { g.pick(&[-30.0, -5.0, -1.0, 1.0, 5.0, 30.0]) * eps } else { 0.0 };
        let (tall, slant, angle) = (0.2 + 0.6 * g.f(), g.pick(&[0.0, 0.0, 10.0, 35.0]), g.pick(&[0.0, 0.0, 90.0, 30.0, 45.0]) + if g.n(4) == 0 { 7.3 } else { 0.0 });
        let (z, long) = (0.3 * g.f() - 0.15, if g.n(4) == 0 { (-1.5, 0.2) } else { (-1.55, 1.5) });
        let along_x = At { o: [(long.0 + long.1) / 2.0, 0.0, z], x: [0.0, 1.0, 0.0], y: up };
        let l = long.1 - long.0;
        let (pn, part, moved) = match g.n(9) {
            0 => { let c = 0.2 * g.f() + 0.05; ("six-sided", Part::Prism(vec![(-0.5, -c), (0.0, -c - 0.2), (0.5, -c), (0.5, c), (0.0, c + 0.2), (-0.5, c)], l), 0.0) }
            1 => ("round, as wide", Part::Rod(0.5, l), 0.0),
            2 => { let wd = 0.2 + 0.5 * g.f(); ("on one side alone", Part::Post(wd, tall, l), 0.5 - wd / 2.0) }
            3 => ("wedge", Part::Prism(vec![(-0.5, -0.3), (0.5, -0.3), (0.5, 0.25), (-0.5, 0.05)], l), 0.0),
            4 => ("ball", Part::Ball(0.5), 0.0),
            _ => ("post", Part::Post(1.0 + 2.0 * off, tall, l), 0.0),
        };
        let at = At { o: if pn == "ball" { [0.0, 0.0, z] } else { [along_x.o[0], moved, z] }, ..along_x };
        let at = spun_at(&spun_at(&at, [0.0, 1.0, 0.0], if pn == "ball" { 0.0 } else { slant }), up, angle);
        let tool = T::P(part.clone(), at);
        let tag = format!("{seed}|{bn}|{hn} low {low} seam {seam}|{pn} {tall:.2} slant {slant} at {angle} off {off:.0e}");
        let bored = cut(&whole, &hole);
        let q = match g.n(3) {
            0 => post((-0.3, 2.0), (0.2, 2.0), (-0.1, 2.0)),
            1 => post((-0.2, 0.25), (-2.0, 2.0), (-0.4, 0.05)),
            _ => T::P(Part::Rod(0.2, 4.0), At { o: [0.1, 0.45, 0.0], ..turn([0.0, 1.0, 0.2], 11.0) }),
        };
        let mut forms = vec![
            ("bored", "+a", bored.clone()),
            ("tool", "+p", tool.clone()),
            ("bored less it", "+a-p", cut(&bored, &tool)),
            ("it less bored", "+p-a", cut(&tool, &bored)),
            ("joined", "+a+p", T::Join(vec![bored.clone(), tool.clone()])),
            ("met", "+a*p", T::Meet(vec![bored.clone(), tool.clone()])),
            ("one cut", "+a-p", T::CutBy(Box::new(whole.clone()), vec![hole.clone(), tool.clone()])),
            ("the post first", "+a-p", cut(&cut(&whole, &tool), &hole)),
        ];
        match g.n(3) {
            0 => forms.extend([
                ("less it, then a cut", "+a-p-q", cut(&cut(&bored, &tool), &q)),
                ("a cut, then less it", "+a-p-q", cut(&cut(&bored, &q), &tool)),
                ("less both at once", "+a-p-q", T::CutBy(Box::new(bored.clone()), vec![tool.clone(), q.clone()])),
            ]),
            1 => forms.extend([
                ("joined, then a cut", "+a+p-q", cut(&T::Join(vec![bored.clone(), tool.clone()]), &q)),
                ("each cut, then joined", "+a+p-q", T::Join(vec![cut(&bored, &q), cut(&tool, &q)])),
            ]),
            _ => forms.extend([
                ("less bored, then a cut", "+p-a-q", cut(&cut(&tool, &bored), &q)),
                ("a cut, then less bored", "+p-a-q", cut(&cut(&tool, &q), &bored)),
                ("three joined", "+w+h+p", T::Join(vec![whole.clone(), hole.clone(), tool.clone()])),
            ]),
        }
        sayb(&mut w, &tag, &forms);
    }
    writeln!(w, "DONE").unwrap();
}
