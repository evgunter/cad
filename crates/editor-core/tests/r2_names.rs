//! Review probe: which cell each rim name means before and after an edit.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused)]
mod corpus;
mod fixture;
mod lib_g17_shell_node;
use corpus::{body_of, eval, failures};
use editor_core::{EntityKind, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg, StableName, names::Entry};
use geom_core::Tol;
fn sketch(o: &[(f64, f64)]) -> editor_core::AuthoredNode { Node::Profile(ProfileProgram { loops: vec![LoopProgram::polygon(o.iter().copied()).unwrap().into()], ids: Vec::new(), on: None }) }
type Row = (String, String);
fn rows(doc: &ProfileDoc, shell: RecipeNodeId) -> Vec<Row> {
    let ev = eval::<f64>(doc);
    let bad = failures(&ev);
    if !bad.is_empty() { return vec![("FAILED".into(), bad.join(" ").chars().take(400).collect())]; }
    let body = body_of(&ev, shell);
    let mut out = Vec::new();
    for (name, e) in ev.table_at(shell).unwrap().iter() {
        let head = match &name.path[..] { [RoleSeg::Rim(_)] => "Rim", [RoleSeg::HoleRim { .. }] => "HoleRim", [RoleSeg::RimPiece(_)] => "RimPiece", [RoleSeg::RimCrossing { .. }] => "RimCrossing", _ => continue };
        let Entry::Unique(e) = e else { out.push((format!("{head} {name:?}"), "TIED".into())); continue };
        let what = match e.key {
            editor_core::names::EntityKey::Face(f) => {
                let face = body.get_face(f).unwrap();
                let n = match body.face_surface(f) { Ok(geom::Surface::Plane { frame }) => { let a = frame.axis(); let s = if face.sense == geom_brep::FaceSense::ALONG { 1. } else { -1. }; format!("out ({:.0},{:.0},{:.0})", a.x * s, a.y * s, a.z * s) } _ => "round".into() };
                let mut b = [(f64::MAX, f64::MIN); 3]; let mut k = 0;
                for (e, d) in body.edges() { if [d.he_plus, d.he_minus].iter().any(|&h| body.face_of_half_edge(h) == Some(f)) { k += 1; let (p, q) = body.edge_vertices(e).unwrap(); for v in [p, q] { let p = body.vertex_points().find(|(w, _)| *w == v).unwrap().1; for (i, c) in [p.x, p.y, p.z].into_iter().enumerate() { b[i].0 = b[i].0.min(c); b[i].1 = b[i].1.max(c); } } } }
                format!("{n} box {b:?} edges {k}")
            }
            editor_core::names::EntityKey::Vertex(v) => format!("{:?}", body.vertex_points().find(|(w, _)| *w == v).unwrap().1),
            _ => String::new(),
        };
        out.push((format!("{head} {name:?}"), what));
    }
    out
}

fn short(s: &str) -> String { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut h); format!("{}#{:04x}", s.split(' ').next().unwrap(), h.finish() & 0xffff) }
fn show(what: &str, r: &[Row]) { println!("--- {what}"); for (n, w) in r { println!("   {} -> {w}", if n == "FAILED" { n.clone() } else { short(n) }); } }

/// A pocket in a block's underside, moved sideways until it breaks out.
#[test]
fn r2_pocket_then_notch() {
    for (what, y0) in [("pocket", 1.0), ("notch, broken out through a side", -1.0)] {
        let mut r = corpus::Recorder::new();
        let p = r.insert(sketch(&[(0., 0.), (6., 0.), (6., 4.), (0., 4.)]));
        let block = r.insert(Node::Extrude { profile: p.into(), distance: fixture::len(3.0), slide: editor_core::straight() });
        let q = r.insert(sketch(&[(2., y0), (4., y0), (4., 3.), (2., 3.)]));
        let tool = r.insert(Node::Extrude { profile: q.into(), distance: fixture::len(1.5), slide: editor_core::straight() });
        let tool = r.against(block, tool, &editor_core::Frame::translation([0.0, 0.0, -0.5]));
        let cut = r.insert(Node::Subtract { from: block.into(), tool: tool.into() });
        let ev = eval::<f64>(&r.doc);
        let body = body_of(&ev, cut);
        let floor = ev.table_at(cut).unwrap().iter().find_map(|(n, e)| match e { Entry::Unique(e) => match e.key { editor_core::names::EntityKey::Face(f) => match body.face_surface(f) { Ok(geom::Surface::Plane { frame }) if frame.axis().z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-9 => Some(n.clone()), _ => None }, _ => None }, _ => None }).expect("the floor");
        println!("floor {}", short(&format!("Floor {floor:?}")));
        let shell = r.insert(Node::shell(cut, fixture::len(0.125), vec![floor]));
        show(what, &rows(&r.doc, shell));
    }
}

/// An L, a channel, a low far wall: thickness, a leg's length, a corner cut off.
#[test]
fn r2_names_under_edits() {
    let ell = |a: f64, b: f64| vec![(0., 0.), (a, 0.), (a, 1.5), (1.5, 1.5), (1.5, b), (0., b)];
    for (what, o, t) in [("L", ell(4., 4.), 0.125), ("L thicker", ell(4., 4.), 0.25), ("L longer", ell(5., 6.), 0.125),
        ("L foot shorter than the wall is thick, and a bit", ell(1.75, 4.), 0.2)] {
        let mut r = corpus::Recorder::new();
        let p = r.insert(sketch(&o));
        let e = r.insert(Node::Extrude { profile: p.into(), distance: fixture::len(2.0), slide: editor_core::straight() });
        let open = fixture::fname(e, fixture::wall(&r.doc, e, 2));
        let shell = r.insert(Node::shell(e, fixture::len(t), vec![open]));
        show(what, &rows(&r.doc, shell));
    }
}
