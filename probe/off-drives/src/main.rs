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


fn var(dim: Dimension) -> Formula { Formula::named(VarName::from_static("s"), dim) }
fn plus(b: f64, moves: bool) -> Formula { if moves { Formula::add(len(b), var(Dimension::Length)).unwrap() } else { len(b) } }
/// name, what moves: 0 the wall, 1 a dimension of the body.
#[derive(Clone, Copy)]
struct Case { name: &'static str, moves: u8 }
fn cases() -> Vec<Case> {
    let mut v = Vec::new();
    for name in ["quarter-ring", "two-notches", "lean-notch", "notch-and-bevel", "groove-and-hole", "third-ring-thin"] { for moves in [0, 1] { v.push(Case { name, moves }); } }
    v
}
impl Case { fn say(&self) -> String { format!("{} moving {}", self.name, ["the wall", "the body"][self.moves as usize]) } }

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
    let body = c.moves == 1;
    let solid = |r: &mut Recorder, l: LoopProgram<Formula>, long: Formula| {
        let q = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopEntry::Drawn(l)], ids: Vec::new(), on: None }));
        r.insert(Node::Extrude { profile: q.into(), distance: long, slide: straight() })
    };
    let rect = |cx: f64, cy: f64, w: Formula, h: Formula| LoopProgram::Rectangle { centre: [len(cx), len(cy)], width: w, height: h };
    let ring = |r: &mut Recorder, (x, w): (f64, f64), turn: f64| {
        let q = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopEntry::Drawn(rect(x, 0.3, len(w), plus(0.6, body)))], ids: Vec::new(), on: None }));
        r.insert(Node::Revolve {
            profile: q.into(),
            axis: Pose2Def::moved(SketchAxis::Y, [Formula::zero(dim), Formula::zero(dim)], Formula::zero(Dimension::Angle)).into(),
            angle: fixture::ang(turn),
        })
    };
    // A unit block about the origin, and rods of radius 0.2 through `at` along x, y or a lean of z.
    let block = |r: &mut Recorder| { let b = solid(r, rect(0.0, 0.0, len(1.0), len(1.0)), len(1.0)); r.in_world_by(b, fixture::turned_to([0., 0., -0.5], &[])) };
    let rod = |r: &mut Recorder, rad: Formula, from: [f64; 3], turn: &[(TargetAxis, Formula)]| {
        let b = solid(r, LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: rad }, len(6.0));
        r.in_world_by(b, fixture::turned_to(from, turn))
    };
    let q = core::f64::consts::FRAC_PI_2;
    let made = match c.name {
        "quarter-ring" => { let b = ring(&mut r, (0.65, 0.5), 1.5); r.in_world_by(b, fixture::turned_to([0., 0., 0.], &[])) },
        "third-ring-thin" => { let b = ring(&mut r, (0.8, 0.3), 2.1); r.in_world_by(b, fixture::turned_to([0., 0., 0.], &[])) },
        name => {
            let b = block(&mut r);
            let tools = match name {
                "two-notches" => vec![rod(&mut r, plus(0.2, body), [-3.0, 0.5, 0.45], &[(TargetAxis::Y, fixture::ang(q))]), rod(&mut r, len(0.2), [-0.45, 3.0, -0.5], &[(TargetAxis::X, fixture::ang(q))])],
                "lean-notch" => vec![rod(&mut r, plus(0.3, body), [-1.8, 0.5, -2.4], &[(TargetAxis::Y, fixture::ang(0.6435011087932844))])],
                "notch-and-bevel" => {
                    let n = rod(&mut r, plus(0.2, body), [0.1, 0.5, -3.0], &[]);
                    let w = solid(&mut r, rect(0.0, 0.0, len(4.0), len(4.0)), len(1.0));
                    vec![n, r.in_world_by(w, fixture::turned_to([0.0, 0.0, 0.4], &[(TargetAxis::X, fixture::ang(0.15))]))]
                }
                _ => vec![rod(&mut r, plus(0.2, body), [0.1, 0.55, -3.0], &[]), rod(&mut r, len(0.1), [-3.0, -0.1, 0.0], &[(TargetAxis::Y, fixture::ang(q))])],
            };
            let mut from = b;
            for t in tools { from = r.insert(Node::Subtract { from: from.into(), tool: Bodies::spelled(vec![t.into()]) }); }
            from
        }
    };
    let id = r.insert(Node::Shell { thickness: plus(0.04, !body), open: Operand::select(made, vec![]) });
    (r.doc, id)
}
fn members(c: &Case, half: f64) {
    for k in -2..=2 {
        let v = half * f64::from(k) / 2.0;
        let (doc, id) = build(c, half, v);
        let ev = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
        if let Some(e) = ev.node_error(id) { println!("  member {v:e} REFUSES {}", cut(format!("{:?}", e.kind), 300)); continue; }
        let body = corpus::body_of(&ev, id);
        println!("  member {v:e} builds, {} corners", body.vertex_points().count());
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
    if a.len() > 3 && a[3] == "faces" {
        let (doc, id) = build(c, half, 0.0);
        let ev = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
        for (node, _) in ev.stands() {
            if ev.node_error(node).is_some() || !matches!(ev.value(node).map(|v| &v.payload), Some(ValuePayload::Body(_) | ValuePayload::Boolean(_))) { continue; }
            let body = corpus::body_of(&ev, node);
            println!("== {} {}", c.say(), kind(&doc, node));
            for (k, _) in body.faces() { println!("  {k:?} {}", format!("{:?}", body.face_surface(k)).chars().take(230).collect::<String>()); }
            for (k, _) in body.edges() { println!("  {k:?} between {:?}", topo::edge_faces(&body, k)); }
        }
        return;
    }
    if a.len() > 3 && a[3] == "members" { members(c, half); return; }
    let (doc, id) = build(c, half, 0.0);
    let ev = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    if a.len() > 3 {
        println!("== {} {half:e}", c.say());
        tell("f64", &doc, &ev);
        let v = doc.resolve_var(&VarName::from_static("s").into()).unwrap();
        for (tag, lo, hi) in [("whole", -half, half)] {
            let axes = std::collections::BTreeMap::from([(v, editor_core::analysis::BoxAxis::Varying { lo, hi })]);
            let opts = EvalOptions { param_box: Some(std::sync::Arc::new(editor_core::analysis::ParamBox::from_axes(axes))), ..EvalOptions::default() };
            let clock = std::time::Instant::now();
            fixture::in_session(|| {
                let b: Evaluation<geom_core::Sym<geom_core::Interval>> = editor_core::test_support::evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
                tell(tag, &doc, &b);
                println!("  DONE {tag} in {:.1?}: shell {}", clock.elapsed(), if b.node_error(id).is_some() { "refused" } else { "built" });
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
