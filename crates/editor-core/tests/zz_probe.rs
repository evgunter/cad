//! Reviewer's probe: scenes read from a file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

use editor_core::names::{EntityKey, Entry, NameTable};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::test_support::{axes_at, evaluate, in_world, len, len2, moves_at, scl};
use editor_core::{
    Bodies, BodyRead, CancelToken, DocEdit, EvalOptions, Evaluation, Formula, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    RunCtx, SlotId, SlotValue, SplitHalf, StableName, TubeWindow,
};
use geom_core::Tol;
use topo::Body;

use crate::fixture::{ends, insert, point, step, table};

fn profile(doc: ProfileDoc, l: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(doc, Node::Profile(ProfileProgram { loops: vec![l], ids: Vec::new(), on: None }))
}
fn extrude(doc: ProfileDoc, l: LoopProgram<Formula>, h: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, p) = profile(doc, l);
    let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(h), slide: editor_core::straight() });
    (doc, p, e)
}
fn circle(r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: len(r) }
}
fn half_disc(r: f64) -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::At(len2([r, 0.0])),
        ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Point(len2([-r, 0.0])), b: scl(1.0) }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}
fn rot(seam: f64, u: [f64; 3], v: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let (s, c) = seam.to_radians().sin_cos();
    (std::array::from_fn(|i| c * u[i] + s * v[i]), std::array::from_fn(|i| -s * u[i] + c * v[i]))
}

#[derive(Clone)]
enum What { One(RecipeNodeId), Split(RecipeNodeId) }

struct Scene {
    doc: ProfileDoc,
    ids: BTreeMap<String, (Operand, What)>,
    /// Extrude and profile of the last rod, for edits.
    rod: Option<(RecipeNodeId, RecipeNodeId)>,
}

impl Scene {
    fn new() -> Self {
        Self { doc: ProfileDoc::empty_derived("zz", Tol::witness()), ids: BTreeMap::new(), rod: None }
    }
    fn put(&mut self, id: &str, n: RecipeNodeId) {
        self.ids.insert(id.into(), (Operand::Node(n), What::One(n)));
    }
    fn get(&self, id: &str) -> Operand {
        if let Some((s, half)) = id.split_once('.') {
            let What::Split(n) = self.ids[s].1 else { panic!("no split {s}") };
            let half = if half == "above" { SplitHalf::Above } else { SplitHalf::Below };
            return Operand::Var(self.doc.output(n, half.port()).unwrap());
        }
        self.ids.get(id).unwrap_or_else(|| panic!("no {id}")).0.clone()
    }
    fn line(&mut self, w: &[&str]) {
        let tol = Tol::witness();
        let f = |i: usize| -> f64 { w[i].parse().unwrap() };
        let p = |i: usize| [f(i), f(i + 1), f(i + 2)];
        let id = w[1];
        let doc = self.doc.clone();
        match w[0] {
            "block" => {
                let (lo, hi) = (p(2), p(5));
                let c = [(lo[0], lo[1]), (hi[0], lo[1]), (hi[0], hi[1]), (lo[0], hi[1])];
                let (doc, _, e) = extrude(doc, LoopProgram::polygon(c).unwrap(), hi[2] - lo[2]);
                let at = axes_at([0.0, 0.0, lo[2]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
                let (doc, n) = in_world(doc, e, &at, tol);
                self.doc = doc;
                self.put(id, n);
            }
            // ring id R r seam o u v
            "ring" => {
                let (doc, t) = insert(doc, Node::Tube { major_radius: len(f(2)), window: TubeWindow::Full, minor_radius: len(f(3)) });
                let (u, v) = rot(f(4), p(8), p(11));
                let (doc, n) = in_world(doc, t, &axes_at(p(5), u, v), tol);
                self.doc = doc;
                self.put(id, n);
            }
            // disc|half id r h o u v
            "disc" | "half" => {
                let l = if w[0] == "disc" { circle(f(2)) } else { half_disc(f(2)) };
                let (doc, pr, e) = extrude(doc, l, f(3));
                let (doc, n) = in_world(doc, e, &axes_at(p(4), p(7), p(10)), tol);
                self.doc = doc;
                self.rod = Some((e, pr));
                self.put(id, n);
            }
            // rev id r0 r1 h seam o : about z
            "rev" => {
                let (r0, r1, h) = (f(2), f(3), f(4));
                let (doc, pr) = profile(doc, LoopProgram::polygon([(0.0, 0.0), (r0, 0.0), (r1, h), (0.0, h)]).unwrap());
                let (doc, c) = insert(doc, crate::fixture::revolve_about(pr, (0.0, 0.0), crate::fixture::along_y(), Formula::turn_over(1).unwrap()));
                let (s, co) = f(5).to_radians().sin_cos();
                let (doc, n) = in_world(doc, Operand::output(c, 0), &axes_at(p(6), [co, s, 0.0], [0.0, 0.0, 1.0]), tol);
                self.doc = doc;
                self.put(id, n);
            }
            "sub" => {
                let tool = w[3..].iter().map(|i| self.get(i).into()).collect();
                let (doc, n) = insert(doc, Node::Subtract { from: BodyRead::plain(self.get(w[2])), tool: Bodies::spelled(tool) });
                self.doc = doc;
                self.put(id, n);
            }
            "union" | "inter" => {
                let members = Bodies::spelled(w[2..].iter().map(|i| self.get(i).into()).collect());
                let (doc, n) = insert(doc, if w[0] == "union" { Node::Union { members } } else { Node::Intersect { members } });
                self.doc = doc;
                self.put(id, n);
            }
            // split id target o u v
            "split" => {
                let placed = editor_core::Placed::of(&doc, Vec::new(), moves_at(&axes_at(p(3), p(6), p(9))));
                let (doc, d) = insert(doc, Node::datum(Operand::Var(editor_core::VarId::WORLD), placed.bundle()));
                let frame = doc.output(d, 0).unwrap();
                let target = self.get(w[2]);
                let (doc, n) = insert(doc, Node::Split { target: target.into(), tool: RoleRead::through(Operand::Var(frame), PoseRole::Xy) });
                self.doc = doc;
                self.ids.insert(id.into(), (Operand::Node(n), What::Split(n)));
            }
            other => panic!("op {other}"),
        }
    }
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness())
}
fn undigested(name: &StableName) -> String {
    let text = format!("{name:?}");
    let mut parts = text.split("digest: ");
    let head = parts.next().unwrap().to_owned();
    parts.fold(head, |out, part| out + part.trim_start_matches(|c: char| c.is_ascii_digit()))
}
fn spell(p: geom_core::Point3<f64>) -> String {
    let r = |x: f64| { let y = (x * 1e6).round() / 1e6; if y == 0.0 { 0.0 } else { y } };
    format!("({} {} {})", r(p.x), r(p.y), r(p.z))
}
fn sig(body: &Body<f64>, key: EntityKey) -> String {
    match key {
        EntityKey::Vertex(v) => spell(point(body, v)),
        EntityKey::Edge(e) => {
            let mut s = ends(body, e).map(|v| spell(point(body, v)));
            s.sort();
            s.join("-")
        }
        EntityKey::Face(f) => {
            let mut s: Vec<String> = body.half_edges()
                .filter(|(h, _)| body.face_of_half_edge(*h) == Some(f))
                .map(|(_, h)| spell(point(body, h.start))).collect();
            s.sort();
            s.join("+")
        }
        other => format!("{other:?}"),
    }
}
fn hash(x: &impl Hash) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    x.hash(&mut h);
    format!("{:016x}", h.finish())
}
fn say(tag: &str, body: &Body<f64>, t: &NameTable, vol: f64) {
    let tol = Tol::witness();
    let mut rows: Vec<(String, String)> = t.iter().map(|(n, e)| match e {
        Entry::Unique(r) => (undigested(n), sig(body, r.key)),
        other => (undigested(n), format!("TIED {}", format!("{other:?}").matches("key").count())),
    }).collect();
    rows.sort();
    let ties = rows.iter().filter(|r| r.1.starts_with("TIED")).count();
    let valid = match topo::validate_geometric(body, tol) { Ok(_) => "valid".to_owned(), Err(e) => format!("INVALID {e:?}").chars().take(200).collect() };
    let names: Vec<&String> = rows.iter().map(|r| &r.0).collect();
    println!("R {tag} ok S{} F{} E{} V{} ties{ties} vol={vol:.9} names={} cells={} {valid}",
        body.solids().count(), body.faces().count(), body.edges().count(), body.vertices().count(), hash(&names), hash(&rows));
    if std::env::var_os("PROBE_DUMP").is_some() {
        for (n, s) in rows { println!("N {tag} | {n} | {s}"); }
    }
}
fn volume(ev: &Evaluation<f64>, var: editor_core::VarId) -> f64 {
    let tol = Tol::witness();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let done = ev.read_body(var, 0).unwrap().unwrap().holding().finished(tol).unwrap();
        topo::test_support::pinned_volume("probe", &done, tol).volume
    })).unwrap_or(f64::NAN)
}

fn scenes() -> Vec<(String, Vec<String>)> {
    let text = std::fs::read_to_string(std::env::var("PROBE_FILE").expect("PROBE_FILE")).unwrap();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(n) = l.strip_prefix("scene ") { out.push((n.into(), Vec::new())) } else { out.last_mut().unwrap().1.push(l.into()) }
    }
    let (i, n) = std::env::var("PROBE_SHARD").ok().and_then(|s| s.split_once('/').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((0usize, 1usize));
    out.into_iter().enumerate().filter(|(k, _)| k % n == i).map(|(_, s)| s).collect()
}

fn build(lines: &[String]) -> (Scene, Vec<String>) {
    let mut s = Scene::new();
    let mut evals = Vec::new();
    for l in lines {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w[0] == "eval" { evals.extend(w[1..].iter().map(|x| (*x).to_owned())) } else { s.line(&w) }
    }
    (s, evals)
}
fn bodies(s: &Scene, doc: &ProfileDoc, ev: &Evaluation<f64>, id: &str) -> Vec<(String, editor_core::VarId, NameTable, Body<f64>)> {
    let read = |n: RecipeNodeId, port| {
        let var = doc.output(n, port).unwrap();
        (var, crate::corpus::read_body(ev, doc, var))
    };
    match s.ids[id].1 {
        What::One(n) => { let (v, b) = read(n, 0); vec![(id.into(), v, table(ev, n).clone(), b)] }
        What::Split(n) => [SplitHalf::Below, SplitHalf::Above].into_iter().filter(|h| { let v = doc.output(n, h.port()).unwrap(); let ok = matches!(ev.read_body(v, 0), Ok(Ok(_))); if !ok { println!("R {id}.{h:?} EMPTY"); } ok }).map(|h| {
            let (v, b) = read(n, h.port());
            (format!("{id}.{h:?}"), v, crate::fixture::half(ev, n, h).clone(), b)
        }).collect(),
    }
}
fn node_of(w: &What) -> RecipeNodeId { match w { What::One(n) | What::Split(n) => *n } }

#[test]
fn scenes_from_a_file() {
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    for (name, lines) in scenes() {
        let at = std::time::Instant::now();
        let r = std::panic::catch_unwind(|| {
            let (s, evals) = build(&lines);
            let ev = eval(&s.doc);
            for id in evals {
                if let Some(e) = ev.node_error(node_of(&s.ids[&id].1)) {
                    println!("R {name} {id} REFUSED {}", e.kind.to_string().replace('\n', " ").chars().take(330).collect::<String>());
                    continue;
                }
                for (tag, var, t, b) in bodies(&s, &s.doc, &ev, &id) { say(&format!("{name} {tag}"), &b, &t, volume(&ev, var)); }
            }
        });
        if let Err(e) = r {
            let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
            println!("R {name} ? PANIC {}", m.replace('\n', " ").chars().take(330).collect::<String>());
        }
        println!("T {name} {:.1}s", at.elapsed().as_secs_f64());
    }
}

/// Every name after a save and reopen, a height edit, and a program
/// rewritten with its ids kept.
#[test]
fn names_after_edits() {
    let tol = Tol::witness();
    for (name, lines) in scenes() {
        let (s, evals) = build(&lines);
        let ev = eval(&s.doc);
        for id in evals {
            let n = node_of(&s.ids[&id].1);
            if let Some(e) = ev.node_error(n) { println!("E {name} {id} REFUSED {}", e.kind); continue; }
            let held = bodies(&s, &s.doc, &ev, &id);
            let mut after: Vec<(&str, ProfileDoc)> = Vec::new();
            let text = editor_core::persist::save(&s.doc, tol).unwrap();
            after.push(("reopen", editor_core::persist::load(&text, tol).unwrap()));
            if let Some((e, p)) = s.rod {
                after.push(("height", step(s.doc.clone(), DocEdit::SetParam { node: e, slot: SlotId::Distance, value: SlotValue::Formula(len(1.3)), fresh: Vec::new() }).0));
                let Some(Node::Profile(pp)) = s.doc.node(p) else { panic!("a profile") };
                let ids: Vec<Vec<_>> = pp.ids.iter().map(|l| l.iter().map(|&i| Some(i)).collect()).collect();
                let half = lines.iter().any(|l| l.starts_with("half"));
                for (what, r) in [("same", 1.0), ("wider", 1.05), ("narrower", 0.98)] {
                    let l = if half { half_disc(r) } else { circle(r) };
                    after.push((what, step(s.doc.clone(), DocEdit::SetProgram { node: p, loops: vec![l], ids: ids.clone(), fresh: Vec::new() }).0));
                }
            }
            for (what, doc) in after {
                let ev = eval(&doc);
                if let Some(e) = ev.node_error(n) { println!("E {name} {id} {what} REFUSED {}", e.kind); continue; }
                let ctx = RunCtx { doc: &doc, eval: &ev };
                let now = bodies(&s, &doc, &ev, &id);
                for ((tag, var, t, _), (_, _, t2, _)) in held.iter().zip(&now) {
                    let mut bad = Vec::new();
                    for (nm, _) in t.iter() {
                        match editor_core::resolve(ctx, *var, nm) {
                            Ok(editor_core::Resolution::Resolved(_)) => {}
                            other => bad.push(format!("{nm}: {}", format!("{other:?}").chars().take(60).collect::<String>())),
                        }
                    }
                    println!("E {name} {tag} {what} {}/{} resolve; now {}; {}", t.iter().count() - bad.len(), t.iter().count(), t2.iter().count(), bad.join(" ;; "));
                }
            }
        }
    }
}
