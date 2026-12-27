//! Throwaway: what a document names the faces of a fold of prisms.
//! stdin lines: `prism x0 x1 y,z y,z …` (profile in y,z, extruded along x),
//! `op union|intersect|subtract a b` over earlier line numbers, `zface H`: the height told.
#![allow(warnings, clippy::all)]
#[path = "/home/user/growhole/fix/crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
mod corpus {
    use editor_core::{Evaluation, RecipeNodeId};
    use topo::Body;
    pub fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(_: &Evaluation<T>, _: RecipeNodeId) -> Body<T> { panic!() }
}
use editor_core::*;
use editor_core::names::Entry;
use editor_core::{ProgramStep as P, ProgramTarget as G};
use fixture::{Recorder, len};
use geom_core::Tol;
fn main() {
    let text = std::io::read_to_string(std::io::stdin()).unwrap();
    for (d, doc) in text.split("\n==").enumerate() {
        let title = doc.lines().next().unwrap_or("").to_string();
        let doc = doc.to_string();
        let r = std::thread::Builder::new().stack_size(256 << 20).spawn(move || one(&doc)).unwrap().join();
        println!("== {title}\n{}", r.unwrap_or_else(|_| "PANIC".into()));
    }
}
fn one(text: &str) -> String {
    let mut out = String::new();
    let mut r = Recorder::new();
    let mut made: Vec<(RecipeNodeId, String)> = Vec::new();
    let mut h = 1.0; let mut first: Option<(RecipeNodeId, f64)> = None; let mut all = false;
    for line in text.lines().skip(1) {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w.as_slice() {
            ["prism", x0, x1, ps @ ..] => {
                let (x0, x1): (f64, f64) = (x0.parse().unwrap(), x1.parse().unwrap());
                let ps: Vec<(f64, f64)> = ps.iter().map(|p| { let (a, b) = p.split_once(',').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).collect();
                let mut c = vec![P::Start([len(ps[0].0), len(ps[0].1)])];
                for p in &ps[1..] { c.push(P::LineTo(G::Point([len(p.0), len(p.1)]))); }
                c.push(P::LineTo(G::Start));
                let p = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopEntry::Drawn(LoopProgram::Chain(c))], ids: Vec::new(), on: None }));
                let e = r.insert(Node::Extrude { profile: p.into(), distance: len(x1 - x0), slide: editor_core::straight() });
                let e = match first { None => { first = Some((e, x0)); e } Some((f, at)) => r.against(f, e, &geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, x0 - at)).unwrap()) };
                made.push((e, format!("prism{}", made.len())));
            }
            ["op", o, a, b] => {
                let id = |s: &&str| made[s.parse::<usize>().unwrap()].0;
                let (a, b) = (id(a), id(b));
                let m = editor_core::Bodies::spelled([a, b].map(|n| BodyRead::plain(Operand::output(n, 0))).into());
                let n = match *o { "union" => Node::Union { members: m }, "intersect" => Node::Intersect { members: m }, _ => Node::Subtract { from: a.into(), tool: b.into() } };
                let n = r.insert(n);
                made.push((n, format!("{o}{}", made.len())));
            }
            ["zface", z] => h = z.parse().unwrap(),
            _ => {}
        }
    }
    let ev = editor_core::test_support::evaluate::<f64>(&r.doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    let ids = fixture::digest::IdFree::of(&ev);
    for (i, (n, what)) in made.iter().enumerate() {
        out += &format!("{i} {what} @{:?}", ids.spell(&format!("{:?}", n.0)));
        if let Some(e) = ev.node_error(*n) { out += &format!(" FAILS {}\n", format!("{:?}", e.kind).chars().take(900).collect::<String>()); continue; }
        out += "\n";
        if what.starts_with("prism") && i != 0 && false { continue; }
        let Some(v) = ev.value(*n) else { continue };
        let body = match &v.payload { ValuePayload::Boolean(BooleanValue::Body { body, .. }) => body.body().clone(), ValuePayload::Body(f) => f.body().clone(), _ => continue };
        let mut rows = vec![];
        for t in fixture::tables(&ev, *n) { for (name, e) in t.iter() {
            let Entry::Unique(k) = e else { if format!("{e:?}").contains("Face") { rows.push(format!("   TIE {}", ids.spell(&format!("{name:?}")))); } continue };
            let editor_core::names::EntityKey::Face(f) = k.key else { continue };
            let Some(l) = body.get_face(f).and_then(|f| body.loop_vertices(f.outer)) else { continue };
            // sketch (x,y) is (y,z) here
            let ps: Vec<_> = l.iter().map(|&v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap()).collect();
            if ps.iter().any(|p| (p.y - h).abs() > 1e-9) { continue }
            let x0 = first.unwrap().1;
            rows.push(format!("   face [{}] is {}", ps.iter().map(|p| format!("y {:.3} x {:.3}", p.x, p.z + x0)).collect::<Vec<_>>().join(", "), ids.spell(&format!("{name:?}"))));
        } }
        rows.sort(); out += &rows.join("\n"); if !rows.is_empty() { out += "\n"; }
    }
    out
}
