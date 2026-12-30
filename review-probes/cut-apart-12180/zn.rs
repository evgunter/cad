//! Reviewer's harness: documents read from a file, every name with where it stands.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused_imports, missing_docs)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
use crate::blocks::{failure, run};
use crate::fixture::{ang, axes_at, in_world, insert, len, len2, scl, table};
use editor_core::names::{EntityKey, Entry};
use editor_core::{Bodies, BodyRead, Dimension, Formula, LoopProgram, Node, Pose2Def, ProfileDoc, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, SketchAxis};
use geom_core::Tol;
use std::collections::BTreeMap;

fn chain(pts: &[(f64, f64, f64)]) -> LoopProgram<Formula> {
    let mut steps = vec![ProgramStep::Start(len2([pts[0].0, pts[0].1]))];
    for (k, &(_, _, b)) in pts.iter().enumerate() {
        let target = if k + 1 == pts.len() { ProgramTarget::Start } else { ProgramTarget::Point(len2([pts[k + 1].0, pts[k + 1].1])) };
        steps.push(if b == 0.0 { ProgramStep::LineTo(target) } else { ProgramStep::ArcTo(ProgramArcData::Bulge { target, b: scl(b) }) });
    }
    LoopProgram::Chain(steps)
}
/// The mesh, and how many faces its triangles leave in more than one piece (joined through edges).
fn meshed(body: &topo::AtRestBody<f64>) -> String {
    let counts = format!("F{} E{} V{}", body.faces().count(), body.edges().count(), body.vertices().count());
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mesh::tessellate(body, 1e-2, Tol::witness()))) {
        Err(_) => format!("{counts} MESHPANIC"),
        Ok(Err(e)) => format!("{counts} NOMESH {}", format!("{e:?}").chars().take(160).collect::<String>()),
        Ok(Ok(m)) => {
            let mut apart = 0;
            for p in &m.patches {
                let t = &p.triangles; let n = t.len(); let mut root: Vec<usize> = (0..n).collect();
                fn find(r: &mut Vec<usize>, mut i: usize) -> usize { while r[i] != i { r[i] = r[r[i]]; i = r[i]; } i }
                let mut by: BTreeMap<_, usize> = BTreeMap::new();
                for (i, tri) in t.iter().enumerate() { for k in 0..3 { let (u, v) = (tri[k], tri[(k + 1) % 3]); let e = if u < v { (u, v) } else { (v, u) }; if let Some(&j) = by.get(&e) { let (x, y) = (find(&mut root, i), find(&mut root, j)); root[x] = y; } else { by.insert(e, i); } } }
                let mut roots: Vec<usize> = (0..n).map(|i| find(&mut root, i)).collect(); roots.sort_unstable(); roots.dedup(); if roots.len() != 1 { apart += 1; }
            }
            format!("{counts} meshvol={:.4} check={} apart={apart}", mesh::validate::signed_volume(&m), mesh::validate::check_mesh(&m).map_or_else(|e| format!("{e:?}").chars().take(100).collect::<String>(), |()| "ok".into()))
        }
    }
}
fn scene(name: &str, lines: &[String]) {
    let mut doc = ProfileDoc::empty_derived("reviewed", Tol::witness());
    let mut ids: BTreeMap<String, RecipeNodeId> = BTreeMap::new();
    let mut minted: Vec<RecipeNodeId> = Vec::new();
    let mut asks: Vec<String> = Vec::new();
    for l in lines {
        let w: Vec<&str> = l.split_whitespace().collect();
        let f = |i: usize| -> f64 { w[i].parse().unwrap() };
        let at = |i: usize| axes_at([f(i), f(i + 1), f(i + 2)], [f(i + 3), f(i + 4), f(i + 5)], [f(i + 6), f(i + 7), f(i + 8)]);
        let members = |from: usize| Bodies::spelled(w[from..].iter().map(|m| ids[*m].into()).collect());
        let solid = |doc: ProfileDoc, minted: &mut Vec<RecipeNodeId>, section: LoopProgram<Formula>, h: Option<f64>, at: &geom_core::RigidMotion<f64>| {
            let mut profile = fixture::desc(Vec::new());
            profile.loops = vec![section.into()];
            let (d, p) = insert(doc, Node::Profile(profile));
            let (d, body) = match h {
                Some(h) => insert(d, Node::Extrude { profile: p.into(), distance: len(h), slide: editor_core::straight() }),
                None => insert(d, Node::Revolve { profile: p.into(), axis: Pose2Def::moved(SketchAxis::Y, [len(0.0), len(0.0)], Formula::zero(Dimension::Angle)).into(), angle: ang(core::f64::consts::TAU) }),
            };
            let read = if h.is_none() { fixture::body_read(&d, body.into()) } else { body.into() };
            let (d, placed) = in_world(d, read, at);
            minted.extend([p, body, placed]);
            (d, placed)
        };
        let (d, id) = match w[0] {
            // rod id frame(9) r h
            "rod" => solid(doc, &mut minted, LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: len(f(11)) }, Some(f(12)), &at(2)),
            // torus id frame(9) R r : about the frame's y axis
            "torus" => solid(doc, &mut minted, LoopProgram::Circle { centre: [len(f(11)), len(0.0)], radius: len(f(12)) }, None, &at(2)),
            // arcs id frame(9) h r deg deg .. : a circle in arcs of these angles, each joint said smooth
            "arcs" => {
                let r = f(12);
                let ds: Vec<f64> = w[13..].iter().map(|d| d.parse::<f64>().unwrap()).collect();
                let mut steps = vec![ProgramStep::Start(len2([r, 0.0]))];
                let mut a = 0.0f64;
                for (k, d) in ds.iter().enumerate() {
                    a += d;
                    let (s, c) = a.to_radians().sin_cos();
                    let target = if k + 1 == ds.len() { ProgramTarget::StartArriving } else { ProgramTarget::Point(len2([r * c, r * s])) };
                    if k == 0 { steps.push(ProgramStep::ArcTo(ProgramArcData::Bulge { target, b: scl((d / 4.0).to_radians().tan()) })); } else { steps.push(ProgramStep::Tangent); steps.push(ProgramStep::ArcTo(ProgramArcData::End { target })); }
                }
                solid(doc, &mut minted, LoopProgram::Chain(steps), Some(f(11)), &at(2))
            }
            // ext id frame(9) h x,y,b ...      rev id frame(9) x,y,b ...
            "ext" | "rev" => {
                let first = if w[0] == "ext" { 12 } else { 11 };
                let pts: Vec<(f64, f64, f64)> = w[first..].iter().map(|p| { let v: Vec<f64> = p.split(',').map(|c| c.parse().unwrap()).collect(); (v[0], v[1], v[2]) }).collect();
                solid(doc, &mut minted, chain(&pts), (w[0] == "ext").then(|| f(11)), &at(2))
            }
            "I" => { let m = members(2); let (d, n) = insert(doc, Node::Intersect { members: m }); minted.push(n); (d, n) }
            // A id parts.. : an assembly of the parts, a cut's tool or a body
            "A" => { let m = members(2); let (d, n) = insert(doc, Node::Assemble { members: m }); minted.push(n); (d, n) }
            "U" => { let m = members(2); let (d, n) = insert(doc, Node::Union { members: m }); minted.push(n); (d, n) }
            "S" => { let m = members(3); let from = BodyRead::plain(ids[w[2]]); let (d, n) = insert(doc, Node::Subtract { from, tool: m }); minted.push(n); (d, n) }
            // P id target ox oy oz nx ny nz : split by a plane
            "P" => { let tool = fixture::plane_on(&doc, ids[w[2]], [f(3), f(4), f(5)], [f(6), f(7), f(8)]); let (d, n) = insert(doc, Node::Split { target: ids[w[2]].into(), tool }); minted.push(n); (d, n) }
            // F id target r p(3) q(3) : fillet the edges from p to q
            "F" => {
                let ev = run(&doc);
                if ev.value(ids[w[2]]).is_none() { println!("X\t{name}\t{}\tupstream of the fillet", w[1]); continue; }
                let body = corpus::body_of(&ev, ids[w[2]]);
                let near = |v, k: usize| { let p = topo::readback::vertex_point(&body, v).unwrap(); (p.x - f(k)).abs().max((p.y - f(k + 1)).abs()).max((p.z - f(k + 2)).abs()) < 1e-9 };
                let names: Vec<_> = table(&ev, ids[w[2]]).iter().filter_map(|(n, e)| match e { Entry::Unique(e) => match e.key { EntityKey::Edge(e) => { let (a, b) = body.edge_vertices(e).unwrap(); ((near(a, 4) && near(b, 7)) || (near(a, 7) && near(b, 4))).then(|| n.clone()) } _ => None }, _ => None }).collect();
                if names.is_empty() { println!("X\t{name}\t{}\tno such edge alone", w[1]); continue; }
                let (d, n) = insert(doc, Node::Fillet { radius: len(f(3)), selection: editor_core::Operand::select(ids[w[2]], names) });
                minted.push(n); (d, n)
            }
            other => panic!("line {other}"),
        };
        doc = d;
        ids.insert(w[1].into(), id);
        if w[1].starts_with('=') { asks.push(w[1].into()); }
    }
    let ev = run(&doc);
    if std::env::var("PROBE_SAVE").is_ok() {
        let back = editor_core::load(&editor_core::save(&doc, Tol::witness()).unwrap(), Tol::witness()).unwrap();
        let again = run(&back);
        for a in &asks { let id = ids[a]; let same = match (ev.value(id).is_some(), again.value(id).is_some()) { (true, true) => table(&ev, id).iter().map(|(n, e)| format!("{n}{e:?}")).eq(table(&again, id).iter().map(|(n, e)| format!("{n}{e:?}"))), (x, y) => x == y }; println!("V\t{name}\t{a}\tdoc={} names={same}", back.bit_eq(&doc)); }
    }
    let spelled: Vec<(String, String)> = minted.iter().enumerate().map(|(k, n)| (n.to_string(), format!("<{k}>"))).collect();
    let clean = |mut s: String| { for (from, to) in &spelled { s = s.replace(from.as_str(), to); } s.replace(['\n', '\t'], " ") };
    if std::env::var("PROBE_KERNEL").is_ok() {
        for l in lines.iter().filter(|l| l.starts_with("U ")) {
            let w: Vec<&str> = l.split_whitespace().collect();
            let mut acc = topo::test_support::finished(name, corpus::body_of(&ev, ids[w[2]]).clone(), Tol::witness());
            for m in &w[3..] {
                let b = topo::test_support::finished(name, corpus::body_of(&ev, ids[*m]).clone(), Tol::witness());
                match topo::boolean_op_with(topo::BooleanOp::Union, &acc, &b, topo::SweepStrategy::Realized, Tol::witness()) {
                    Ok(topo::BooleanResult::Body(made)) => {
                        let mut vs: Vec<String> = made.body.vertices().map(|(v, _)| { let p = topo::readback::vertex_point(&made.body, v).unwrap(); let es = made.body.edges_of_vertex(v).unwrap(); format!("{v:?} {:.4},{:.4},{:.4} [{}]", p.x, p.y, p.z, es.iter().map(|e| format!("{e:?}{}", if made.naming.seam_edges.contains(e) { "s" } else { "" })).collect::<Vec<_>>().join(" ")) }).collect();
                        vs.sort_by(|a, b| a.split_whitespace().nth(1).cmp(&b.split_whitespace().nth(1)));
                        println!("K\t{name}\t{}\t+{m} F{} E{} V{}\n  {}", w[1], made.body.faces().count(), made.body.edges().count(), made.body.vertices().count(), vs.join("\n  "));
                        acc = made.body;
                    }
                    Ok(_) => { println!("K empty"); break; }
                    Err(e) => { println!("K refused {e}"); break; }
                }
            }
        }
    }
    for a in asks {
        let id = ids[&a];
        if ev.value(id).is_none() {
            let own = failure(&ev, id).map_or_else(|| minted.iter().find_map(|&n| failure(&ev, n)).map_or_else(|| "upstream".to_owned(), |e| format!("upstream: {e}")), |e| e.to_string());
            println!("X\t{name}\t{a}\t{}", clean(own).chars().take(600).collect::<String>());
            continue;
        }
        if matches!(ev.value(id).map(|v| &v.payload), Some(editor_core::ValuePayload::Boolean(editor_core::BooleanValue::Empty { .. }))) { println!("X\t{name}\t{a}\tempty"); continue; }
        if let Some(editor_core::ValuePayload::Split { above, below }) = ev.value(id).map(|v| &v.payload) {
            for (side, part) in [("above", above), ("below", below)] {
                match part { editor_core::SplitSide::Empty => println!("Y\t{name}\t{a}\t{side} empty"),
                    editor_core::SplitSide::Body(b) => { let fin = b.holding().finished(Tol::witness()); match fin { Ok(fin) => println!("Y\t{name}\t{a}\t{side} {}", meshed(&fin)), Err(e) => println!("Y\t{name}\t{a}\t{side} unfinished {}", format!("{e:?}").chars().take(200).collect::<String>()) } } }
            }
            continue;
        }
        let body = corpus::body_of(&ev, id);
        let pt = |v| { let p = topo::readback::vertex_point(&body, v).unwrap(); format!("{:.6},{:.6},{:.6}", p.x + 0.0, p.y + 0.0, p.z + 0.0).replace("-0.000000", "0.000000") };
        let geo = topo::validate_geometric(&body, Tol::witness()).is_ok();
        let vol = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let s = topo::test_support::finished(name, body.clone(), Tol::witness()); topo::test_support::pinned_volume(name, &s, Tol::witness()).volume })).unwrap_or(f64::NAN);
        if std::env::var("PROBE_RECORDS").is_ok() {
            // Each contact record: where its two cells stand, and the member cells that the decision behind it names.
            let value = ev.value(id).unwrap();
            let cell = |c: topo::Cell| -> String { let mut p: Vec<String> = match c {
                topo::Cell::Vertex(v) => vec![pt(v)],
                topo::Cell::Edge(e) => { let (s, t) = body.edge_vertices(e).unwrap(); vec![pt(s), pt(t)] }
                topo::Cell::Face(f) => fixture::face_vertices(&body, f).into_iter().map(&pt).collect(),
            }; p.sort(); format!("{}[{}]", match c { topo::Cell::Vertex(_) => "V", topo::Cell::Edge(_) => "E", topo::Cell::Face(_) => "F" }, p.join(" ")) };
            let mut rows: Vec<String> = value.contacts().rows().iter().map(|r| {
                let mut at: Vec<String> = r.record.cells().into_iter().map(&cell).collect(); at.sort();
                let mut cites: Vec<String> = r.cites.iter().map(|b| match b {
                    topo::Backing::Decided(k) => { let c = &value.coincidences[k as usize]; let mut n: Vec<String> = c.cells.iter().map(|c| match c { editor_core::NamedCell::Entity { name, .. } => clean(name.to_string()), other => clean(format!("{other:?}")) }).collect(); n.sort(); format!("{:?} [{}]", c.relation, n.join(" / ")).split("margin").next().unwrap().to_owned() }
                    other => clean(format!("{other:?}")),
                }).collect(); cites.sort();
                format!("{}\t{}", at.join(" ~ "), cites.join(" & "))
            }).collect();
            rows.sort();
            for r in rows { println!("R\t{name}\t{a}\t{r}"); }
        }
        println!("C\t{name}\t{a}\t{}", std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| meshed(&corpus::finished_of(&ev, id)))).unwrap_or_else(|_| "MESHPANIC".into()));
        println!("B\t{name}\t{a}\tvol={vol:.8} F{} E{} V{} geo={geo}", body.faces().count(), body.edges().count(), body.vertices().count());
        for (n, entry) in table(&ev, id).iter() {
            let (es, how) = match entry { Entry::Unique(e) => (std::slice::from_ref(e), "one"), Entry::Tied(es) => (es.as_slice(), "tied") };
            let mut stands: Vec<String> = es.iter().map(|e| {
                let (k, mut p) = match e.key {
                    EntityKey::Vertex(v) => ("V", vec![pt(v)]),
                    EntityKey::Edge(e) => { let (s, t) = body.edge_vertices(e).unwrap(); ("E", vec![pt(s), pt(t)]) }
                    EntityKey::Face(f) => ("F", fixture::face_vertices(&body, f).into_iter().map(&pt).collect()),
                    EntityKey::Body => ("S", vec![]),
                };
                p.sort();
                format!("{k}[{}]", p.join(" "))
            }).collect();
            stands.sort();
            println!("N\t{name}\t{a}\t{how}\t{}\t{}", clean(n.to_string()), stands.join("|"));
        }
    }
}
fn main() {
    let text = std::fs::read_to_string(std::env::var("PROBE_FILE").unwrap()).unwrap();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(n) = l.strip_prefix("scene ") { out.push((n.into(), Vec::new())) } else { out.last_mut().unwrap().1.push(l.into()) }
    }
    let (i, n) = std::env::var("PROBE_SHARD").ok().and_then(|s| s.split_once('/').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((0usize, 1usize));
    std::panic::set_hook(Box::new(|_| {}));
    for (_, (name, lines)) in out.into_iter().enumerate().filter(|(k, _)| k % n == i) {
        println!("BEGIN\t{name}");
        let r = std::thread::Builder::new().stack_size(64 << 20).spawn({ let (name, lines) = (name.clone(), lines); move || scene(&name, &lines) }).unwrap().join();
        if let Err(e) = r {
            let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
            println!("P\t{name}\t{}", m.replace(['\n', '\t'], " ").chars().take(500).collect::<String>());
        }
    }
}
