//! Throwaway: what a document names the faces of a fold of prisms.
//! stdin lines: `prism x0 x1 y,z y,z …` (profile in y,z, extruded along x),
//! `op union|intersect|subtract a b` over earlier line numbers, `zface H`: the height told.
#![allow(warnings, clippy::all)]
#[path = "/home/user/growhole/mut/crates/editor-core/tests/fixture/mod.rs"]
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
    let mut h = 1.0; let mut first: Option<(RecipeNodeId, f64)> = None; let mut all = false; let mut at_x = 0.0;
    for line in text.lines().skip(1) {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w.as_slice() {
            ["prism", x0, x1, ps @ ..] => {
                let (x0, x1): (f64, f64) = (x0.parse().unwrap(), x1.parse().unwrap());
                let ps: Vec<(f64, f64)> = ps.iter().map(|p| { let (a, b) = p.split_once(',').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).collect();
                let mut c = vec![P::At([len(ps[0].0), len(ps[0].1)])];
                for p in &ps[1..] { c.push(P::LineTo(G::Point([len(p.0), len(p.1)]))); }
                c.push(P::LineTo(G::Start));
                let p = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopProgram::Chain(c)], ids: Vec::new(), on: None }));
                let e = r.insert(Node::Extrude { profile: p.into(), distance: len(x1 - x0), slide: editor_core::straight() });
                let e = match first { None => { first = Some((e, x0)); e } Some((f, at)) => r.against(f, e, &editor_core::Frame::translation([0.0, 0.0, x0 - at])) };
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
            ["at", x] => at_x = x.parse().unwrap(),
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
        // every vertex at the line's point the document gives as `at X`: name, tie, the edges and faces about it
        let x0 = first.unwrap().1;
        let r6 = |v: f64| (v * 1e4).round() / 1e4;
        let mut rows = vec![];
        for (vk, vv) in body.vertices() {
            let p = *body.get_point(vv.point).unwrap();
            if (p.x - 2.0).abs() > 1e-9 || (p.y - 1.0).abs() > 1e-9 || (p.z + x0 - at_x).abs() > 1e-9 { continue }
            let mut names = vec![];
            for t in fixture::tables(&ev, *n) { for (name, e) in t.iter() {
                match e { Entry::Unique(k) => if matches!(k.key, editor_core::names::EntityKey::Vertex(w) if w == vk) { names.push(format!("UNIQUE {}", ids.spell(&format!("{name:?}")))) },
                    other => { let d = format!("{other:?}"); if d.contains(&format!("{vk:?}")) { names.push(format!("TIED {}", ids.spell(&format!("{name:?}")))) } } }
            } }
            let mut es = vec![];
            for (_, h) in body.half_edges() { if h.start == vk {
                let e = body.get_half_edge(h.next).unwrap().start; let q = *body.get_point(body.get_vertex(e).unwrap().point).unwrap();
                let f = body.get_loop(h.parent_loop).unwrap().face;
                let mut sp: Vec<String> = body.loop_vertices(body.get_face(f).unwrap().outer).unwrap().iter().map(|&w| { let c = *body.get_point(body.get_vertex(w).unwrap().point).unwrap(); format!("({},{},{})", r6(c.z + x0), r6(c.x), r6(c.y)) }).collect(); sp.sort(); sp.dedup();
                es.push(format!("        to x {} y {} z {}; face {}", r6(q.z + x0), r6(q.x), r6(q.y), sp.join(" ")));
            } }
            es.sort();
            rows.push(format!("  VERTEX {vk:?}\n    {}\n{}", names.join("\n    "), es.join("\n")));
        }
        out += &rows.join("\n"); if !rows.is_empty() { out += "\n"; }
    }
    out
}
