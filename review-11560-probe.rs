use super::*;
use editor_core::{EntityKind, Evaluation, NameTable, VarId, names::{EntityKey, Entry}};
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

type Pts = Vec<[i64; 3]>;
type Geo = (u8, Pts);

fn geos(ev: &Evaluation<f64>, var: VarId, table: &NameTable) -> BTreeMap<EntityKey, Geo> {
    let mut out = BTreeMap::new();
    let Ok(Ok(framed)) = ev.read_body(var, 0) else { return out };
    let body = framed.body();
    let r = |p: geom_core::Point3<f64>| p.to_array().map(|x| (x * 1e6).round() as i64);
    let mut faces: BTreeMap<EntityKey, Pts> = BTreeMap::new();
    for (v, p) in body.vertex_points() {
        for f in body.faces_of_vertex(v).unwrap_or_default() {
            faces.entry(EntityKey::Face(f)).or_default().push(r(framed.point_in_space(p)));
        }
    }
    let at: BTreeMap<_, _> = body.vertex_points().map(|(k, p)| (k, framed.point_in_space(p))).collect();
    for (_, e) in table.iter() {
        let es: Vec<_> = match e { Entry::Unique(e) => vec![*e], Entry::Tied(es) => es.clone() };
        for e in es {
            let g = match e.key {
                EntityKey::Face(_) => {
                    let mut p = faces.get(&e.key).cloned().unwrap_or_default();
                    p.sort();
                    (0, p)
                }
                EntityKey::Edge(k) => {
                    let (a, b) = body.edge_vertices(k).unwrap();
                    let mut p = vec![r(at[&a]), r(at[&b])];
                    p.sort();
                    (1, p)
                }
                EntityKey::Vertex(k) => (2, vec![r(at[&k])]),
                EntityKey::Body => continue,
            };
            out.insert(e.key, g);
        }
    }
    out
}

/// Whether b lies on the same line/plane as a.
fn related(a: &Geo, b: &Geo) -> bool {
    let f = |p: [i64; 3]| p.map(|x| x as f64 / 1e6);
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    };
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let n = |a: [f64; 3]| dot(a, a).sqrt();
    if a.0 == 1 {
        let (p, d) = (f(a.1[0]), sub(f(a.1[1]), f(a.1[0])));
        let on = b.1.iter().all(|&q| n(cross(d, sub(f(q), p))) < 1e-4);
        let len = dot(d, d);
        let t: Vec<f64> = b.1.iter().map(|&q| dot(d, sub(f(q), p)) / len).collect();
        let (lo, hi) = (t[0].min(t[1]), t[0].max(t[1]));
        return on && hi > 1e-6 && lo < 1.0 - 1e-6;
    }
    if a.1.len() < 3 { return false; }
    let p = f(a.1[0]);
    let mut best = [0.0; 3];
    for i in 1..a.1.len() { for j in i..a.1.len() {
        let c = cross(sub(f(a.1[i]), p), sub(f(a.1[j]), p));
        if n(c) > n(best) { best = c; }
    }}
    b.1.iter().all(|&q| dot(best, sub(f(q), p)).abs() < 1e-3)
}

struct Tally { rows: BTreeMap<String, (usize, String)> }
impl Tally {
    fn add(&mut self, class: String, detail: impl FnOnce() -> String) {
        let row = self.rows.entry(class).or_insert_with(|| (0, String::new()));
        row.0 += 1;
        if row.0 == 1 { row.1 = detail(); }
    }
    fn print(&self) {
        for (class, (n, detail)) in &self.rows { println!("  {class}: {n}\n      first: {detail}"); }
    }
}

fn idmap(doc: &ProfileDoc, s: &str) -> String {
    let mut s = s.to_string();
    for id in doc.ids() {
        let kind = format!("{:?}", doc.node(id).unwrap());
        let kind: String = kind.chars().take_while(|c| c.is_alphanumeric()).collect();
        s = s.replace(&format!("{id:?}"), &format!("<{kind}{id}>"));
        for (i, v) in doc.outputs(id).into_iter().enumerate() {
            s = s.replace(&format!("{v:?}"), &format!("<out{i} of {kind}{id}>"));
        }
    }
    s.replace("StableName ", "").chars().take(1500).collect()
}

struct Held { site: VarId, op: RecipeNodeId, holder: RecipeNodeId, names: Vec<StableName> }

/// The gesture on `target`, every name of every body held by a selection.
fn check(label: &str, doc: &ProfileDoc, opts: &EvalOptions, target: RecipeNodeId, tally: &mut Tally) -> Option<ProfileDoc> {
    let ev0 = fixture::run(doc, opts);
    let mut hd = doc.clone();
    let mut held = Vec::new();
    let down: BTreeSet<RecipeNodeId> = { let mut d = BTreeSet::from([target]); loop { let n = d.len(); for id in doc.ids() { if doc.upstream(id).iter().any(|u| d.contains(u)) { d.insert(id); } } if d.len() == n { break d } } };
    for id in doc.ids() {
        if !down.contains(&id) { continue }
        for (port, var) in doc.outputs(id).into_iter().enumerate() {
            let Some(table) = ev0.table(var) else { continue };
            if !matches!(ev0.read_body(var, 0), Ok(Ok(_))) || matches!(ev0.read_body(var, 1), Ok(Ok(_))) { continue }
            for kind in [EntityKind::Edge, EntityKind::Face] {
                let names: Vec<StableName> = table.iter()
                    .filter(|(n, e)| n.kind == kind && matches!(e, Entry::Unique(_)))
                    .map(|(n, _)| n.clone()).collect();
                let cap: usize = std::env::var("CAP").ok().and_then(|s| s.parse().ok()).unwrap_or(1000);
                let step = names.len().div_ceil(cap).max(1);
                for name in names.into_iter().step_by(step) {
                    let read = BodyRead::plain(Operand::output(id, port as u8));
                    let node = match kind {
                        EntityKind::Edge => Node::chamfer(read, len(0.01), vec![name.clone()]),
                        _ => Node::shell(read, len(0.01), vec![name.clone()]),
                    };
                    let applied = hd.apply(&DocEdit::InsertNode { node: Box::new(node), fresh: vec![] }, Tol::witness());
                    let Ok(applied) = applied else { continue };
                    hd = applied.doc;
                    held.push(Held { site: var, op: id, holder: applied.record.minted.unwrap(), names: vec![name] });
                }
            }
        }
    }
    let go = |d: &ProfileDoc| -> Result<(ProfileDoc, Vec<editor_core::Maintenance>, Vec<RecipeNodeId>, usize), String> {
        let plan = editor_core::continuation::splice(d, target).map_err(|e| format!("SPLICE-REFUSES {e:?}"))?.unwrap();
        let gone = plan.deleted.clone();
        let mut run = editor_core::Recording::start(d, Tol::witness());
        plan.apply(&mut run).map_err(|e| format!("APPLY-REFUSES {}", format!("{e:?}").chars().take(400).collect::<String>()))?;
        let r = run.finish().map_err(|e| format!("FINISH-REFUSES {e:?}"))?;
        // the edits replay from the start
        let mut again = d.clone();
        for e in &r.edits { again = again.apply(e, Tol::witness()).map_err(|e| format!("REPLAY-REFUSES {e:?}"))?.doc; }
        if again != r.doc { return Err("REPLAY-DIFFERS".into()); }
        Ok((r.doc, r.maintenance, gone, r.edits.len()))
    };
    let after = match go(doc) { Ok(r) => r.0, Err(e) => { tally.add(format!("{} [bare]", e.split(' ').next().unwrap()), || format!("{label}: {}", idmap(doc, &e))); return None } };
    let (ah, maint, gone, _) = match go(&hd) { Ok(r) => r, Err(e) => { tally.add(format!("{} [held]", e.split(' ').next().unwrap()), || format!("{label}: {}", idmap(&hd, &e))); return None } };
    for id in ah.ids() {
        for (seat, var) in ah.node(id).unwrap().operand_rows() {
            if ah.read_ports(var).iter().any(|(at, _)| ah.node(*at).is_none()) || ah.var(var).is_none() {
                tally.add("DANGLING".into(), || format!("{label}: {id} {seat:?}"));
            }
        }
    }
    let ev1 = fixture::run(&after, opts);
    for id in after.ids() {
        if ev0.usable(id).is_ok() && ev1.usable(id).is_err() {
            tally.add("NODE-NOW-FAILS".into(), || format!("{label}: {}", idmap(doc, &format!("{id:?} {:?}", ev1.node_error(id).map(|e| &e.kind)))));
        }
    }
    let silent: BTreeSet<String> = maint.iter().filter_map(|m| match m {
        editor_core::Maintenance::StrandedSelection { name, .. } => Some(format!("{:?}", name.name())), _ => None }).collect();
    let mut geo0 = BTreeMap::new();
    let mut geo1 = BTreeMap::new();
    for h in &held {
        if ah.node(h.holder).is_none() { continue }
        let sel = ah.selection(fixture::selection_read(&ah, h.holder)).unwrap();
        let site1 = sel.body.read;
        if !sel.body.at.is_empty() { tally.add("(member site, skipped)".into(), || label.into()); continue }
        if sel.names.len() != h.names.len() { tally.add("NAMES-COLLAPSED".into(), || format!("{label}: {} to {}", h.names.len(), sel.names.len())); continue }
        let Some(t1) = ev1.table(site1) else { tally.add("(site has no table after)".into(), || label.into()); continue };
        let g0 = geo0.entry(h.site).or_insert_with(|| geos(&ev0, h.site, ev0.table(h.site).unwrap()));
        let g1 = geo1.entry(site1).or_insert_with(|| geos(&ev1, site1, t1));
        for (n, m) in h.names.iter().zip(&sel.names) {
            let Some(Entry::Unique(e0)) = ev0.table(h.site).unwrap().lookup(n) else { continue };
            let Some(a) = g0.get(&e0.key) else { continue };
            let moved = if n == m { "kept" } else { "rebound" };
            let show = || format!("{label} at {}:\n        was {}\n        now {}\n        geo {a:?}", idmap(doc, &format!("{:?}", h.op)), idmap(doc, &format!("{n:?}")), idmap(doc, &format!("{m:?}")));
            match t1.denotes(m) {
                Some(Entry::Unique(e1)) => {
                    let b = &g1[&e1.key];
                    let twin = || t1.iter().any(|(_, e)| matches!(e, Entry::Unique(e) if g1.get(&e.key) == Some(a)));
                    let boxed = |g: &Geo| { let mut lo = [i64::MAX; 3]; let mut hi = [i64::MIN; 3]; for p in &g.1 { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } } (lo, hi) };
                    let apart = { let ((l0, h0), (l1, h1)) = (boxed(a), boxed(b)); (0..3).any(|k| l0[k] >= h1[k] && h1[k] > l1[k] && h0[k] > l0[k] || l1[k] >= h0[k] && h1[k] > l1[k] && h0[k] > l0[k]) };
                    if a == b { tally.add(format!("ok {moved}"), String::new) }
                    else if twin() { tally.add(format!("SWAPPED {moved} kind {}", a.0), || format!("{} -> {b:?}", show())) }
                    else if apart { tally.add(format!("APART {moved} kind {}", a.0), || format!("{} -> {b:?}", show())) }
                    else if related(a, b) { tally.add(format!("differs, same carrier, {moved} kind {}", a.0), || format!("{} -> {b:?}", show())) }
                    else { tally.add(format!("WRONG {moved} kind {}", a.0), || format!("{} -> {b:?}", show())) }
                }
                other => {
                    let tied = if other.is_some() { "TIED " } else { "" };
                    let twin = t1.iter().find(|(_, e)| matches!(e, Entry::Unique(e) if g1.get(&e.key) == Some(a))).map(|(n, _)| n.clone());
                    let ms = format!("{m:?}");
                    let dead = gone.iter().any(|g| ms.contains(&format!("{g:?}")));
                    let said = silent.contains(&ms);
                    let half = if n != m && dead { "HALF " } else { "" };
                    let class = format!("{tied}{half}{} {moved} {}{} [{}]", if twin.is_some() { "MISSED(geometry still there)" } else { "lost" }, if dead { "dead-in-name " } else { "" }, if said { "reported" } else { "SILENT" },
                        m.path.iter().map(|s| format!("{s:?}").chars().take_while(|c| c.is_alphanumeric()).collect::<String>()).collect::<Vec<_>>().join("."));
                    tally.add(class, || format!("{}\n        twin {}", show(), twin.map(|t| idmap(doc, &format!("{t:?}"))).unwrap_or_default()));
                }
            }
        }
    }
    Some(after)
}

fn case(label: &str, make: impl FnOnce() -> (Chain, Vec<RecipeNodeId>)) {
    if let Ok(only) = std::env::var("ONLY") { if !label.contains(&only) { return } }
    let r = catch_unwind(AssertUnwindSafe(|| {
        let (c, targets) = make();
        let ev = fixture::run(&c.doc, &c.opts);
        for id in c.doc.ids() { if let Some(e) = ev.node_error(id) { println!("== {label}: BEFORE fails {}", idmap(&c.doc, &format!("{id:?} {:?}", e.kind)).chars().take(300).collect::<String>()); } }
        for (i, t) in targets.into_iter().enumerate() {
            let mut tally = Tally { rows: BTreeMap::new() };
            let after = check(label, &c.doc, &c.opts, t, &mut tally);
            println!("== {label} #{i} ({})", if after.is_some() { "applied" } else { "refused" });
            tally.print();
        }
    }));
    if let Err(e) = r { println!("== {label}: PANIC {:?}", e.downcast_ref::<String>().map(|s| s.chars().take(500).collect::<String>())); }
}

fn at(id: RecipeNodeId) -> BodyRead<editor_core::Formula> { BodyRead::plain(Operand::output(id, 0)) }
fn list(ids: &[RecipeNodeId]) -> Bodies<editor_core::Formula> { Bodies::spelled(ids.iter().map(|&i| at(i)).collect()) }

impl Chain {
    fn put_node(&mut self, n: editor_core::AuthoredNode) -> RecipeNodeId { self.insert(n) }
    fn uni(&mut self, ids: &[RecipeNodeId]) -> RecipeNodeId { let members = list(ids); self.insert(Node::Union { members }) }
    fn int(&mut self, ids: &[RecipeNodeId]) -> RecipeNodeId { let members = list(ids); self.insert(Node::Intersect { members }) }
    fn asm(&mut self, ids: &[RecipeNodeId]) -> RecipeNodeId { let members = list(ids); self.insert(Node::Assemble { members }) }
    fn sub(&mut self, from: RecipeNodeId, ids: &[RecipeNodeId]) -> RecipeNodeId { let tool = list(ids); self.insert(Node::Subtract { from: at(from), tool }) }
    fn slide(&mut self, b: RecipeNodeId, by: [f64; 3]) -> RecipeNodeId {
        let (d, p) = fixture::slid(self.doc.clone(), self.beside, b, by); self.doc = d; p
    }
    fn shift(&mut self, b: RecipeNodeId, by: [f64; 3]) -> RecipeNodeId {
        let space = self.doc.operand_space(&Operand::output(self.beside, 0)).unwrap();
        use editor_core::TargetAxis as A;
        let v = [A::X, A::Y, A::Z].into_iter().zip(by).filter(|(_, d)| *d != 0.0).map(|(a, d)| (editor_core::Coord::slide(a), len(d))).collect();
        self.insert(Node::place(at(b), Operand::Var(space), editor_core::Placed::unmated(v).bundle()))
    }
    fn end_at(&mut self, id: RecipeNodeId) -> &mut Self { self.end = Operand::output(id, 0); self }
    fn cham(&mut self, on: RecipeNodeId, corner: usize) -> RecipeNodeId { self.end_at(on); self.put(Step::Chamfer(corner), 0.0) }
    fn edge0(&self) -> StableName { fixture::prism_edges(&self.doc, self.block, 4)[2].clone() }
}

#[test]
fn hand() {
    for round in ["union", "intersect", "assemble", "union-cut"] {
        case(&format!("shared base: C=A-X, B=place(X), {round}[C,B], chamfer; delete X"), || {
            let mut c = Chain::new(); let a = c.block;
            let (d, x) = block(c.doc.clone(), (1.0, 2.0), (1.0, 2.0), 3.0); c.doc = d;
            let t = c.shift(x, [0.0, 0.0, -0.5]);
            let b = if round == "intersect" { c.shift(x, [0.0, 0.0, 0.0]) } else if round == "assemble" { c.shift(x, [9.0, 0.0, 0.0]) } else { c.shift(x, [1.5, 0.0, 1.0]) };
            let cut = c.sub(a, &[t]);
            let u = match round { "intersect" => { let big = c.bar((-9.0, 9.0), (-9.0, 9.0), (-9.0, 9.0)); let bb = c.uni(&[big, b]); let _ = bb; c.int(&[cut, big]) } "assemble" => c.asm(&[cut, b]), _ => c.uni(&[cut, b]) };
            let u = if round == "union-cut" { let t2 = c.bar((3.0, 3.4), (0.3, 0.6), (-1.0, 9.0)); c.sub(u, &[t2]) } else { u };
            let f = c.cham(u, 2); c.cham(f, 3);
            (c, vec![x, t, b, cut, f])
        });
    }
    case("shared tool: C=A-T, U=C∪T' , T'=fillet? two cuts share T, chamfer; delete T", || {
        let mut c = Chain::new(); let a = c.block;
        let t = c.bar((1.0, 2.0), (1.0, 2.0), (-1.0, 4.0)); let o = c.bar((2.5, 3.0), (1.0, 2.0), (-1.0, 4.0));
        let c1 = c.sub(a, &[t]); let f = c.cham(c1, 0); let c2 = c.sub(f, &[o, t]); let g = c.cham(c2, 2);
        let c3 = c.sub(g, &[t]); let boss = c.bar((3.2, 3.6), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[c3, boss]); let h = c.cham(u, 1);
        (c, vec![t, o, f, g, boss, h])
    });
    case("union of cut and its own tool: C=A-T, U=C∪T; delete T", || {
        let mut c = Chain::new(); let a = c.block;
        let t = c.bar((1.0, 2.0), (1.0, 2.0), (-1.0, 4.0));
        let c1 = c.sub(a, &[t]); let u = c.uni(&[c1, t]); let f = c.cham(u, 0); c.cham(f, 2);
        (c, vec![t])
    });
    case("cut deleted in both members: U=[A-T, P-T]", || {
        let mut c = Chain::new(); let a = c.block;
        let t = c.bar((1.0, 5.0), (1.0, 2.0), (-1.0, 4.0)); let p = c.shift(a, [4.0, 0.5, 0.0]);
        let c1 = c.sub(a, &[t]); let c2 = c.sub(p, &[t]); let u = c.uni(&[c1, c2]); let u2 = c.asm(&[c1, c2]);
        let m = c.bar((9.0, 10.0), (0.0, 1.0), (0.0, 1.0)); let i = c.uni(&[u, m]); let _ = u2;
        (c, vec![t, m, i])
    });
    for next in ["cut", "chamfer", "split", "union", "assemble", "place", "intersect"] {
        case(&format!("assemble[A,B] below {next}; delete B"), || {
            let mut c = Chain::new(); let a = c.block;
            let b = c.bar((9.0, 10.0), (0.0, 1.0), (0.0, 1.0)); let s = c.asm(&[a, b]);
            let t = c.bar((1.0, 2.0), (-1.0, 1.0), (-1.0, 4.0));
            let n = match next { "cut" => c.sub(s, &[t]), "chamfer" => c.cham(s, 0), "split" => { c.end_at(s); c.put(Step::Split, 0.0) }
                "union" => { let o = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); c.uni(&[s, o]) } "assemble" => { let o = c.bar((20.0, 21.0), (1.0, 2.0), (1.0, 3.0)); c.asm(&[s, o]) }
                "place" => c.shift(s, [0.0, 5.0, 0.0]), _ => { let o = c.bar((-20.0, 21.0), (-20.0, 20.0), (-20.0, 30.0)); c.int(&[s, o]) } };
            let _ = n; let t2 = c.bar((3.0, 3.4), (1.0, 2.0), (-1.0, 9.0)); c.sub(n, &[t2]);
            (c, vec![b])
        });
    }
    for next in ["union", "split-union", "assemble", "tool", "two parts"] {
        case(&format!("part copy I, notch C=I-T, {next}; delete T"), || {
            let mut c = Chain::placed(); let i = match c.end { Operand::Output { node, .. } => node, _ => unreachable!() };
            let t = c.bar((1.5, 2.5), (-1.0, 0.5), (-1.0, 4.0)); let cut = c.sub(i, &[t]);
            let o = c.bar((3.0, 3.5), (1.0, 2.0), (1.0, 3.0));
            match next {
                "union" => { let u = c.uni(&[cut, o]); let t2 = c.bar((3.0, 3.4), (-1.0, 0.3), (-1.0, 9.0)); c.sub(u, &[t2]); }
                "split-union" => { c.end_at(cut); let s = c.put(Step::Split, 0.0); c.uni(&[s, o]); let bar = c.bar((9.0, 9.5), (0.0, 1.0), (0.0, 1.0)); c.asm(&[s, bar]); }
                "assemble" => { let b = c.bar((9.0, 9.5), (0.0, 1.0), (0.0, 1.0)); c.asm(&[cut, b]); }
                "tool" => { let big = c.bar((-1.0, 9.0), (0.2, 9.0), (1.0, 1.7)); c.sub(big, &[cut]); }
                _ => { let p = c.shift(i, [5.0, 0.0, 0.0]); let t3 = c.shift(t, [4.0, 0.0, 0.0]); let c2 = c.sub(p, &[t3]); let j = c.bar((3.5, 5.5), (1.0, 2.0), (0.5, 1.5)); let u = c.uni(&[cut, c2, j]); c.cham(u, 2); }
            }
            (c, vec![t])
        });
    }
    case("U1=A∪B; U2=U1∪A; delete B", || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0));
        let u = c.uni(&[a, b]); let v = c.uni(&[u, a]); c.cham(v, 2); let i = c.int(&[u, a]); let _ = i;
        let big = c.bar((-1.0, 9.0), (0.2, 9.0), (1.0, 1.7)); c.sub(big, &[u, a]); (c, vec![b]) });
    case("U1=A∪B; U2=U1∪place(U1)∪place(A); delete B", || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0));
        let u = c.uni(&[a, b]); let p = c.shift(u, [2.0, 0.5, 0.0]); let q = c.shift(a, [-2.0, 0.5, 0.0]); let v = c.uni(&[u, p, q]); c.uni(&[p, a]); c.asm(&[u, b]); 
        let r = c.shift(a, [0.0, 8.0, 0.0]); c.asm(&[u, r]); let _ = v; (c, vec![b]) });
    case("U1=A∪B; U2=U1∪(A-T); delete B, T", || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0));
        let t = c.bar((1.5, 2.5), (-1.0, 0.5), (-1.0, 4.0)); let u = c.uni(&[a, b]); let k = c.sub(a, &[t]); c.uni(&[u, k]); c.int(&[u, k]); c.sub(u, &[k]); let f = c.cham(a, 0); c.uni(&[f, a]); c.int(&[f, a]); c.uni(&[f, k]); let g = c.cham(a, 1); c.uni(&[f, g]); c.int(&[f, g]); (c, vec![b, t, f, g]) });
    case("a cut that is another's tool", || { let mut c = Chain::new(); let a = c.block;
        let t = c.bar((1.5, 2.5), (-1.0, 0.5), (-1.0, 4.0)); let t2 = c.bar((3.0, 3.5), (1.0, 5.0), (-1.0, 4.0)); let k = c.sub(a, &[t]); let k2 = c.sub(k, &[t2]);
        let big = c.bar((-1.0, 9.0), (0.2, 9.0), (1.0, 1.7)); let x = c.sub(big, &[k2]); let y = c.sub(x, &[t, t2]); let bar = c.bar((6.0, 7.0), (1.0, 2.0), (0.0, 3.0)); c.uni(&[y, bar]); (c, vec![t, t2, k2]) });
    case("slot across the top told by walls: union bars, both ways", || { let mut c = Chain::new(); let a = c.block;
        let rib = c.bar((1.8, 2.2), (-0.5, 3.5), (1.5, 2.5)); let rib2 = c.bar((3.0, 3.2), (-0.5, 3.5), (1.5, 2.5)); let u = c.uni(&[a, rib]); let u2 = c.uni(&[u, rib2]);
        let t = c.bar((-1.0, 5.0), (1.3, 1.6), (1.7, 9.0)); let k = c.sub(u2, &[t]); let b = c.bar((0.1, 0.4), (0.1, 0.4), (1.0, 3.0)); let v = c.uni(&[k, b]); c.end_at(v); c.put(Step::Split, 0.0); c.put(Step::Mirror, 0.0);
        (c, vec![rib, rib2, t, b]) });
    case("intersect with a slab that trims: I=[A,S], then notch", || { let mut c = Chain::new(); let a = c.block;
        let s = c.bar((0.5, 3.5), (-1.0, 9.0), (-1.0, 9.0)); let i = c.int(&[a, s]); let t = c.bar((1.5, 2.5), (-1.0, 0.5), (-1.0, 4.0)); let k = c.sub(i, &[t]); let b = c.bar((3.0, 3.2), (1.0, 2.0), (1.0, 3.0)); c.uni(&[k, b]); (c, vec![s, t]) });
    case("source in a union", || { let mut c = Chain::new(); let a = c.block; let f = c.cham(a, 0);
        let name = editor_core::VarName::new("one").unwrap(); let e = DocEdit::DeclareVar { name: name.clone(), def: editor_core::VarDecl::Source(at(f)) }; c.doc = c.doc.apply(&e, Tol::witness()).unwrap().doc;
        let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let members = Bodies::spelled(vec![BodyRead::plain(Operand::Name(name)), at(b)]); let u = c.put_node(Node::Union { members }); let g = c.cham(u, 1); let t = c.bar((3.0, 3.4), (1.0, 2.0), (-1.0, 9.0)); c.sub(g, &[t]); (c, vec![f, b]) });
    case("a picked piece", || { let mut c = Chain::new(); let a = c.block; let f = c.cham(a, 0); let b = c.bar((9.0, 10.0), (0.0, 1.0), (0.0, 1.0)); let s = c.asm(&[f, b]);
        let p = c.shift(s, [0.0, 7.0, 0.0]); let piece = BodyRead::plain(Operand::Pick { placement: Box::new(Operand::output(p, 0)), of: vec![c.doc.output(f, 0).unwrap()] });
        let t = c.bar((1.5, 2.5), (6.0, 7.5), (-1.0, 4.0)); let k = c.put_node(Node::Subtract { from: piece, tool: list(&[t]) }); let b2 = c.bar((3.0, 3.2), (8.0, 9.0), (1.0, 3.0)); c.uni(&[k, b2]); (c, vec![f, b, t]) });
    case("a family", || { let mut c = Chain::new(); let (doc, _, row) = fixture::row(c.doc.clone(), c.block, ("k", 3), editor_core::TargetAxis::X, 10.0); c.doc = doc;
        let m = |i: i64| BodyRead::indexed(Operand::Node(row), vec![editor_core::Formula::count(i)]);
        let e = c.edge0(); let f = c.put_node(Node::chamfer(m(0), len(0.25), vec![e.clone()])); let g = c.put_node(Node::chamfer(m(1), len(0.25), vec![e]));
        let bar = |c: &mut Chain, x: (f64, f64)| { let (d, b) = block(c.doc.clone(), x, (1.0, 2.0), 3.0); let (d, b) = fixture::stood_in(d, b, row); c.doc = d; b };
        let b = bar(&mut c, (1.0, 2.0)); let long = bar(&mut c, (3.0, 12.0));
        let u = c.put_node(Node::Union { members: Bodies::spelled(vec![at(f), m(1), at(long)]) }); c.put_node(Node::Union { members: Bodies::spelled(vec![at(f), at(g), at(long)]) });
        let g2 = c.cham(f, 1); let k = c.sub(g2, &[b]); let _k2 = c.sub(k, &[long]); c.sub(long, &[f, g]); c.put_node(Node::Subtract { from: at(long), tool: Bodies::spelled(vec![at(f), m(1)]) });
        c.put_node(fixture::stood(at(k))); let _ = u;
        (c, vec![f, g, b, long, k]) });
    for (what, on_boss) in [("two carried edges", false), ("a carried edge and the boss's foot", true)] {
        case(&format!("one chamfer of {what} on U=A∪B; delete B"), || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[a, b]); c.end_at(u);
            let ev = fixture::run(&c.doc, &c.opts);
            let foot = ev.table_at(u).unwrap().iter().map(|(n, _)| n.clone()).find(|n| n.kind == EntityKind::Edge && matches!(n.path.first(), Some(RoleSeg::Seam { .. }))).unwrap();
            let mut names = vec![c.upright(2), if on_boss { foot } else { c.upright(1) }]; names.sort();
            c.put_node(Node::chamfer(at(u), len(0.1), names)); (c, vec![b]) });
    }
    case("one chamfer of the block's edge and the boss's top rim on U=A∪B; delete B", || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[a, b]); c.end_at(u);
        let (bx, own) = c.doc.ids().into_iter().filter_map(|i| matches!(c.doc.node(i), Some(Node::Extrude { .. })).then_some(i)).filter(|&i| i != a).map(|i| (i, fixture::prism_edges(&c.doc, i, 4)[1].clone())).next().unwrap(); let _ = bx;
        let mut names = vec![c.upright(2), c.name(&own)]; names.sort();
        c.put_node(Node::chamfer(at(u), len(0.1), names)); (c, vec![b]) });
    case("a boss drawn before the block's chamfer: one chamfer of the block's edge and the boss's top rim on U=F∪B; delete B", || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let f = c.cham(a, 0); let u = c.uni(&[f, b]); c.end_at(u);
        let own = c.doc.ids().into_iter().filter(|&i| i != a && matches!(c.doc.node(i), Some(Node::Extrude { .. }))).map(|i| fixture::prism_edges(&c.doc, i, 4)[1].clone()).next().unwrap();
        let mut names = vec![c.upright(2), c.name(&own)]; names.sort();
        c.put_node(Node::chamfer(at(u), len(0.1), names)); (c, vec![b]) });
    case("PLACED ∪: U=I∪B, chamfer directly; delete B", || { let mut c = Chain::placed(); let i = match c.end { Operand::Output { node, .. } => node, _ => unreachable!() }; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[i, b]); c.end_at(u); 
        c.cham(u, 1); (c, vec![b]) });
    case("PLACED ⊔: U=I⊔B, chamfer directly; delete B", || { let mut c = Chain::placed(); let i = match c.end { Operand::Output { node, .. } => node, _ => unreachable!() }; let b = c.bar((1.0, 2.0), (10.0, 11.0), (1.0, 3.0)); let u = c.asm(&[i, b]); c.end_at(u); 
        c.cham(u, 1); (c, vec![b]) });
    case("PLACED ∪: U=I∪B, chamfer past a cut; delete B", || { let mut c = Chain::placed(); let i = match c.end { Operand::Output { node, .. } => node, _ => unreachable!() }; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[i, b]); c.end_at(u); let t = c.bar((1.0, 2.0), (1.0, 2.0), (-1.0, 4.0)); let end = c.sub(u, &[t]); c.end_at(end); let u = end;
        c.cham(u, 1); (c, vec![b]) });
    case("PLACED ⊔: U=I⊔B, chamfer past a cut; delete B", || { let mut c = Chain::placed(); let i = match c.end { Operand::Output { node, .. } => node, _ => unreachable!() }; let b = c.bar((1.0, 2.0), (10.0, 11.0), (1.0, 3.0)); let u = c.asm(&[i, b]); c.end_at(u); let t = c.bar((1.0, 2.0), (1.0, 2.0), (-1.0, 4.0)); let end = c.sub(u, &[t]); c.end_at(end); let u = end;
        c.cham(u, 1); (c, vec![b]) });
    case("PLACED ∪: U=I∪B, chamfer past a chamfer; delete B", || { let mut c = Chain::placed(); let i = match c.end { Operand::Output { node, .. } => node, _ => unreachable!() }; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[i, b]); c.end_at(u); let u = c.cham(u, 0); 
        c.cham(u, 1); (c, vec![b]) });
    case("PLACED ⊔: U=I⊔B, chamfer past a chamfer; delete B", || { let mut c = Chain::placed(); let i = match c.end { Operand::Output { node, .. } => node, _ => unreachable!() }; let b = c.bar((1.0, 2.0), (10.0, 11.0), (1.0, 3.0)); let u = c.asm(&[i, b]); c.end_at(u); let u = c.cham(u, 0); 
        c.cham(u, 1); (c, vec![b]) });
    case("a mated copy of a chamfered block; delete the chamfer", || { let mut c = Chain::new(); let a = c.block; let f = c.cham(a, 0);
        let (d, p) = fixture::slid(c.doc.clone(), a, f, [9.0, 0.0, 0.0]); c.doc = d; let _ = p; (c, vec![f]) });
    case("a mated copy of a union; delete the boss", || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[a, b]);
        let (d, p) = fixture::slid(c.doc.clone(), a, u, [9.0, 0.0, 0.0]); c.doc = d; let _ = p; (c, vec![b]) });
    case("a boss's face past the next union; delete the boss", || { let mut c = Chain::new(); let a = c.block; let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)); let u = c.uni(&[a, b]); let o = c.bar((2.5, 3.0), (1.0, 2.0), (1.0, 3.0)); c.uni(&[u, o]); (c, vec![b]) });
    case("a cut by a family", || { let mut c = Chain::new(); let a = c.block; let f = c.cham(a, 0); let t = c.bar((0.5, 0.9), (1.0, 2.0), (-1.0, 4.0));
        let (doc, _, row) = fixture::row(c.doc.clone(), t, ("k", 3), editor_core::TargetAxis::X, 1.0); c.doc = doc;
        let k = c.put_node(Node::Subtract { from: at(f), tool: Bodies::Family(Operand::Node(row).into()) }); let g = c.cham(k, 1); c.cham(g, 2); (c, vec![f, t, row, g]) });
}

struct Rng(u64);
impl Rng { fn next(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 20) as usize % n } fn f(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.next(100) as f64 / 100.0 } }


#[derive(Clone, Debug)]
struct Spec { k: usize, corner: usize, a: [f64; 6], b: Option<[f64; 6]>, old: usize, by: [f64; 3], uni: bool }

/// The chain of `specs`, without the one at `skip`: the end after each, and what a person deletes to take it out.
fn exec(placed: bool, specs: &[Spec], skip: Option<usize>) -> Option<(Chain, Vec<RecipeNodeId>, Vec<Option<RecipeNodeId>>)> {
    use Step::*;
    catch_unwind(AssertUnwindSafe(|| {
        let mut c = if placed { Chain::placed() } else { Chain::new() };
        let of = |c: &Chain| match c.end { Operand::Output { node, .. } => node, _ => unreachable!() };
        let mut ends = vec![of(&c)];
        let mut gone = Vec::new();
        for (i, s) in specs.iter().enumerate() {
            let end = of(&c);
            if skip == Some(i) { ends.push(end); gone.push(None); continue }
            let bar = |c: &mut Chain, a: [f64; 6]| c.bar((a[0], a[0] + a[3]), (a[1], a[1] + a[4]), (a[2], a[2] + a[5]));
            let g = match s.k {
                0 => c.put(Chamfer(s.corner), 0.0), 1 => c.put(Fillet(s.corner), 0.0), 2 => c.put(Draft, 0.0), 3 => c.put(Split, 0.0), 4 => c.put(Mirror, 0.0), 5 => c.put(Place, 0.0),
                6 | 7 => { let t = bar(&mut c, s.a); let u = c.uni(&[end, t]); c.end_at(u); t }
                8 | 9 => { let t = bar(&mut c, s.a); let mut ts = vec![t]; if let Some(b) = s.b { ts.push(bar(&mut c, b)); } let u = c.sub(end, &ts); c.end_at(u); t }
                10 => { let p = c.shift(ends[s.old], s.by); let u = if s.uni { c.uni(&[end, p]) } else { c.sub(end, &[p]) }; c.end_at(u); p }
                11 => { let u = c.uni(&[end, ends[s.old]]); c.end_at(u); u }
                12 => c.put(Intersect, 0.0), 13 => c.put(Assemble, 20.0),
                _ => { let t = bar(&mut c, s.a); let u = c.int(&[end, t]); c.end_at(u); t }
            };
            gone.push(Some(g)); ends.push(of(&c));
        }
        let ev = fixture::run(&c.doc, &c.opts);
        assert!(c.doc.ids().into_iter().all(|id| ev.node_error(id).is_none()) && ev.usable(of(&c)).is_ok());
        (c, ends, gone)
    })).ok()
}

fn shape(doc: &ProfileDoc, opts: &EvalOptions, at: RecipeNodeId) -> Option<Vec<Geo>> {
    let ev = fixture::run(doc, opts); let var = doc.output(at, 0)?; let t = ev.table(var)?;
    let mut v: Vec<Geo> = geos(&ev, var, t).into_values().collect(); v.sort(); Some(v)
}

#[test]
fn random() {
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (from, secs, draft) = (get("SEED", 1), get("SECS", 400), get("DRAFT", 0) == 1);
    let start = std::time::Instant::now();
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally = Tally { rows: BTreeMap::new() };
    let (mut docs, mut deletes, mut compared) = (0, 0, 0);
    let names = ["Chamfer","Fillet","Draft","Split","Mirror","Place","Union","Union","Cut","Cut","CopyGather","OldUnion","IntAll","Asm","IntBar"];
    let mut seed = from;
    while start.elapsed().as_secs() < secs {
        seed += 1;
        let mut g = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let placed = g.next(5) == 0;
        let mut specs: Vec<Spec> = Vec::new();
        let mut built = None;
        for _ in 0..3 + g.next(3) {
            let mut bx = |g: &mut Rng| [g.f(-0.5, 3.5), g.f(-0.5, 2.5), g.f(-0.5, 1.5), g.f(0.3, 3.0), g.f(0.3, 3.0), g.f(0.5, 3.0)];
            let k = loop { let k = g.next(15); if draft || k != 2 { break k } };
            let s = Spec { k, corner: g.next(4), a: bx(&mut g), b: (g.next(3) == 0).then(|| bx(&mut g)), old: g.next(specs.len() + 1), by: [g.f(0.5, 3.0), g.f(0.2, 2.0), g.f(0.0, 1.0)], uni: g.next(2) == 0 };
            specs.push(s);
            match exec(placed, &specs, None) { Some(b) => built = Some(b), None => { specs.pop(); } }
        }
        if specs.len() < 2 { continue }
        let (c, ends, gone) = built.unwrap();
        docs += 1;
        let said: Vec<&str> = specs.iter().map(|s| names[s.k]).collect();
        for (i, t) in gone.iter().enumerate() {
            let t = t.unwrap();
            deletes += 1;
            let label = format!("seed {seed}{} {} delete #{i}", if placed { " placed" } else { "" }, said.join(" "));
            let mut mine = Tally { rows: BTreeMap::new() };
            let after = catch_unwind(AssertUnwindSafe(|| check(&label, &c.doc, &c.opts, t, &mut mine)));
            let tag = if placed { "placed: " } else { "" };
            for (k, (n, d)) in mine.rows { let row = tally.rows.entry(format!("{tag}{k}")).or_insert((0, String::new())); row.0 += n; if row.1.is_empty() { row.1 = d; } else if !k.starts_with("ok") && !k.starts_with("lost") && !k.starts_with("differs") && row.1.len() < 12000 { row.1 += &format!("\n      also: {d}"); } }
            let Ok(after) = after else { println!("PANIC in {label}"); continue };
            let Some(after) = after else { continue };
            let end = *ends.last().unwrap();
            let read = if after.node(end).is_some() { end } else { continue };
            let Some((w, wends, _)) = exec(placed, &specs, Some(i)) else { tally.add(format!("{tag}(cannot build without)"), || label.clone()); continue };
            compared += 1;
            let (x, y) = (shape(&after, &c.opts, read), shape(&w.doc, &w.opts, *wends.last().unwrap()));
            if x == y { tally.add(format!("{tag}same body as without"), String::new) }
            else if x.is_none() { let ev = fixture::run(&after, &c.opts); let why = after.ids().into_iter().find_map(|id| ev.node_error(id).map(|e| format!("{id:?} {:?}", e.kind))); tally.add(format!("{tag}REFUSES, builds without: after {}", names[specs[i].k]), || format!("{label}: {}", idmap(&c.doc, &why.unwrap_or_default()).chars().take(700).collect::<String>())) }
            else { tally.add(format!("{tag}OTHER BODY than without: after {}{}", names[specs[i].k], if specs[i].b.is_some() && matches!(specs[i].k, 8|9) { " two tools" } else { "" }), || format!("{label}: {} against {}", x.unwrap().len(), y.unwrap().len())) }
        }
    }
    println!("== random: seeds {from}..{seed}, {docs} documents, {deletes} deletes, {compared} compared with the chain without");
    tally.print();
}

#[test]
fn paint() {
    let mut c = Chain::new(); let a = c.block; let f = c.cham(a, 0); let b = c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0));
    let u = c.uni(&[f, b]); let u2 = c.uni(&[a, b]); let p = c.shift(u2, [0.0, 9.0, 0.0]);
    let ev = fixture::run(&c.doc, &c.opts);
    for on in [u, p] {
        let var = c.doc.output(on, 0).unwrap();
        let (name, _) = ev.table(var).unwrap().iter().find(|(n, _)| n.kind == EntityKind::Face && format!("{n:?}").contains("Lateral") && format!("{n:?}").contains(&format!("{a:?}"))).unwrap();
        let e = DocEdit::SetAppearance { body: var, name: name.clone(), attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8::opaque(9, 8, 7)) };
        c.doc = c.doc.apply(&e, Tol::witness()).unwrap().doc;
    }
    for target in [f, b] {
        let plan = editor_core::continuation::splice(&c.doc, target).unwrap().unwrap();
        let mut run = editor_core::Recording::start(&c.doc, Tol::witness()); plan.apply(&mut run).unwrap(); let r = run.finish().unwrap();
        println!("== paint, delete {target}: maintenance {}", idmap(&c.doc, &format!("{:?}", r.maintenance)));
        let ev = fixture::run(&r.doc, &c.opts);
        for (k, _) in r.doc.appearance().iter() {
            println!("   key {} denotes {:?}", idmap(&c.doc, &format!("{:?}", k.name)), ev.table(k.at).map(|t| t.denotes(&k.name).is_some()));
        }
    }
}
