//! Review probe: the PR's naming rows alone, and what `Rim` names after edits.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, dead_code, unused)]
mod blocks;
mod corpus;
mod fixture;
#[path = "lib_g17_shell_node.rs"]
mod lib_g17_shell_node;
use corpus::{body_of, eval, failures};
use editor_core::names::{Entry, EntityKey};
use editor_core::{Node, ProfileDoc, RecipeNodeId, RoleSeg, StableName};
use geom_core::Tol;

fn mean(body: &topo::Body<f64>, f: topo::FaceKey) -> [f64; 3] {
    let mut s = [0.0; 3]; let mut n = 0.0;
    for (e, d) in body.edges() { if [d.he_plus, d.he_minus].iter().any(|&h| body.face_of_half_edge(h) == Some(f)) {
        let c = body.edge(e).unwrap().certified().unwrap(); let (a, b) = c.params(); let p = c.carrier().eval((a + b) / 2.0); let l = 1.0;
        s = [s[0] + p.x * l, s[1] + p.y * l, s[2] + p.z * l]; n += l; } }
    s.map(|c| (c / n * 1000.0).round() / 1000.0)
}
fn out(body: &topo::Body<f64>, f: topo::FaceKey) -> String {
    let Ok(geom::Surface::Plane { frame }) = body.face_surface(f) else { return "curved".into() };
    let n = frame.axis(); format!("axis ({:.0},{:.0},{:.0}) sense {:?}", n.x, n.y, n.z, body.face(f).unwrap().sense())
}
fn show(what: &str, doc: &ProfileDoc, shell: RecipeNodeId) {
    let ev = eval::<f64>(doc);
    let bad = failures(&ev); if !bad.is_empty() { println!("{what}: FAILS {}", bad.join(" | ")); return; }
    let body = body_of(&ev, shell);
    println!("== {what}: {} faces", body.faces().count());
    for (name, entry) in ev.table_at(shell).unwrap().iter() {
        let kind = match name.path.last() { Some(RoleSeg::Rim(_)) => "Rim", Some(RoleSeg::HoleRim { .. }) => "HoleRim", Some(RoleSeg::RimPiece(_)) => "RimPiece", Some(RoleSeg::RimCrossing { .. }) => "RimCrossing", _ => continue };
        use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); format!("{name:?}").hash(&mut h);
        match entry { Entry::Unique(r) if matches!(r.key, EntityKey::Face(_)) => { let EntityKey::Face(k) = &r.key else { unreachable!() }; println!("  {kind} #{:x} mean {:?} {}", h.finish() >> 40, mean(&body, *k), out(&body, *k)) }
            Entry::Unique(r) if matches!(r.key, EntityKey::Vertex(_)) => { let EntityKey::Vertex(v) = &r.key else { unreachable!() }; println!("  {kind} #{:x} at {:?}", h.finish() >> 40, body.vertex_points().find(|(k, _)| k == v).map(|(_, p)| (p.x, p.y, p.z))) }
            other => println!("  {kind} #{:x} {other:?}", h.finish() >> 40) }
    }
}
fn redraw(doc: &ProfileDoc, node: RecipeNodeId, v: &[(f64, f64)]) -> ProfileDoc {
    let Some(Node::Profile(p)) = doc.node(node) else { panic!() };
    editor_core::apply(doc, &editor_core::DocEdit::SetProgram { node, loops: vec![editor_core::LoopProgram::polygon(v.iter().copied()).unwrap().into()], ids: p.kept_in_place(), fresh: Vec::new() }, Tol::witness()).unwrap().doc
}
#[test]
fn what_rim_names_when_a_pockets_wall_goes() {
    let square = |x1: f64| [(1.0, 1.0), (x1, 1.0), (x1, 3.0), (1.0, 3.0)];
    let (doc, target) = fixture::prism(ProfileDoc::empty_derived("r1", Tol::witness()), vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)], 4.0);
    let before: Vec<_> = doc.ids();
    let (doc, cutter) = fixture::prism(doc, square(3.0).to_vec(), 4.0);
    let drawn = doc.ids().into_iter().find(|id| !before.contains(id) && matches!(doc.node(*id), Some(Node::Profile(_)))).unwrap();
    let (doc, cutter) = fixture::against(doc, target, cutter, &editor_core::test_support::axes_at([0.0, 0.0, 2.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
    let (doc, cut) = fixture::insert(doc, Node::Subtract { from: target.into(), tool: cutter.into() });
    let ev = eval::<f64>(&doc); println!("{:?}", failures(&ev));
    let body = body_of(&ev, cut);
    let floor = ev.table_at(cut).unwrap().iter().find_map(|(name, e)| match e { Entry::Unique(r) if { let EntityKey::Face(k) = &r.key else { return None }; let m = mean(&body, *k); (m[2] - 2.0).abs() < 1e-9 && out(&body, *k).contains("(0,0,") } => Some(name.clone()), _ => None }).unwrap();
    let (doc, shell) = fixture::insert(doc, Node::shell(cut, fixture::len(0.25), vec![floor]));
    show("the pocket's floor", &doc, shell);
    show("the same, its cutter run out of the block's side", &redraw(&doc, drawn, &square(5.0)), shell);
}
#[test]
fn an_ells_names_through_edits() {
    let ell = |a: f64, l: f64| [(0.0, 0.0), (a, 0.0), (a, 1.5), (1.5, 1.5), (1.5, l), (0.0, l)];
    let (doc, prism) = fixture::prism(ProfileDoc::empty_derived("r1", Tol::witness()), ell(4.0, 4.0).to_vec(), 2.0);
    let drawn = doc.ids().into_iter().find(|id| matches!(doc.node(*id), Some(Node::Profile(_)))).unwrap();
    let open = fixture::fname(prism, fixture::wall(&doc, prism, 2));
    for t in [0.125, 0.25] {
        let (d, shell) = fixture::insert(doc.clone(), Node::shell(prism, fixture::len(t), vec![open.clone()]));
        show(&format!("an L at {t}"), &d, shell);
        show("  longer legs", &redraw(&d, drawn, &ell(5.0, 3.0)), shell);
    }
}
