//! Probe: which lofts certify over a box. `loft-drives <case> <half>`; no case lists them.
#![allow(warnings, clippy::all)]
#[path = "../../../crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
mod corpus {
    use editor_core::{BooleanValue, Evaluation, RecipeNodeId, ValuePayload};
    use topo::Body;
    pub fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> Body<T> {
        match &ev.value(id).unwrap().payload {
            ValuePayload::Body(b) => crate::fixture::in_space(b),
            ValuePayload::Boolean(BooleanValue::Body { body, .. }) => crate::fixture::in_space(body),
            _ => panic!(),
        }
    }
}
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::*;
use editor_core::{ProgramStep as P, ProgramTarget as G};
use fixture::{Recorder, len};
use geom_core::Tol;

type C = (f64, i8);
fn var(dim: Dimension) -> Formula { Formula::named(VarName::from_static("s"), dim) }
fn at((b, k): C) -> Formula {
    let s = var(Dimension::Length);
    match k {
        0 => len(b),
        1 => if b == 0.0 { s } else { Formula::add(len(b), s).unwrap() },
        _ => Formula::sub(len(b), s).unwrap(),
    }
}

/// A block `[-0.5, 0]² × [-0.5, long]` less a rod of radius `r` whose axis runs at 45° to the edge `x = y = 0`,
/// `depth` into the face `y = 0`, shelled by `t`. The variable moves the depth or the thickness.
#[derive(Clone, Copy)]
struct Case { name: &'static str, r: f64, depth: C, long: f64, t: C }
fn cases() -> Vec<Case> {
    let eps = Tol::witness().eps();
    let mut v = Vec::new();
    for (name, m) in [("depth", 0), ("wall", 1)] {
        for (r, k, long, by) in [(1.0, 20.0, 0.03, 1.2), (1.0, 20.0, 0.1, 2.0), (1.0, 200.0, 0.1, 2.0), (1.0, 5000.0, 0.5, 2.0), (0.1, 50.0, 0.1, 2.0), (1.0, 1e6, 0.5, 1.2), (1.0, 1e6, 0.5, 0.3)] {
            let depth: f64 = k * eps;
            let half = 2.0 * (r * depth).sqrt();
            let k = |n| i8::from(m == n);
            v.push(Case { name, r, depth: (depth, k(0)), long, t: (by * half, k(1)) });
        }
    }
    v
}
impl Case { fn say(&self) -> String { format!("{} r {} depth {:.1e} long {} t {:.2e}", self.name, self.r, self.depth.0, self.long, self.t.0) } }

fn build(c: &Case, half: f64, value: f64) -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    let dim = Dimension::Length;
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim, value, display_unit: UnitSym::canonical_for(dim),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    let solid = |r: &mut Recorder, l: LoopProgram<Formula>, long: f64| {
        let q = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopEntry::Drawn(l)], ids: Vec::new(), on: None }));
        r.insert(Node::Extrude { profile: q.into(), distance: len(long), slide: straight() })
    };
    let block = solid(&mut r, LoopProgram::polygon([(-0.5, -0.5), (0., -0.5), (0., 0.), (-0.5, 0.)]).unwrap(), 0.5 + c.long);
    let rod = solid(&mut r, LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: len(c.r) }, 6.0);
    let a = core::f64::consts::FRAC_PI_4;
    let mut v = fixture::turned_to([-3.0 * a.sin(), 0.0, -3.0 * a.cos()], &[(TargetAxis::Y, fixture::ang(a))]);
    for (k, by) in &mut v { if *k == Coord::slide(TargetAxis::Y) { *by = at((c.r - c.depth.0, -c.depth.1)); } }
    let tool = r.in_world_by(rod, v);
    let from = r.in_world_by(block, fixture::turned_to([0., 0., -0.5], &[]));
    let cut = r.insert(Node::Subtract { from: from.into(), tool: Bodies::spelled(vec![tool.into()]) });
    let id = r.insert(Node::Shell { thickness: at(c.t), open: Operand::select(cut, vec![]) });
    (r.doc, id)
}
/// Where the shell's inner corners stand along the edge, member by member.
fn members(c: &Case, half: f64) {
    for k in -2..=2 {
        let v = half * f64::from(k) / 2.0;
        let (doc, id) = build(c, half, v);
            let ev = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
        if let Some(e) = ev.node_error(id) { println!("  member {v:e} REFUSES {}", cut(format!("{:?}", e.kind), 300)); continue; }
        let body = corpus::body_of(&ev, id);
        let t = c.t.0 + f64::from(c.t.1) * v;
        let mut z: Vec<f64> = body.vertex_points().map(|(_, p)| p).filter(|p| (p.x + t).abs() < 1e-7 && (p.y + t).abs() < 1e-7).map(|p| p.z).collect();
        z.sort_by(f64::total_cmp);
        println!("  member {v:e} inner edge corners at z {z:?}");
    }
}

fn kind(doc: &ProfileDoc, id: RecipeNodeId) -> String {
    format!("{:?}", doc.node(id)).trim_start_matches("Some(").chars().take_while(|c| c.is_alphanumeric()).collect()
}
fn tell<T: geom_core::Decide + topo::AtRestPolicy + std::fmt::Debug>(tag: &str, doc: &ProfileDoc, ev: &Evaluation<T>) {
    for (id, stand) in ev.stands() {
        if let Some(e) = ev.node_error(id) {
            println!("  {tag} {} FAILS {}", kind(doc, id), cut(format!("{} | {:?}", e.kind, e.kind), 900));
            continue;
        }
        let Ok(stand) = stand else { continue };
        let log = stand.escalations();
        let mut by: Vec<(String, usize)> = Vec::new();
        let mut first = String::new();
        for x in log.iter() {
            let s = format!("{x:?}");
            let q = s.split("predicate: Some(\"").nth(1).map_or(s.clone(), |r| r.split('"').next().unwrap().to_string());
            if first.is_empty() { first = cut(s, 420); }
            match by.iter_mut().find(|b| b.0 == q) { Some(b) => b.1 += 1, None => by.push((q, 1)) }
        }
        if !by.is_empty() { println!("  {tag} {} OPEN {by:?}\n      first {first}", kind(doc, id)); }
    }
}
fn cut(s: String, n: usize) -> String { s.chars().take(n).collect::<String>().replace('\n', " ") }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cs = cases();
    if a.len() < 3 { for (i, c) in cs.iter().enumerate() { println!("{i}\t{}", c.say()); } return; }
    let c = &cs[a[1].parse::<usize>().unwrap()];
    let half: f64 = a[2].parse().unwrap();
    if a.len() > 3 && a[3] == "members" { members(c, half); return; }
    let (doc, id) = build(c, half, 0.0);
    let ev = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    if a.len() > 3 {
        println!("== {} {half:e}", c.say());
        tell("f64", &doc, &ev);
        let v = doc.resolve_var(&VarName::from_static("s").into()).unwrap();
        for (tag, lo, hi) in [("at the nominal", -half / 16.0, half / 16.0), ("off it", half * 0.9, half)] {
            let axes = std::collections::BTreeMap::from([(v, editor_core::analysis::BoxAxis::Varying { lo, hi })]);
            let opts = EvalOptions { param_box: Some(std::sync::Arc::new(editor_core::analysis::ParamBox::from_axes(axes))), ..EvalOptions::default() };
            fixture::in_session(|| {
                let b: Evaluation<geom_core::Sym<geom_core::Interval>> = editor_core::test_support::evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
                tell(tag, &doc, &b);
            });
        }
        return;
    }
    if let Some(e) = ev.node_error(id) { println!("{}\t{half:e}\tF64-REFUSES\t{}", c.say(), cut(format!("{} | {:?}", e.kind, e.kind), 700)); return; }
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let t = std::time::Instant::now();
    match drive(&doc, &analyzed, &DriveConfig { max_leaves: 16, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness()) {
        Ok(v) => {
            let mut why: Vec<String> = v.refused().iter().map(|l| cut(format!("{:?}", l.reason), 900)).collect();
            let n = why.len(); why.sort(); why.dedup();
            println!("{}\t{half:e}\t{:?} {:.1?}\t{n}: {}", c.say(), v.receipt(), t.elapsed(), why.join(" ## "));
        }
        Err(e) => println!("{}\t{half:e}\tNO-DRIVE\t{}", c.say(), cut(format!("{e:?}"), 600)),
    }
}
