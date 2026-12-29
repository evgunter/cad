//! Reviewer probe (PR 12238): random recipes and edits, judged by geometry.
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports, unused_variables)]

use crate::fixture::{self, along_x, along_y, ang, desc, insert, len, len2, out, revolve_about, run, scl};
use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::{
    Bodies, Coord, Evaluation, Formula, LoopProgram, Node, Operand, Placed, ProfileDoc,
    ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, Resolution, RunCtx,
    StableName, TargetAxis, VarId, resolve,
};
use geom_core::Tol;
use std::collections::BTreeMap;
use std::io::Write;

type P3 = [f64; 3];
struct Rng(u64);
impl Rng {
    fn n(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % m
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.n(of.len())]
    }
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Box(f64, f64, f64),
    Disc(f64, f64),
    Half(f64, f64),
    Ell(f64, f64),
    You(f64, f64),
    Wedge(f64, f64),
    Tee(f64, f64),
    Cone(f64, f64, f64),
    Collar(f64, f64, f64),
    Torus(f64, f64),
}

fn shape_of(doc: ProfileDoc, s: Shape) -> (ProfileDoc, Operand) {
    let ext = |doc: ProfileDoc, p: ProfileProgram<Formula>, h: f64| {
        let (doc, p) = insert(doc, Node::Profile(p));
        let (doc, e) = insert(
            doc,
            Node::Extrude { profile: p.into(), distance: len(h), slide: editor_core::straight() },
        );
        (doc, Operand::from(e))
    };
    let poly = |v: Vec<(f64, f64)>| desc(vec![v]);
    let rev = |doc: ProfileDoc, v: Vec<(f64, f64)>| {
        let (doc, p) = insert(doc, Node::Profile(desc(vec![v])));
        let (doc, r) = insert(
            doc,
            revolve_about(p, (0.0, 0.0), along_x(), ang(2.0 * std::f64::consts::PI)),
        );
        (doc, Operand::output(r, 0))
    };
    match s {
        Shape::Box(x, y, z) => ext(doc, poly(vec![(0.0, 0.0), (x, 0.0), (x, y), (0.0, y)]), z),
        Shape::Disc(r, h) => ext(
            doc,
            ProfileProgram {
                loops: vec![LoopProgram::circle(0.0, 0.0, r).unwrap().into()],
                ids: Vec::new(),
                on: None,
            },
            h,
        ),
        Shape::Half(r, h) => {
            let arc = ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([0.0, r])),
                b: scl(1.0),
            };
            let l = LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, -r])),
                ProgramStep::ArcTo(arc),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]);
            ext(doc, ProfileProgram { loops: vec![l.into()], ids: Vec::new(), on: None }, h)
        }
        Shape::Ell(a, h) => ext(
            doc,
            poly(vec![(0.0, 0.0), (a, 0.0), (a, 1.0), (1.0, 1.0), (1.0, a), (0.0, a)]),
            h,
        ),
        Shape::You(a, h) => ext(
            doc,
            poly(vec![
                (0.0, 0.0), (a, 0.0), (a, 2.0), (a - 1.0, 2.0), (a - 1.0, 1.0), (1.0, 1.0),
                (1.0, 2.0), (0.0, 2.0),
            ]),
            h,
        ),
        Shape::Tee(a, h) => ext(
            doc,
            poly(vec![
                (0.0, 0.0), (a, 0.0), (a, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0), (1.0, 1.0),
                (0.0, 1.0),
            ]),
            h,
        ),
        Shape::Wedge(a, h) => ext(doc, poly(vec![(0.0, 0.0), (a, 0.0), (0.0, a)]), h),
        Shape::Cone(l, r0, r1) => rev(doc, vec![(0.0, 0.0), (l, 0.0), (l, r1), (0.0, r0)]),
        Shape::Collar(l, r0, r1) => rev(doc, vec![(0.0, r0), (l, r0), (l, r1), (0.0, r1)]),
        Shape::Torus(big, small) => {
            let (doc, t) = insert(
                doc,
                Node::Tube {
                    major_radius: len(big),
                    window: editor_core::TubeWindow::Full,
                    minor_radius: len(small),
                },
            );
            (doc, Operand::from(t))
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Mem {
    s: Shape,
    at: P3,
    // about x, about z: turns 1/n; 1 = none
    rx: u64,
    rz: u64,
}

fn placed(doc: ProfileDoc, m: &Mem) -> (ProfileDoc, RecipeNodeId) {
    let (doc, body) = shape_of(doc, m.s);
    let turn = |n: u64| Formula::turn_over(n).expect("a turn");
    let values = vec![
        (Coord::slide(TargetAxis::X), len(m.at[0] + 20.0)),
        (Coord::slide(TargetAxis::Y), len(m.at[1] + 20.0)),
        (Coord::slide(TargetAxis::Z), len(m.at[2] + 20.0)),
        (Coord::Spin(Some(TargetAxis::X)), turn(m.rx)),
        (Coord::Spin(Some(TargetAxis::Z)), turn(m.rz)),
    ];
    let p = Placed::of(&doc, Vec::new(), values);
    insert(doc, Node::place(body, Operand::Var(VarId::WORLD), p.bundle()))
}

#[derive(Clone, Debug)]
enum Op {
    Union(Vec<usize>),
    Cut(usize),
    Meet(usize),
    Fillet(usize),
    Split(usize, f64),
}

#[derive(Clone, Debug)]
struct Recipe {
    mems: Vec<Mem>,
    ops: Vec<Op>,
    // names chosen for the fillets
    picks: Vec<Option<StableName>>,
    flip: bool,
}

/// The document and the operations' outputs.
fn build(r: &mut Recipe, label: &str) -> (ProfileDoc, Vec<VarId>, Vec<RecipeNodeId>) {
    let mut doc = ProfileDoc::empty_derived(label, Tol::witness());
    let mut ids = Vec::new();
    for m in &r.mems {
        let (d, id) = placed(doc, m);
        doc = d;
        ids.push(id);
    }
    let mut cur: Operand = ids[0].into();
    let mut outs = Vec::new();
    let first = r.picks.is_empty();
    for (i, op) in r.ops.clone().iter().enumerate() {
        let mut pick = None;
        let node = match op {
            Op::Union(v) => {
                let mut ms = vec![cur.clone()];
                ms.extend(v.iter().map(|&i| Operand::from(ids[i])));
                if r.flip {
                    ms.reverse();
                }
                Node::Union { members: Bodies::spelled(ms.into_iter().map(Into::into).collect()) }
            }
            Op::Cut(i) => Node::Subtract { from: cur.clone().into(), tool: Operand::from(ids[*i]).into() },
            Op::Meet(i) => Node::Intersect {
                members: Bodies::spelled(vec![cur.clone().into(), ids[*i].into()]),
            },
            Op::Fillet(k) => {
                if first {
                    let ev = run(&doc, &Default::default());
                    let Some(&read) = outs.last() else { continue };
                    let mut es: Vec<_> = edges(&ev, read)
                        .into_iter()
                        .filter(|e| e.straight && e.len > 0.9)
                        .collect();
                    es.sort_by(|a, b| a.fp.cmp(&b.fp));
                    if !es.is_empty() {
                        pick = Some(es[k % es.len()].name.clone());
                    }
                } else {
                    pick = r.picks[i].clone();
                }
                let Some(n) = pick.clone() else {
                    if first {
                        r.picks.push(None);
                    }
                    continue;
                };
                Node::Fillet { radius: len(0.2), selection: Operand::select(cur.clone(), vec![n]) }
            }
            Op::Split(ax, at) => {
                let mut o = [20.0; 3];
                o[*ax] = 20.0 + at;
                let mut n = [0.0; 3];
                n[*ax] = 1.0;
                Node::Split {
                    target: cur.clone().into(),
                    tool: fixture::plane_on(&doc, ids[0], o, n),
                }
            }
        };
        if first {
            r.picks.push(pick);
        }
        let split = matches!(op, Op::Split(..));
        let (d, id) = insert(doc, node);
        doc = d;
        outs.push(out(&doc, id));
        if split {
            if let Some(v) = doc.output(id, 1) {
                outs.push(v);
            }
        }
        cur = Operand::Var(out(&doc, id));
    }
    (doc, outs, ids)
}

/// The placement's slides set to `at`, by value edits alone.
fn slide_to(doc: ProfileDoc, placement: RecipeNodeId, at: P3) -> ProfileDoc {
    use editor_core::{DocEdit, FreeValue, VarDef};
    let held = fixture::bundle(&doc, placement);
    let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
    axes.iter().zip(at).fold(doc, |doc, (&axis, x)| {
        let var = held
            .iter()
            .find_map(|c| c.value().filter(|v| Coord::from(v.coord) == Coord::<Operand>::slide(axis)).map(|v| v.by))
            .expect("a slide");
        assert!(matches!(doc.var(var).map(|v| v.def()), Some(VarDef::Free(_))));
        let edit = DocEdit::SetVarValue { var: var.into(), value: FreeValue::Continuous(x + 20.0) };
        fixture::step(doc, edit).0
    })
}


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

fn recipe(seed: u64) -> (Recipe, Rng) {
    let mut g = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..5 {
        g.n(2);
    }
    if let Ok(dense) = std::env::var("RV_DENSE") {
        return dense_recipe(g, dense == "2");
    }
    let round = seed % 3 == 1; // a third weighted to round shapes
    let root = match g.n(if round { 8 } else { 5 }) {
        0 | 1 => Shape::Box(8.0, 4.0, 2.0),
        2 => Shape::Ell(5.0, 2.0),
        3 => Shape::You(6.0, 3.0),
        4 => Shape::Tee(6.0, 3.0),
        5 => Shape::Disc(3.0, 2.0),
        6 => Shape::Half(3.0, 2.0),
        _ => Shape::Collar(3.0, 1.0, 2.5),
    };
    let mut mems = vec![Mem { s: root, at: [0.0; 3], rx: 1, rz: 1 }];
    let k = 2 + g.n(3);
    for _ in 0..k {
        let a = g.pick(&[1.0, 2.0, 3.0, 4.0]);
        let b = g.pick(&[1.0, 2.0, 3.0]);
        let h = g.pick(&[1.0, 2.0, 3.0, 4.0]);
        let s = match g.n(if round { 15 } else { 9 }) {
            0..=4 => Shape::Box(a, b, h),
            5 => Shape::Ell(a + 1.0, h),
            6 => Shape::You(a + 2.0, h),
            7 => Shape::Wedge(a, h),
            8 => Shape::Tee(a + 2.0, h),
            9 | 10 => Shape::Disc(g.pick(&[0.5, 1.0, 1.5]), h),
            11 => Shape::Half(g.pick(&[1.0, 1.5]), h),
            12 => Shape::Cone(h, 1.5, 0.5),
            13 => Shape::Collar(h, 0.5, 1.5),
            _ => Shape::Torus(2.0, 0.5),
        };
        let at = spot(&mut g);
        let rx = g.pick(&[1, 1, 1, 1, 4, 2]);
        let rz = g.pick(&[1, 1, 1, 4, 2, 8]);
        mems.push(Mem { s, at, rx, rz });
    }
    let mut ops = Vec::new();
    let mut left: Vec<usize> = (1..=k).collect();
    while !left.is_empty() {
        match g.n(6) {
            0 | 1 | 2 => {
                let m = 1 + g.n(left.len());
                ops.push(Op::Union(left.drain(..m).collect()));
            }
            3 | 4 => ops.push(Op::Cut(left.remove(0))),
            _ => {
                let i = left.remove(0);
                ops.push(if g.n(4) == 0 { Op::Meet(i) } else { Op::Cut(i) });
            }
        }
        if g.n(6) == 0 {
            ops.push(Op::Fillet(g.n(1000)));
        }
    }
    if g.n(3) == 0 {
        // A plane that a face of the root lies parallel to.
        let ax = g.n(3);
        ops.push(Op::Split(ax, g.pick(&[0.75, 1.25, 1.75])));
    }
    (Recipe { mems, ops, picks: Vec::new(), flip: false }, g)
}
/// Flush members on a small whole grid: many walls in one plane. `solids` adds
/// round ones on the same grid.
fn dense_recipe(mut g: Rng, solids: bool) -> (Recipe, Rng) {
    let f = |x: usize| x as f64;
    let mut mems = vec![Mem { s: Shape::Box(6.0, 4.0, 2.0), at: [0.0; 3], rx: 1, rz: 1 }];
    let k = 3 + g.n(3);
    for _ in 0..k {
        let s = if solids && g.n(3) == 0 {
            match g.n(4) {
                0 => Shape::Half(1.0, 1.0 + f(g.n(3))),
                1 | 2 => Shape::Disc(1.0, 1.0 + f(g.n(3))),
                _ => Shape::Cone(2.0, 1.0, 0.5),
            }
        } else {
            match g.n(7) {
                0 => Shape::Ell(2.0 + f(g.n(3)), 1.0 + f(g.n(3))),
                1 => Shape::You(3.0 + f(g.n(2)), 1.0 + f(g.n(3))),
                _ => Shape::Box(1.0 + f(g.n(4)), 1.0 + f(g.n(3)), 1.0 + f(g.n(3))),
            }
        };
        mems.push(Mem { s, at: spot(&mut g), rx: 1, rz: 1 });
    }
    let mut ops = Vec::new();
    let mut i = 1;
    if g.n(2) == 0 {
        // Two or three members in one union first, then cuts.
        let m = 1 + g.n(k.min(4));
        ops.push(Op::Union((1..=m).collect()));
        i = m + 1;
    }
    while i <= k {
        ops.push(if g.n(5) == 0 { Op::Union(vec![i]) } else { Op::Cut(i) });
        i += 1;
    }
    if g.n(6) == 0 {
        ops.push(Op::Split(g.n(3), g.pick(&[0.75, 1.25, 1.75])));
    }
    (Recipe { mems, ops, picks: Vec::new(), flip: false }, g)
}
fn spot(g: &mut Rng) -> P3 {
    if std::env::var("RV_DENSE").is_ok() {
        return [g.n(8) as f64 - 1.0, g.n(6) as f64 - 1.0, g.n(4) as f64 - 1.0];
    }
    let half = [0.0, 0.5];
    [
        g.n(9) as f64 - 1.0 + g.pick(&half),
        g.n(6) as f64 - 1.0 + g.pick(&half),
        g.n(4) as f64 - 1.0 + g.pick(&half),
    ]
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

fn one(seed: u64, w: &mut impl Write, edits: usize, full: bool) {
    let (mut rc, mut g) = recipe(seed);
    let label = format!("rv{seed}");
    let (doc0, outs, ids) = build(&mut rc, &label);
    let ev0 = run(&doc0, &Default::default());
    if ev0.table(*outs.last().unwrap_or(&VarId::WORLD)).is_none() {
        writeln!(w, "BASEFAIL\t{seed}").unwrap();
    }
    let dump = |w: &mut dyn Write, k: usize, ev: &Evaluation<f64>| {
        for (i, &o) in outs.iter().enumerate() {
            let es = edges(ev, o);
            for e in &es {
                let sib = es.iter().filter(|x| x.key != e.key && x.key.body == e.key.body && same_line(x, e)).count();
                writeln!(w, "E\t{seed}\t{k}\t{i}\t{}\t{}\t{sib}\t{}\t{}\t{}", e.fp, e.closed, e.line, e.walls, js(&e.name)).unwrap();
            }
            if full {
                for (fp, n) in fv(ev, o) {
                    writeln!(w, "N\t{seed}\t{k}\t{i}\t{fp}\t{n}").unwrap();
                }
            }
        }
    };
    dump(w, 0, &ev0);
    // The members turned round.
    let mut fl = rc.clone();
    fl.flip = !rc.ops.iter().any(|o| matches!(o, Op::Fillet(_)));
    let (dfl, ofl, _) = build(&mut fl, &label);
    let efl = run(&dfl, &Default::default());
    for (i, (&a, &b)) in outs.iter().zip(&ofl).enumerate() {
        if ev0.table(a).is_none() != efl.table(b).is_none() {
            writeln!(w, "FLIPFAIL\t{seed}\t{i}").unwrap();
            continue;
        }
        let set = |ev: &Evaluation<f64>, o| {
            let mut v: Vec<(String, String)> =
                edges(ev, o).iter().map(|e| (e.fp.clone(), norm(&js(&e.name)))).collect();
            v.extend(fv(ev, o).into_iter().map(|(a, b)| (a, norm(&b))));
            v.sort();
            v
        };
        let (x, y) = (set(&ev0, a), set(&efl, b));
        let d = x.iter().filter(|p| !y.contains(p)).collect::<Vec<_>>();
        writeln!(w, "FLIP\t{seed}\t{i}\t{}\t{}\t{:?}", x.len(), d.len(), d.first()).unwrap();
    }
    if seed % 8 == 0 {
        let text = editor_core::save(&doc0, Tol::witness()).expect("saves");
        let back = editor_core::load(&text, Tol::witness()).expect("loads");
        let evb = run(&back, &Default::default());
        let same = outs.iter().all(|&o| {
            let f = |ev: &Evaluation<f64>| {
                edges(ev, o).iter().map(|e| (e.fp.clone(), js(&e.name))).collect::<Vec<_>>()
            };
            f(&ev0) == f(&evb)
        });
        writeln!(w, "SAVED\t{seed}\t{same}").unwrap();
    }
    let mut prev = (doc0, ev0);
    for k in 1..=edits {
        let m = 1 + g.n(rc.mems.len() - 1);
        let old = rc.mems[m];
        // Near half of the time: a slide by a half to two.
        if g.n(2) == 0 {
            let ax = g.n(3);
            rc.mems[m].at[ax] += g.pick(&[-2.0, -1.0, -0.5, 0.5, 1.0, 2.0]);
        } else {
            rc.mems[m].at = spot(&mut g);
        }
        let doc1 = slide_to(prev.0.clone(), ids[m], rc.mems[m].at);
        if std::env::var_os("RV_PRINT").is_some() {
            let show = |x: &Mem| format!("{:?} @ {} {} {}", x.s, x.at[0], x.at[1], x.at[2]);
            println!("STEP {k} mover {m} from {:?} | {} | {:?}", old.at, rc.mems.iter().map(show).collect::<Vec<_>>().join("; "), rc.ops);
        }
        let ev1 = run(&doc1, &Default::default());
        if full {
            dump(w, k, &ev1);
        }
        let next = (doc1, ev1);
        for (dir, a, b) in [('>', &prev, &next), ('<', &next, &prev)] {
            let ctx = RunCtx { doc: &b.0, eval: &b.1 };
            for (i, &o) in outs.iter().enumerate() {
                if b.1.table(o).is_none() || a.1.table(o).is_none() {
                    continue;
                }
                let (e0, e1) = (edges(&a.1, o), edges(&b.1, o));
                for e in &e0 {
                    let tied = e0.iter().filter(|x| x.name == e.name).count();
                    if tied > 1 {
                        writeln!(w, "T\t{seed}\t{k}{dir}\t{i}\t{}\tTIED", e.fp).unwrap();
                        continue;
                    }
                    let parts: Vec<&Ed> = e1.iter().filter(|x| touch(e, x)).collect();
                    let line = e1.iter().filter(|x| same_line(e, x)).count();
                    let whole = parts.len() == 1 && parts[0].fp == e.fp;
                    let (class, more) = match resolve(ctx, o, &e.name) {
                        Err(x) => ("ERR".to_string(), format!("{x:?}")),
                        Ok(Resolution::Indeterminate(_)) => ("IND".into(), String::new()),
                        Ok(Resolution::Resolved(at)) => {
                            let Some(hit) = e1.iter().find(|x| x.key.key == at.entity.key) else {
                                writeln!(w, "T\t{seed}\t{k}{dir}\t{i}\t{}\tODD\t{line}\t{:?} in {:?}\t{}", e.fp, at, b.0.output(at.node, 0), js(&e.name)).unwrap();
                                continue;
                            };
                            let isin = parts.iter().any(|p| p.key == hit.key);
                            let c = match (isin, parts.len()) {
                                (true, 1) if whole => "OK=",
                                (true, 1) => "OK~",
                                (true, _) => "PART",
                                (false, 0) => "AWAY",
                                (false, _) => "ELSE",
                            };
                            (c.into(), hit.fp.clone())
                        }
                        Ok(Resolution::Failed(f)) => {
                            let miss = parts.iter().filter(|p| !f.offers.contains(&p.name)).count();
                            let c = match parts.len() {
                                0 => "GONE".into(),
                                1 if whole => format!("NEED={}", if line > 1 { "L" } else { "" }),
                                1 => format!("NEED~{}", if line > 1 { "L" } else { "" }),
                                _ => format!("REF"),
                            };
                            (c, format!("offers {} miss {miss} of {}", f.offers.len(), parts.len()))
                        }
                    };
                    writeln!(w, "T\t{seed}\t{k}{dir}\t{i}\t{}\t{class}\t{line}\t{more}\t{}", e.fp, js(&e.name)).unwrap();
                }
            }
        }
        prev = next;
    }
}

#[test]
fn rv_fuzz() {
    let Ok(path) = std::env::var("RV_OUT") else { return };
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, to, step) = (get("RV_FROM", 0), get("RV_TO", 10), get("RV_STEP", 1));
    let edits = get("RV_EDITS", 4) as usize;
    let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut s = from;
    let (mut ok, mut bad) = (0, 0);
    while s < to {
        let mut buf: Vec<u8> = Vec::new();
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            one(s, &mut buf, edits, get("RV_FULL", 1) == 1);
        }));
        w.write_all(&buf).unwrap();
        match done {
            Ok(()) => ok += 1,
            Err(e) => {
                bad += 1;
                let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                writeln!(w, "PANIC\t{s}\t{}", m.replace('\n', " ").chars().take(300).collect::<String>()).unwrap();
            }
        }
        s += step;
    }
    writeln!(w, "DONE\t{ok}\t{bad}").unwrap();
    println!("ok {ok} bad {bad}");
}

/// One recipe, one mover, its places: the edges that `keep` takes, and where each
/// name of the first place goes.
fn walk(what: &str, mems: Vec<Mem>, ops: Vec<Op>, mover: usize, places: &[P3], keep: &dyn Fn(&Ed) -> bool) {
    println!("=== {what}");
    for flip in [false, true] {
        let mut rc = Recipe { mems: mems.clone(), ops: ops.clone(), picks: Vec::new(), flip };
        let (doc0, outs, ids) = build(&mut rc, "rvcase");
        let o = *outs.last().unwrap();
        let docs: Vec<_> = places
            .iter()
            .map(|&at| {
                let d = slide_to(doc0.clone(), ids[mover], at);
                let ev = run(&d, &Default::default());
                (d, ev)
            })
            .collect();
        for (i, (d, ev)) in docs.iter().enumerate() {
            let es = edges(ev, o);
            println!("-- flip {flip} place {:?}: {} edges{}", places[i], es.len(),
                if ev.table(o).is_none() { " (no value)" } else { "" });
            for e in es.iter().filter(|e| keep(e)) {
                println!("   {} closed {} {}", e.fp, e.closed, norm(&js(&e.name)));
                for (j, (d1, ev1)) in docs.iter().enumerate() {
                    if i == j || ev1.table(o).is_none() {
                        continue;
                    }
                    let e1 = edges(ev1, o);
                    let said = match resolve(RunCtx { doc: d1, eval: ev1 }, o, &e.name) {
                        Ok(Resolution::Resolved(at)) => e1
                            .iter()
                            .find(|x| x.key.key == at.entity.key)
                            .map(|x| format!("-> {}", x.fp))
                            .unwrap_or("?".into()),
                        Ok(Resolution::Failed(f)) => format!(
                            "refuses, offers {:?}",
                            f.offers.iter().map(|n| e1.iter().find(|x| &x.name == n).map(|x| x.fp.clone()).unwrap_or_else(|| format!("NOT AN EDGE HERE {:?} {}", n.kind, norm(&js(n))))).collect::<Vec<_>>()
                        ),
                        x => format!("{x:?}"),
                    };
                    println!("       at {:?}: {said}", places[j]);
                }
            }
        }
    }
}

fn m(s: Shape, at: P3, rx: u64, rz: u64) -> Mem {
    Mem { s, at, rx, rz }
}

#[test]
fn rv_cases() {
    if std::env::var("RV_CASES").is_err() {
        return;
    }
    let plate = m(Shape::Box(12.0, 6.0, 1.0), [0.0; 3], 1, 1);
    let round = |e: &Ed| !e.straight;
    let ring = m(Shape::Torus(2.0, 0.5), [5.0, 3.0, 0.5], 4, 1);
    // The ring stood through the plate: two holes in its top between one pair of walls.
    walk("a ring cut out of a plate", vec![plate, ring], vec![Op::Cut(1)], 1,
        &[[5.0, 3.0, 0.5], [6.0, 3.0, 0.5], [0.5, 3.0, 0.5], [2.0, 3.0, 0.5]], &round);
    walk("a ring joined to a plate", vec![plate, ring], vec![Op::Union(vec![1])], 1,
        &[[5.0, 3.0, 0.5], [6.0, 3.0, 0.5], [0.0, 3.0, 0.5]], &round);
    // A rod lying in the top of a plate: two straight seams between one pair of walls.
    let rod = m(Shape::Disc(0.75, 14.0), [6.0, 7.0, 1.0], 4, 1);
    let post = m(Shape::Box(1.0, 1.0, 2.0), [2.0, 2.0, 0.5], 1, 1);
    walk("a rod cut in a plate's top, and a post across one of its edges",
        vec![plate, rod, post], vec![Op::Cut(1), Op::Union(vec![2])], 2,
        &[[2.0, 2.0, 0.5], [4.75, 2.0, 0.5], [6.25, 2.0, 0.5]],
        &|e: &Ed| e.straight && e.walls.contains("C("));
    walk("the rod and the post in one union",
        vec![plate, rod, post], vec![Op::Union(vec![1, 2])], 2,
        &[[2.0, 2.0, 0.5], [4.75, 2.0, 0.5], [6.25, 2.0, 0.5]],
        &|e: &Ed| e.straight && e.walls.contains("C("));
    // A disc's rim, a flush disc of the same size on it, and a block across the rim.
    let disc = m(Shape::Disc(3.0, 1.0), [0.0; 3], 1, 1);
    let half = m(Shape::Half(3.0, 1.0), [0.0; 3], 1, 1);
    let block = m(Shape::Box(1.0, 1.0, 3.0), [-0.5, -0.5, -1.0], 1, 1);
    walk("a disc and a flush half disc, a slot across the rim",
        vec![disc, half, block], vec![Op::Union(vec![1]), Op::Cut(2)], 2,
        &[[-0.5, -0.5, -1.0], [2.5, -0.5, -1.0], [-3.5, -0.5, -1.0], [-0.5, 2.5, -1.0]], &round);
    walk("a disc and a flush half disc with the block, one union",
        vec![disc, half, block], vec![Op::Union(vec![1, 2])], 2,
        &[[-0.5, -0.5, -1.0], [2.5, -0.5, -1.0], [-3.5, -0.5, -1.0], [-0.5, 2.5, -1.0]], &round);
    let cone = m(Shape::Cone(3.0, 1.5, 0.5), [6.0, 3.0, 1.0], 1, 1);
    walk("a cone lying in a plate's top, a post across", vec![plate, cone, post],
        vec![Op::Cut(1), Op::Union(vec![2])], 2,
        &[[2.0, 2.0, 0.5], [7.0, 1.5, 0.5], [7.0, 3.5, 0.5]],
        &|e: &Ed| e.walls.contains("Cone"));
}

/// Cases from a file: `name | members | operations | mover | places`, a member
/// `B x y z @ x y z`, `D r h @ ..`, `H r h @ ..`, `L a h @ ..`; an operation `C1`, `U1,2`.
#[test]
fn rv_script() {
    let Ok(path) = std::env::var("RV_SCRIPT") else { return };
    let nums = |s: &str| -> Vec<f64> { s.split_whitespace().map(|x| x.parse().unwrap()).collect() };
    for l in std::fs::read_to_string(path).unwrap().lines().filter(|l| l.contains('|')) {
        let f: Vec<&str> = l.split('|').map(str::trim).collect();
        let mems = f[1]
            .split(';')
            .map(|t| {
                let (s, at) = t.trim().split_once('@').unwrap();
                let n = nums(&s.trim()[1..]);
                let s = match s.trim().as_bytes()[0] {
                    b'B' => Shape::Box(n[0], n[1], n[2]),
                    b'D' => Shape::Disc(n[0], n[1]),
                    b'H' => Shape::Half(n[0], n[1]),
                    _ => Shape::Ell(n[0], n[1]),
                };
                let at = nums(at);
                m(s, [at[0], at[1], at[2]], 1, 1)
            })
            .collect();
        let ops = f[2]
            .split_whitespace()
            .map(|t| {
                let v: Vec<usize> = t[1..].split(',').map(|x| x.parse().unwrap()).collect();
                if t.starts_with('U') { Op::Union(v) } else { Op::Cut(v[0]) }
            })
            .collect();
        let places: Vec<P3> = f[4].split(';').map(|t| nums(t)).map(|v| [v[0], v[1], v[2]]).collect();
        let line = f[5].to_string();
        walk(f[0], mems, ops, f[3].parse().unwrap(), &places, &move |e: &Ed| e.line == line);
    }
}
