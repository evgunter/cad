//! Review probe of PR 11215: scenes read from a file.
#![allow(clippy::all, dead_code)]
use crate::fixture::{self, len, on_frame};
use editor_core::names::{EntityKey, Entry};
use editor_core::{Bodies, DocEdit, DocumentId, EvalOptions, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId, ValuePayload, Formula, LoopProgram, ProfileProgram};
use geom_core::Tol;
use std::io::Write;

fn put(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (doc, m) = fixture::step(doc, DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() });
    (doc, m.expect("minted"))
}
fn spelled(r: &[Operand]) -> Bodies<Formula> { Bodies::spelled(r.iter().map(|r| r.clone().into()).collect()) }
fn body_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> Result<Option<topo::Body<f64>>, String> {
    match ev.value(node).map(|v| &v.payload) {
        Some(ValuePayload::Body(b)) => Ok(Some(fixture::in_space(b))),
        Some(ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. })) => Ok(Some(fixture::in_space(body))),
        Some(_) => Ok(None),
        None => Err(match ev.node_error(node) { Some(e) => format!("{}", e.kind), None => format!("{:?}", ev.stand(node)) }),
    }
}
fn perms(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]]; }
    let mut out = Vec::new();
    for p in perms(n - 1) { for i in (0..n).rev() { let mut q = p.clone(); q.insert(i, n - 1); out.push(q); } }
    out.sort(); out
}
fn h(s: &str) -> String { let mut x: u64 = 0xcbf29ce484222325; for b in s.bytes() { x ^= b as u64; x = x.wrapping_mul(0x100000001b3); } format!("{x:016x}") }
fn corners(body: &topo::Body<f64>, entry: &Entry) -> String {
    let cells = match entry { Entry::Unique(c) => std::slice::from_ref(c), Entry::Tied(c) => c.as_slice() };
    let mut out = std::collections::BTreeSet::new();
    for c in cells {
        let vs: Vec<_> = match c.key {
            EntityKey::Vertex(v) => vec![v],
            EntityKey::Edge(e) => { let (a, b) = body.edge_vertices(e).unwrap(); vec![a, b] }
            EntityKey::Face(f) => body.vertices().map(|(v, _)| v).filter(|&v| body.faces_of_vertex(v).unwrap().contains(&f)).collect(),
            _ => vec![],
        };
        let mut s: Vec<String> = vs.into_iter().map(|v| { let p = topo::readback::vertex_point(body, v).unwrap();
            let r = |c: f64| (c * 1e5).round() / 1e5 + 0.0; format!("({} {} {})", r(p.x), r(p.y), r(p.z)) }).collect();
        s.sort(); s.dedup();
        out.insert(s.join(""));
    }
    out.into_iter().collect::<Vec<_>>().join("|")
}
fn scene(line: &str, out: &mut Vec<String>) {
    let full = true;
    let mut it = line.split(';').map(str::trim).filter(|s| !s.is_empty());
    let id = it.next().unwrap();
    let doc = ProfileDoc::empty(DocumentId::derive(&format!("p11215-{id}")), Tol::witness());
    let (doc, prof) = on_frame(doc, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], vec![fixture::square(0.0, 0.0, 1.0)]);
    let (mut doc, root) = put(doc, Node::Extrude { profile: prof.into(), distance: len(1.0), slide: editor_core::straight() });
    let mut hs: Vec<Operand> = Vec::new();
    let mut ns: Vec<RecipeNodeId> = Vec::new();
    let mut permute: Option<(RecipeNodeId, Vec<Operand>)> = None;
    let mut outs = Vec::new();
    let mut vol = None;
    for st in it {
        let w: Vec<&str> = st.split_whitespace().collect();
        let f = |i: usize| w[i].parse::<f64>().unwrap();
        let idx = |i: usize| w[i].parse::<usize>().unwrap();
        let node: RecipeNodeId;
        match w[0] {
            "b" | "r" | "p" | "c" => {
                let (z0, z1, prof);
                if w[0] == "c" {
                    z0 = f(4); z1 = f(5);
                    (doc, prof) = put(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::Circle { centre: [len(f(1)), len(f(2))], radius: len(f(3)) }.into()], ids: Vec::new(), on: None }));
                } else {
                    let pts: Vec<(f64, f64)>;
                    if w[0] == "p" {
                        z0 = f(1); z1 = f(2);
                        pts = w[3..].iter().map(|s| { let (a, b) = s.split_once(',').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).collect();
                    } else {
                        z0 = f(5); z1 = f(6);
                        let raw = [(f(1), f(3)), (f(2), f(3)), (f(2), f(4)), (f(1), f(4))];
                        pts = if w[0] == "r" { let (s, c) = f(7).to_radians().sin_cos(); let (cx, cy) = (f(8), f(9));
                            raw.iter().map(|&(x, y)| (cx + c * (x - cx) - s * (y - cy), cy + s * (x - cx) + c * (y - cy))).collect() } else { raw.to_vec() };
                    }
                    (doc, prof) = on_frame(doc, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], vec![pts]);
                }
                let e;
                (doc, e) = put(doc, Node::Extrude { profile: prof.into(), distance: len(z1 - z0), slide: editor_core::straight() });
                (doc, node) = fixture::slid(doc, root, e, [0.0, 0.0, z0]);
            }
            "asm" | "uni" | "int" => {
                let m: Vec<Operand> = (1..w.len()).map(|i| hs[idx(i)].clone()).collect();
                let members = spelled(&m);
                (doc, node) = put(doc, match w[0] { "asm" => Node::Assemble { members }, "uni" => Node::Union { members }, _ => Node::Intersect { members } });
                if w[0] == "asm" && permute.is_none() { permute = Some((node, m)); }
            }
            "sub" => {
                let m: Vec<Operand> = (2..w.len()).map(|i| hs[idx(i)].clone()).collect();
                (doc, node) = put(doc, Node::Subtract { from: hs[idx(1)].clone().into(), tool: spelled(&m) });
                if m.len() > 1 && permute.is_none() { permute = Some((node, m)); }
            }
            "spl" => {
                let tool = fixture::plane_on(&doc, hs[idx(1)].clone(), [f(2), f(3), f(4)], [f(5), f(6), f(7)]);
                (doc, node) = put(doc, Node::Split { target: hs[idx(1)].clone().into(), tool });
                ns.push(node);
                hs.push(Operand::Var(doc.output(node, 0).unwrap()));
                ns.push(node);
                hs.push(Operand::Var(doc.output(node, 1).unwrap()));
                continue;
            }
            "out" => { outs.push(idx(1)); continue; }
            "vol" => { vol = Some(idx(1)); continue; }
            other => panic!("statement {other}"),
        }
        ns.push(node);
        hs.push(node.into());
    }
    let orders: Vec<Vec<usize>> = match &permute { Some((_, m)) => perms(m.len()), None => vec![vec![]] };
    for (k, o) in orders.iter().enumerate() {
        let d = match &permute {
            Some((n, m)) if k > 0 => fixture::step(doc.clone(), DocEdit::SetMembers { node: *n, members: spelled(&o.iter().map(|&i| m[i].clone()).collect::<Vec<_>>()) }).0,
            _ => doc.clone(),
        };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut lines = Vec::new();
            let ev = fixture::run(&d, &EvalOptions::default());
            let v = |n: usize| -> String { match body_of(&ev, ns[n]) { Ok(Some(b)) => match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume("v", &crate::corpus::finished_of(&ev, ns[n]), Tol::witness()).volume)) { Ok(v) => { let _ = b; format!("{v:.9}") }, Err(_) => "?".into() }, Ok(None) => "-".into(), Err(_) => "err".into() } };
            let want = vol.map(|n| v(n)).unwrap_or("-".into());
            for &o in &outs {
                match body_of(&ev, ns[o]) {
                    Err(e) => lines.push(format!("S\t{id}\t{k}\t{o}\tREFUSE\t{}\t{want}", e.replace(['\n', '\t'], " "))),
                    Ok(b) => {
                        let mut rows = Vec::new();
                        for (ti, t) in fixture::tables(&ev, ns[o]).into_iter().enumerate() {
                            for (name, entry) in t.iter() {
                                let s = format!("{name:?}");
                                let at = b.as_ref().map(|b| corners(b, entry)).unwrap_or_default();
                                let tie = matches!(entry, Entry::Tied(_));
                                rows.push(format!("{ti}\t{:?}\t{}{}\t{at}", name.kind, if full { s.clone() } else { h(&s) }, if tie { "T" } else { "" }));
                            }
                        }
                        rows.sort();
                        lines.push(format!("S\t{id}\t{k}\t{o}\tOK\t{}\t{want}\t{}", v(o), h(&rows.join("\n"))));
                        for r in rows { lines.push(format!("N\t{id}\t{k}\t{o}\t{r}")); }
                    }
                }
            }
            lines
        }));
        match r {
            Ok(l) => out.extend(l),
            Err(e) => { let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or("?".into()); out.push(format!("S\t{id}\t{k}\t-\tPANIC\t{}\t-", m.replace(['\n', '\t'], " "))); }
        }
    }
}

/// A row's name, without what the document's own text puts in its ids.
fn bare(row: &str) -> String {
    let mut out = String::new(); let mut rest = row;
    while let Some(i) = rest.find("digest: ") { out += &rest[..i]; rest = rest[i + 8..].trim_start_matches(|c: char| c.is_ascii_digit()); }
    out + rest
}
/// By order of the parts: the refusal, or the cut's names.
fn read(line: &str) -> std::collections::BTreeMap<String, Result<Vec<String>, String>> {
    let mut out = Vec::new(); scene(line, &mut out);
    let mut by = std::collections::BTreeMap::new();
    for l in &out { let w: Vec<&str> = l.split('\t').collect();
        if w[0] == "S" { by.insert(w[2].to_owned(), if w[4] == "OK" { Ok(vec![]) } else { Err(w[5].to_owned()) }); }
        else if let Some(Ok(v)) = by.get_mut(w[2]) { v.push(bare(&format!("{} {}", w[5], w[6]))); } }
    for v in by.values_mut().flatten() { v.sort(); }
    by
}
fn near_far(seed: u64) {
    use test_utils::fuzz::Rng;
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
        let mut rng = Rng::from_seed(seed);
        let (mut docs, mut cuts, mut same, mut moved, mut refused, mut one, mut other) = (0, 0, 0, 0, 0, 0, 0);
        let mut kinds = std::collections::BTreeMap::<String, [usize; 3]>::new();
        let start = std::time::Instant::now();
        while start.elapsed().as_secs() < 900 && docs < 400 {
            let q = |rng: &mut Rng, a: f64, n: usize| a + 0.25 * rng.below(n) as f64;
            let z = |rng: &mut Rng| { let a = 0.25 * rng.below(4) as f64; (a, a + 0.25 * (1 + rng.below(4 - (a * 4.0) as usize)) as f64) };
            let (y0, y1) = [(0.0, 1.0), (0.0, 0.75), (-0.25, 1.0)][rng.below(3)];
            let bar = format!("b 0 3 {y0} {y1} 0 1");
            let mut parts = vec![bar]; let mut kind = Vec::new();
            for _ in 0..1 + rng.below(2) {
                let (z0, z1) = z(&mut rng);
                let k = rng.below(4);
                // Each has its box from x = 2, and its material past 2.2 where y < 0.5.
                parts.push(match k {
                    0 => format!("p {z0} {z1} 2,3 2.6,{0} 4,{0} 4,3", [0.0, 0.25, -0.5][rng.below(3)]),
                    1 => format!("p {z0} {z1} 2,{0} 3,{1} 4,{0}", q(&mut rng, 1.5, 4), [0.0, 0.25, -0.25][rng.below(3)]),
                    2 => format!("c 3 {} 1 {z0} {z1}", [1.2, 1.25, 1.5][rng.below(3)]),
                    _ => format!("p {z0} {z1} 2,2 2,1.5 2.5,{0} 3.5,{0} 3.5,2", [0.0, 0.25][rng.below(2)]),
                });
                kind.push(["wedge", "triangle", "rod", "hook"][k]);
            }
            kind.sort(); let kind = kind.join("+");
            let n = parts.len(); let idx = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
            let (h, b) = ([0.5, 0.4, 0.25][rng.below(3)], [-0.5, 0.0, 0.5][rng.below(3)]);
            let nth = docs;
            let of = |x: f64| format!("nf_{seed}_{nth}; b -1 {x} -0.6 {h} {b} 1.5; {}; asm {idx}; sub 0 {}; out {}", parts.join("; "), n + 1, n + 2);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (read(&of(1.999)), read(&of(2.001)))));
            docs += 1;
            let Ok((far, near)) = r else { println!("@@NF PANIC {}", of(2.001)); continue };
            let row = kinds.entry(kind).or_default();
            let first = far.values().find_map(|r| r.as_ref().ok());
            for (k, f) in &far { cuts += 1; match (f, near.get(k)) {
                (Ok(f), Some(Ok(g))) => { if f == g { same += 1; row[0] += 1 } else { moved += 1; row[1] += 1;
                    if moved < 12 { let d: Vec<_> = f.iter().filter(|x| !g.contains(x)).collect(); println!("@@NF MOVED order {k} {} of {}: {} :: {}", d.len(), f.len(), of(2.001), d.first().map(|s| s.chars().take(600).collect::<String>()).unwrap_or_default()); } }
                    if first != Some(f) { other += 1; } }
                (Err(_), Some(Err(_))) => { refused += 1; row[2] += 1 }
                (f, g) => { one += 1; if one < 12 { println!("@@NF ONE order {k} far {} near {}: {}", f.as_ref().err().map_or("builds".into(), |e| e.chars().take(200).collect::<String>()), g.and_then(|g| g.as_ref().err()).map_or("builds".into(), |e| e.chars().take(200).collect::<String>()), of(2.001)); } }
            } }
        }
        println!("@@NF SUM seed {seed}: docs {docs} cuts {cuts} alike {same} moved {moved} refused both {refused} one side {one}; far names by order differ {other}; [alike, moved, refused] {kinds:?}");
    }).unwrap().join().unwrap();
    panic!("printed");
}
#[test]
fn near_far_1() { near_far(1) }
#[test]
fn near_far_2() { near_far(2) }
#[test]
fn near_far_3() { near_far(3) }
#[test]
fn near_far_4() { near_far(4) }
