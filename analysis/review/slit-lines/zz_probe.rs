//! Review probe: shapes from a text file, every member order, one line per face.
#![allow(dead_code, unused, clippy::all, unreachable_pub)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
mod emit_shared_rim_several { pub(crate) fn permutations(items: &[usize]) -> Vec<Vec<usize>> { crate::perms(items) } }

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use blocks::{failure, run};
use corpus::body_of;
use editor_core::*;
use editor_core::names::{EntityKey, Entry, Qualifier};
use fixture::*;
use geom_core::Tol;

pub fn perms(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() <= 1 { return vec![items.to_vec()]; }
    let mut out = vec![];
    for (i, &h) in items.iter().enumerate() {
        let mut r = items.to_vec(); r.remove(i);
        for mut t in perms(&r) { t.insert(0, h); out.push(t); }
    }
    out
}

#[derive(Clone, Debug)]
enum E { M(String), N(char, Vec<E>) }
fn parse(s: &[u8], i: &mut usize) -> E {
    if matches!(s[*i], b'U' | b'I' | b'D' | b'M') && s.get(*i + 1) == Some(&b'(') {
        let c = s[*i] as char; *i += 2; let mut v = vec![];
        loop { v.push(parse(s, i)); let t = s[*i]; *i += 1; if t == b')' { break; } }
        return E::N(c, v);
    }
    let st = *i; while *i < s.len() && !matches!(s[*i], b',' | b')') { *i += 1; }
    E::M(String::from_utf8(s[st..*i].to_vec()).unwrap())
}
/// Every order of every U and I node (a D's tools too).
fn orders(e: &E) -> Vec<E> {
    match e {
        E::M(_) => vec![e.clone()],
        E::N(c, v) => {
            let kids: Vec<Vec<E>> = v.iter().map(orders).collect();
            let mut prod: Vec<Vec<E>> = vec![vec![]];
            for k in &kids { prod = prod.into_iter().flat_map(|p| k.iter().map(move |x| { let mut q = p.clone(); q.push(x.clone()); q })).collect(); }
            let ps: Vec<Vec<usize>> = if *c == 'M' { perms(&(1..v.len()).collect::<Vec<_>>()).into_iter().map(|mut t| { t.insert(0, 0); t }).collect() } else if *c == 'D' { vec![(0..v.len()).collect()] } else { perms(&(0..v.len()).collect::<Vec<_>>()) };
            prod.iter().flat_map(|p| ps.iter().map(move |o| E::N(*c, o.iter().map(|&i| p[i].clone()).collect()))).collect()
        }
    }
}
fn show(e: &E) -> String { match e { E::M(m) => m.clone(), E::N(c, v) => format!("{c}({})", v.iter().map(show).collect::<Vec<_>>().join(",")) } }
fn build(doc: ProfileDoc, e: &E, ids: &BTreeMap<String, RecipeNodeId>) -> (ProfileDoc, RecipeNodeId) {
    match e {
        E::M(m) => (doc, ids[m]),
        E::N(c, v) => {
            let mut doc = doc; let mut k = vec![];
            for x in v { let (d, i) = build(doc, x, ids); doc = d; k.push(i); }
            let set = |k: &[RecipeNodeId]| Bodies::spelled(k.iter().map(|&m| m.into()).collect());
            match c {
                'U' => union_over(doc, &k),
                'M' => insert(doc, Node::Subtract { from: k[0].into(), tool: set(&k[1..]) }),
                'I' => insert(doc, Node::Intersect { members: set(&k) }),
                _ => { let mut a = k[0]; for &t in &k[1..] { let (d, i) = insert(doc, Node::Subtract { from: a.into(), tool: t.into() }); doc = d; a = i; } (doc, a) }
            }
        }
    }
}
fn nums(s: &str) -> Vec<f64> { s.split(',').map(|x| x.parse().unwrap_or_else(|_| panic!("{x}"))).collect() }
fn member(doc: ProfileDoc, root: RecipeNodeId, spec: &str) -> (ProfileDoc, RecipeNodeId) {
    // o/u/v/dz/loop|loop
    let p: Vec<&str> = spec.split('/').collect();
    let a3 = |s: &str| { let v = nums(s); [v[0], v[1], v[2]] };
    let at = axes_at(a3(p[0]), a3(p[1]), a3(p[2]));
    let prof = match p[4].strip_prefix("c:") {
        Some(c) => { let c = nums(c); circle_profile(c[0], c[1], c[2]) }
        None => desc(p[4].split('|').map(|l| l.split(' ').filter(|x| !x.is_empty()).map(|q| { let v = nums(q); (v[0], v[1]) }).collect()).collect()),
    };
    let (doc, pr) = insert(doc, Node::Profile(prof));
    let (doc, ex) = insert(doc, Node::Extrude { profile: pr.into(), distance: len(p[3].parse().unwrap()), slide: editor_core::straight() });
    against(doc, root, ex, &at)
}
fn circle_profile(x: f64, y: f64, r: f64) -> ProfileProgram<Formula> {
    let mut d = desc(vec![vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]]);
    d.loops = vec![LoopProgram::Circle { centre: [len(x), len(y)], radius: len(r) }];
    d
}
fn plane(ev: &Evaluation<f64>, node: RecipeNodeId, of: &StableName) -> String {
    let key = match table(ev, node).lookup(of) { Some(Entry::Unique(e)) => e.key, Some(Entry::Tied(es)) => es[0].key, None => return "?gone".into() };
    let EntityKey::Face(f) = key else { return "?kind".into() };
    let body = body_of(ev, node);
    let topo::Surface::Plane { frame, .. } = body.face_surface(f).unwrap() else { return "curved".into() };
    let (n, o) = (frame.axis().to_array(), frame.origin().to_array());
    for (i, a) in ["x", "y", "z"].into_iter().enumerate() { if (n[i].abs() - 1.0).abs() < 1e-9 { return format!("{a}={:.3}", o[i]); } }
    let d = n[0] * o[0] + n[1] * o[1] + n[2] * o[2];
    format!("s[{:.3} {:.3} {:.3} {:.3}]", n[0], n[1], n[2], d)
}
fn lab(ev: &Evaluation<f64>, doc: &ProfileDoc, ls: &BTreeMap<RecipeNodeId, String>, n: &StableName) -> String {
    if let Some(RoleSeg::Fragment(q)) = n.path.last() && n.path.len() > 1 {
        let mut p = n.clone(); p.path.pop();
        let w = match q { Qualifier::Borders(ws) => { let mut v: Vec<_> = ws.iter().map(|w| lab(ev, doc, ls, w)).collect(); v.sort(); v.join(" ") } q => format!("{q:?}") };
        return format!("{}{{{w}}}", lab(ev, doc, ls, &p));
    }
    match n.path.as_slice() {
        [RoleSeg::From { read, of }] => match doc.defined_by(*read).map(|(m, _)| m).filter(|m| ls.contains_key(m)) {
            Some(m) => format!("{}:{}", ls[&m], plane(ev, m, of)),
            None => lab(ev, doc, ls, of),
        },
        [RoleSeg::Merged(set)] => { let mut v: Vec<_> = set.iter().map(|c| lab(ev, doc, ls, c)).collect(); v.sort(); v.join("+") }
        _ => match ls.keys().copied().find(|&id| id == n.node || matches!(doc.node(id), Some(Node::Place { source, .. }) if doc.operation_of(source.read) == Some(n.node))) {
            Some(at) => format!("{}:{}", ls[&at], plane(ev, at, n)),
            None => "?".into(),
        },
    }
}
fn one(line: &str) -> String {
    let mut f = line.split(';').map(str::trim);
    let (name, mems, ex) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
    let doc = ProfileDoc::empty_derived("probe", Tol::witness());
    let (mut doc, root) = blocks::block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let mut ids = BTreeMap::new(); let mut ls = BTreeMap::new();
    for m in mems.split('&') { let (l, s) = m.trim().split_once('=').unwrap(); let (d, i) = member(doc, root, s.trim()); doc = d; ids.insert(l.to_string(), i); ls.insert(i, l.to_string()); }
    let e = parse(ex.replace(' ', "").as_bytes(), &mut 0);
    let cap: usize = std::env::var("CAP").ok().and_then(|c| c.parse().ok()).unwrap_or(120);
    let mut os = if std::env::var("ONLY").is_ok() { vec![e.clone()] } else { orders(&e) }; let step = os.len().div_ceil(cap); os = os.into_iter().step_by(step).collect();
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for o in &os {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (d, n) = build(doc.clone(), o, &ids);
            let ev = run(&d);
            if let Some(why) = failure(&ev, n) { let t = format!("{why}"); let dbg = format!("{why:?}"); return format!("REFUSED {} // {}", t.replace('\n', " ").chars().take(260).collect::<String>(), dbg.chars().take(300).collect::<String>()); }
            if ev.value(n).is_none() { return "REFUSED upstream".into(); }
            let body = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body_of(&ev, n))) { Ok(b) => b, Err(_) => return "NOBODY".into() };
            let mut rows = vec![];
            for (nm, en) in table(&ev, n).iter() {
                if nm.kind != EntityKind::Face { continue; }
                let es: Vec<_> = match en { Entry::Unique(e) => vec![*e], Entry::Tied(es) => es.iter().cloned().collect() };
                for x in &es {
                    let EntityKey::Face(k) = x.key else { continue };
                    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
                    for v in face_vertices(&body, k) { if let Some(p) = point_modulo_position(&body, v) { for (i, c) in [p.x, p.y, p.z].into_iter().enumerate() { lo[i] = lo[i].min(c); hi[i] = hi[i].max(c); } } }
                    let z = |c: f64| { let r = (c * 1e3).round() / 1e3; if r == 0.0 { 0.0 } else { r } };
                    rows.push(format!("  [{} {} {}..{} {} {}] {}{}", z(lo[0]), z(lo[1]), z(lo[2]), z(hi[0]), z(hi[1]), z(hi[2]), lab(&ev, &d, &ls, nm), if es.len() > 1 { " TIE" } else { "" }));
                }
            }
            if std::env::var("ALLNAMES").is_ok() {
                for (nm, en) in table(&ev, n).iter() { if nm.kind != EntityKind::Face { let t = format!("{nm:?}").replace(&format!("{n:?}"), "OP"); if std::env::var("LONG").is_ok() { rows.push(format!("  %{:?} {t}", nm.kind)); continue; } let h = t.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)); rows.push(format!("  %{:?} {h:016x} {}", nm.kind, if matches!(en, Entry::Tied(_)) { "Tied" } else { "Unique" })); } }
            }
            if std::env::var("VERTS").is_ok() {
                rows.push(format!("  #v={} e={} f={}", body.vertices().count(), body.edges().count(), body.faces().count()));
                for (v, _) in body.vertices() { if let Some(p) = point_modulo_position(&body, v) { rows.push(format!("  @{:.10} {:.10} {:.10}", p.x, p.y, p.z)); } }
            }
            rows.sort();
            rows.join("\n")
        })).unwrap_or_else(|p| format!("PANIC {}", p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().replace('\n', " ").chars().take(300).collect::<String>()));
        by.entry(r).or_default().push(show(o));
    }
    let mut out = format!("== {name} tables={} orders={}\n", by.len(), os.len());
    let mut v: Vec<_> = by.into_iter().collect(); v.sort_by_key(|(_, o)| std::cmp::Reverse(o.len()));
    for (t, o) in v { out += &format!("-- n={} {}\n{t}\n", o.len(), o.iter().take(200).cloned().collect::<Vec<_>>().join(" ")); }
    out
}
#[test]
fn sweep() {
    std::panic::set_hook(Box::new(|_| {}));
    let text = std::fs::read_to_string(std::env::var("SHAPES").unwrap()).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).collect();
    let next = AtomicUsize::new(0);
    let outs = std::sync::Mutex::new(BTreeMap::new());
    let jobs = std::env::var("JOBS").ok().and_then(|j| j.parse().ok()).unwrap_or(4);
    std::thread::scope(|s| { for _ in 0..jobs { std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, || loop {
        let i = next.fetch_add(1, Ordering::Relaxed); if i >= lines.len() { break; }
        let o = one(lines[i]); outs.lock().unwrap().insert(i, o);
    }).unwrap(); } });
    let all: String = outs.into_inner().unwrap().into_values().collect();
    std::fs::write(std::env::var("OUT").unwrap(), all).unwrap();
}
