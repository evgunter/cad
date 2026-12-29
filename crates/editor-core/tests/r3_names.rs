//! Review probe: which face `Rim` names before and after one edit.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, dead_code, unused)]
use crate::{corpus, fixture};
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
        let kind = match name.path.last() { Some(RoleSeg::Rim(_)) => "Rim", Some(RoleSeg::HoleRim { .. }) => "HoleRim", Some(RoleSeg::RimStrip(_)) => "RimStrip", Some(RoleSeg::WallEnd(_)) => "WallEnd", Some(RoleSeg::RimCrossing { .. }) => "RimCrossing", _ => continue };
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

use editor_core::resolve::{RunCtx, resolve, resolve_with_prior};
fn asked(what: &str, (a, sa): (&ProfileDoc, RecipeNodeId), b: &ProfileDoc, name: StableName) {
    let (ea, eb) = (eval::<f64>(a), eval::<f64>(b));
    let at = fixture::out(a, sa);
    let (prior, new) = (RunCtx { doc: a, eval: &ea }, RunCtx { doc: b, eval: &eb });
    println!("{what}: before {:.300}", format!("{:?}", resolve(prior, at, &name)));
    println!("{what}: after  {:.300}", format!("{:?}", resolve_with_prior(new, prior, at, &name)));
}
/// A block bored through by the pocket's near wall, and the pocket's near
/// wall moved in from outside the block to just short of the bore.
#[test]
fn a_pocket_with_a_bore_moved_in() {
    let pocket = |y: f64| [(2.0, y), (4.0, y), (4.0, 3.0), (2.0, 3.0)];
    let block = Node::Profile(editor_core::ProfileProgram { loops: vec![
        editor_core::LoopProgram::polygon([(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (0.0, 4.0)]).unwrap().into(),
        editor_core::LoopProgram::polygon([(2.9, 1.05), (3.2, 1.05), (3.2, 1.4), (2.9, 1.4)]).unwrap().into()], ids: Vec::new(), on: None });
    let mut r = corpus::Recorder::new();
    let p = r.insert(block);
    let block = r.insert(Node::Extrude { profile: p.into(), distance: fixture::len(3.0), slide: editor_core::straight() });
    let drawn = r.insert(Node::Profile(editor_core::ProfileProgram { loops: vec![editor_core::LoopProgram::polygon(pocket(-1.0)).unwrap().into()], ids: Vec::new(), on: None }));
    let tool = r.insert(Node::Extrude { profile: drawn.into(), distance: fixture::len(3.0), slide: editor_core::straight() });
    let tool = r.against(block, tool, &geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, 1.0)).unwrap());
    let cut = r.insert(Node::Subtract { from: block.into(), tool: tool.into() });
    let ev = eval::<f64>(&r.doc); println!("{:?}", failures(&ev));
    let body = body_of(&ev, cut);
    let floor = body.faces().map(|(f, _)| f).find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame }) if frame.axis().z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-9)).unwrap();
    let floor = ev.table_at(cut).unwrap().name_of(&editor_core::names::EntityRef { body: 0, key: EntityKey::Face(floor) }).unwrap().clone();
    let shell = r.insert(Node::shell(cut, fixture::len(0.125), vec![floor.clone()]));
    let after = redraw(&r.doc, drawn, &pocket(1.0));
    let far = redraw(&r.doc, drawn, &pocket(0.5));
    show("broken out through the side", &r.doc, shell);
    show("the near wall at y = 0.5", &far, shell);
    show("the near wall at y = 1.0, 0.05 from the bore", &after, shell);
    let rim = fixture::fname(shell, RoleSeg::Rim(floor.clone().into()));
    asked("Rim(floor), out to 1.0", (&r.doc, shell), &after, rim.clone());
    asked("Rim(floor), out to 0.5", (&r.doc, shell), &far, rim);
    let hole = fixture::fname(shell, RoleSeg::HoleRim { of: floor.into(), hole: 0 });
    asked("HoleRim(floor), 0.5 to 1.0", (&far, shell), &after, hole);
    panic!("printed");
}
