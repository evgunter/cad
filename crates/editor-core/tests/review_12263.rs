//! Reviewer probe (PR 12263): balls cut in along a meridian, judged by volume,
//! by the points that are in, by both orders, and by the names.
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
fn build(doc: ProfileDoc, t: &T, flip: bool) -> (ProfileDoc, RecipeNodeId) {
    match t {
        T::P(s, at) => part(doc, s, at),
        T::Cut(a, b) => {
            let (doc, a) = build(doc, a, false);
            let (doc, b) = build(doc, b, false);
            insert(doc, Node::Subtract { from: a.into(), tool: b.into() })
        }
        T::CutBy(a, v) => {
            let (mut doc, a) = build(doc, a, false);
            let mut ids: Vec<RecipeNodeId> = Vec::new();
            for t in v {
                let (d, id) = build(doc, t, false);
                doc = d;
                ids.push(id);
            }
            if flip {
                ids.reverse();
            }
            let tool = Bodies::spelled(ids.into_iter().map(Into::into).collect());
            insert(doc, Node::Subtract { from: a.into(), tool })
        }
        T::Join(v) | T::Meet(v) => {
            let mut doc = doc;
            let mut ids: Vec<RecipeNodeId> = Vec::new();
            for t in v {
                let (d, id) = build(doc, t, false);
                doc = d;
                ids.push(id);
            }
            if flip {
                ids.reverse();
            }
            let members = Bodies::spelled(ids.into_iter().map(Into::into).collect());
            insert(doc, if matches!(t, T::Join(_)) { Node::Union { members } } else { Node::Intersect { members } })
        }
    }
}

#[derive(Clone, Debug)]
struct Got {
    said: String,
    volume: Option<f64>,
    names: Vec<(String, String)>,
    tied: usize,
    sizes: [usize; 3],
}
/// What the tree is, built: its volume and names, or its words, or its panic.
fn got(t: &T, flip: bool) -> Got {
    let none = |said: String| Got { said, volume: None, names: Vec::new(), tied: 0, sizes: [0; 3] };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let doc = ProfileDoc::empty_derived("review 12263", Tol::witness());
        let (doc, id) = build(doc, t, flip);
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
        let v = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let it = topo::test_support::finished("it", topo::Body::clone(framed.body()), Tol::witness());
            topo::test_support::pinned_volume("it", &it, Tol::witness()).volume
        }))
        .unwrap_or(-1.0);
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
        }
    }));
    r.unwrap_or_else(|e| {
        let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        none(format!("PANIC {}", m.replace('\n', " ").chars().take(260).collect::<String>()))
    })
}
/// The volume by points, on a shifted lattice.
fn count(t: &T) -> f64 {
    let (n, w) = (170, 5.2);
    let mut c = 0usize;
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let at = |i: usize, s: f64| ((i as f64 + s) / n as f64 - 0.5) * w;
                // Turned off every axis that a part has.
                let p = [at(i, 0.37), at(j, 0.61), at(k, 0.53)];
                let (r, q) = (0.3f64.sin_cos(), 0.71f64.sin_cos());
                let p = [p[0] * r.1 - p[1] * r.0, p[0] * r.0 + p[1] * r.1, p[2]];
                let p = [p[0], p[1] * q.1 - p[2] * q.0, p[1] * q.0 + p[2] * q.1];
                c += usize::from(holds(t, p));
            }
        }
    }
    c as f64 * (w / n as f64).powi(3)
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

const UP: P3 = [0.0, 0.0, 1.0];
/// A holed or studded ball, by number.
fn holed(g: &mut Rng, k: usize) -> (String, T) {
    let up = || turn(UP, 0.0);
    let ball = || T::P(Part::Ball(0.7), up());
    let rod = |r: f64| T::P(Part::Rod(r, 3.0), up());
    let cut = |a, b| T::Cut(Box::new(a), Box::new(b));
    match k {
        0 => ("ball-rod".into(), cut(ball(), rod(0.5))),
        1 => ("ball+rod".into(), T::Join(vec![ball(), rod(0.5)])),
        2 => ("ball&rod".into(), T::Meet(vec![ball(), rod(0.6)])),
        3 => ("ball-cone".into(), cut(ball(), T::P(Part::Cone(0.6, 0.3, 3.0), up()))),
        4 => ("ball+cone".into(), T::Join(vec![ball(), T::P(Part::Cone(0.6, 0.3, 3.0), up())])),
        5 => ("ball+pipe".into(), T::Join(vec![ball(), T::P(Part::Pipe(0.5, 0.25, 3.0), up())])),
        6 => ("ball-pipe".into(), cut(ball(), T::P(Part::Pipe(0.5, 0.25, 3.0), up()))),
        7 => ("ball+pipe-bore".into(), cut(T::Join(vec![ball(), rod(0.5)]), T::P(Part::Rod(0.25, 4.0), up()))),
        8 => ("ball-rod-half".into(), cut(cut(ball(), rod(0.45)), T::P(Part::Post(3.0, 3.0, 1.0), by(up(), [0.0, 0.0, 0.8])))),
        9 => {
            let x = turn([1.0, 0.0, 0.0], 0.0);
            ("ball-rod-rod across".into(), cut(cut(ball(), rod(0.3)), T::P(Part::Rod(0.2, 3.0), x)))
        }
        10 => ("ball-ring".into(), cut(ball(), T::P(Part::Ring(0.7, 0.2), up()))),
        11 => ("ball+ring".into(), T::Join(vec![ball(), T::P(Part::Ring(0.7, 0.2), up())])),
        12 => ("ball-tri".into(), cut(ball(), T::P(Part::Tri(0.5, 3.0), up()))),
        _ => ("ball-stub".into(), cut(ball(), T::P(Part::Rod(0.5, 1.0), by(up(), [0.0, 0.0, 0.7])))),
    }
}
/// A tool whose ends cut the ball's face, by number.
fn tool(g: &mut Rng, k: usize, by_: f64, axis: P3, ends: (f64, f64)) -> (String, T) {
    let (lo, hi) = ends;
    let at = along(turn(axis, by_), (lo + hi) / 2.0);
    let h = hi - lo;
    match k {
        0 => ("post".into(), T::P(Part::Post(1.0, 1.0, h), at)),
        1 => ("post .9x1.2".into(), T::P(Part::Post(0.9, 1.2, h), at)),
        2 => ("rod .55".into(), T::P(Part::Rod(0.55, h), at)),
        3 => ("pipe".into(), T::P(Part::Pipe(0.6, 0.15, h), at)),
        4 => ("tri".into(), T::P(Part::Tri(1.0, h), at)),
        5 => ("cone".into(), T::P(Part::Cone(0.7, 0.5, h), at)),
        6 => (
            "two posts".into(),
            T::Join(vec![T::P(Part::Post(1.0, 1.0, 0.5), along(turn(axis, by_), hi - 0.25)), T::P(Part::Post(1.0, 1.0, 0.5), along(turn(axis, by_), lo + 0.25))]),
        ),
        _ => ("wide post".into(), T::P(Part::Post(1.7, 0.5, h), at)),
    }
}

fn say(w: &mut impl Write, tag: &str, x: &T, p: &T, after: usize) {
    let cut = |a: &T, b: &T| T::Cut(Box::new(a.clone()), Box::new(b.clone()));
    let mut six = vec![
        ("X-P", cut(x, p)),
        ("P-X", cut(p, x)),
        ("X+P", T::Join(vec![x.clone(), p.clone()])),
        ("X&P", T::Meet(vec![x.clone(), p.clone()])),
    ];
    if std::env::var_os("RQ_MULTI").is_some() {
        // Two solids that overlap, as the tool of one cut.
        let slab = T::P(Part::Post(3.0, 3.0, 3.0), turn(UP, 11.0));
        let bar = T::P(Part::Rod(0.3, 2.4), turn([0.2, 1.0, 0.1], 0.0));
        six = vec![
            ("S-{X,P}", T::CutBy(Box::new(slab.clone()), vec![x.clone(), p.clone()])),
            ("P-{X,bar}", T::CutBy(Box::new(p.clone()), vec![x.clone(), bar.clone()])),
            ("X-{P,bar}", T::CutBy(Box::new(x.clone()), vec![p.clone(), bar.clone()])),
            ("X+P+bar", T::Join(vec![x.clone(), p.clone(), bar.clone()])),
        ];
    }
    if after > 0 {
        let up = turn(UP, 17.0);
        let q = match after {
            1 => T::P(Part::Post(0.4, 0.4, 2.0), by(up, [0.45, 0.2, 0.0])),
            2 => T::P(Part::Post(2.0, 2.0, 0.6), by(up, [0.0, 0.0, 0.7])),
            _ => T::P(Part::Rod(0.12, 3.0), by(turn([0.0, 1.0, 0.0], 0.0), [0.1, 0.0, 0.2])),
        };
        let then = |t: &T| if after == 3 { T::Join(vec![t.clone(), q.clone()]) } else { cut(t, &q) };
        six = vec![("X-P,then", then(&six[0].1)), ("P-X,then", then(&six[1].1)), ("X+P,then", then(&six[2].1)), ("X&P,then", then(&six[3].1))];
    }
    let mut vols = BTreeMap::new();
    for (op, t) in &six {
        let want = count(t);
        let flips = if after == 0 && matches!(t, T::Join(_) | T::Meet(_) | T::CutBy(..)) { 2 } else { 1 };
        let gots: Vec<Got> = (0..flips).map(|i| got(t, i == 1)).collect();
        for (i, g) in gots.iter().enumerate() {
            let ok = match g.volume {
                Some(v) => {
                    vols.insert((op.to_string(), i), v);
                    if (v - want).abs() < 0.012 { "VOL ok" } else { "VOL WRONG" }
                }
                None => "-",
            };
            let bare = |s: &Got| s.names.clone();
            let same = if i == 1 && g.volume.is_some() && gots[0].volume.is_some() {
                if g.names == gots[0].names { "names same" } else { "names differ" }
            } else {
                ""
            };
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            g.names.hash(&mut h);
            writeln!(w, "R\t{tag}\t{op}\t{i}\t{}\t{ok}\t{:.7}\t{want:.3}\t{same}\ttied {}\t{:?}\t{:016x}", g.said, g.volume.unwrap_or(f64::NAN), g.tied, g.sizes, h.finish()).unwrap();
            if same == "names differ" {
                let d: Vec<_> = g.names.iter().filter(|x| !gots[0].names.contains(x)).take(2).collect();
                writeln!(w, "D\t{tag}\t{op}\t{d:?}").unwrap();
                for x in g.names.iter().filter(|x| !gots[0].names.contains(x)) {
                    writeln!(w, "DN\t{}\t{}", x.0, x.1).unwrap();
                    for y in gots[0].names.iter().filter(|y| y.0 == x.0) {
                        writeln!(w, "DO\t{}\t{}", y.0, y.1).unwrap();
                    }
                }
            }
        }
    }
    let _ = w.flush();
}

#[test]
fn rq_fuzz() {
    let Ok(path) = std::env::var("RQ_OUT") else { return };
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    if get("RQ_GRID", 0) == 1 {
        // The row's scenes and round about them, each by each.
        let mut i = 0;
        for x in 0..14 {
            for t in 0..8 {
                for a in [0.0, 30.0, 45.0, 73.0] {
                    i += 1;
                    if i % get("RQ_OF", 1) != get("RQ_I", 0) {
                        continue;
                    }
                    let mut g = Rng(1);
                    let (n, xt) = holed(&mut g, x);
                    let (m, tt) = tool(&mut g, t, a, [1.0, 0.0, 0.0], (-0.6, 0.6));
                    println!("AT {n} {m} {a}");
                    say(&mut w, &format!("{n}|{m}|{a}"), &xt, &tt, 0);
                }
            }
        }
        writeln!(w, "DONE").unwrap();
        return;
    }
    for seed in (get("RQ_FROM", 0)..get("RQ_TO", 10)).step_by(get("RQ_STEP", 1)) {
        let mut g = Rng((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..5 {
            g.n(2);
        }
        let k = g.n(14);
        let (n, x) = holed(&mut g, k);
        let k = g.n(8);
        let a = (g.f() * 90.0 * 8.0).round() / 8.0;
        let axis = match g.n(4) {
            0 | 1 => [1.0, 0.0, 0.0],
            2 => [g.f() + 0.2, g.f() - 0.5, g.f() * 0.4],
            _ => [0.6, 0.8, 0.0],
        };
        let lo = -(0.45 + 0.24 * g.f());
        let other = 0.45 + 0.24 * g.f();
        let hi = g.pick(&[-lo, other, 1.0]);
        let (m, t) = tool(&mut g, k, a, axis, (lo, hi));
        let after = if g.n(3) == 0 { 1 + g.n(3) } else { 0 };
        println!("AT {seed} {n} {m} {a} {axis:?} {lo} {hi} after {after}");
        say(&mut w, &format!("{seed}|{n}|{m}|{a}|after {after}"), &x, &t, after);
    }
    writeln!(w, "DONE").unwrap();
}

/// The plugs on a rim, and other scenes each written out.
#[test]
fn rq_extra() {
    let Ok(path) = std::env::var("RQ_EXTRA") else { return };
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let up = || turn(UP, 0.0);
    let ball = || T::P(Part::Ball(0.7), up());
    let rod = |r: f64| T::P(Part::Rod(r, 3.0), up());
    let cut = |a, b| T::Cut(Box::new(a), Box::new(b));
    let rim = 0.24f64.sqrt();
    let plug = |r: f64, lo: f64, hi: f64| T::P(Part::Rod(r, hi - lo), by(up(), [0.0, 0.0, (lo + hi) / 2.0]));
    let post = |a: f64, h: f64| T::P(Part::Post(1.0, 1.0, h), turn([1.0, 0.0, 0.0], a));
    for a in [0.0, 30.0, 45.0] {
        let x = cut(ball(), rod(0.5));
        for (n, p) in [
            ("plug on the rim", T::Join(vec![post(a, 1.2), plug(0.5, rim, 1.5)])),
            ("plug to the rim", T::Join(vec![post(a, 1.2), plug(0.5, 0.0, rim)])),
            ("narrow plug on the rim's level", T::Join(vec![post(a, 1.2), plug(0.3, rim, 1.5)])),
            ("short post, plug on the rim", T::Join(vec![post(a, 0.6), plug(0.5, rim, 1.5)])),
            ("the plug alone", plug(0.5, rim, 1.5)),
            ("a post of half the length, plug on the rim", T::Join(vec![T::P(Part::Post(1.0, 1.0, 0.6), along(turn([1.0, 0.0, 0.0], a), 0.3)), plug(0.5, rim, 1.5)])),
            ("a low post, plug on the rim", T::Join(vec![T::P(Part::Post(0.9, 0.9, 1.0), turn([1.0, 0.0, 0.0], a)), plug(0.5, rim, 1.5)])),
            ("a rod through the bore", rod(0.5)),
            ("post and rod", T::Join(vec![post(a, 1.2), rod(0.5)])),
            ("post, less the rod", cut(post(a, 1.2), rod(0.5))),
        ] {
            println!("AT {n} {a}");
            say(&mut w, &format!("extra {n}|{a}"), &x, &p, 0);
        }
    }
    if std::env::var_os("RQ_PLUGS").is_some() {
        writeln!(w, "DONE").unwrap();
        return;
    }
    // The three, in every order, as one union and as one cut's tools.
    for a in [5.0, 30.0, 45.0] {
        let parts = [("ball", ball()), ("rod", rod(0.5)), ("post", post(a, 1.2))];
        for o in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let v: Vec<T> = o.iter().map(|&i| parts[i].1.clone()).collect();
            let n = o.map(|i| parts[i].0).join(",");
            let slab = T::P(Part::Post(3.2, 3.2, 3.2), turn(UP, 11.0));
            for (op, t) in [("one union", T::Join(v.clone())), ("one cut", T::CutBy(Box::new(slab), v.clone())), ("met", T::Meet(v.clone()))] {
                println!("AT {n} {op} {a}");
                let g = got(&t, false);
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                g.names.hash(&mut h);
                writeln!(w, "R\tthree {n}|{a}\t{op}\t0\t{}\t-\t{:.7}\t{:.3}\t\ttied {}\t{:?}\t{:016x}", g.said, g.volume.unwrap_or(f64::NAN), count(&t), g.tied, g.sizes, h.finish()).unwrap();
            }
        }
    }
    // Touching two rims and beside one, turned a little each time.
    for (i, a) in [1e-7, 1e-5, 1e-3, 0.05, 0.5, 89.5].into_iter().enumerate() {
        println!("AT a little {a}");
        say(&mut w, &format!("turned a little|{a}"), &cut(ball(), rod(0.5)), &post(a, 1.2), 0);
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
