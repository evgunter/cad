// Re-check of PR 11560: included as `mod recheck` at the end of delete_hands_over.rs.
use super::*;
use editor_core::{Formula, TargetAxis, VarDecl, VarName};

type P3 = [f64; 3];
fn f(p: [i64; 3]) -> P3 { p.map(|x| x as f64 / 1e6) }
fn sub(a: P3, b: P3) -> P3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn cross(a: P3, b: P3) -> P3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn size(a: P3) -> f64 { dot(a, a).sqrt() }
fn normal(w: &Place) -> P3 {
    let s: Vec<_> = w.iter().map(|&p| sub(f(p), f(w[0]))).collect();
    s.iter().flat_map(|&a| s.iter().map(move |&b| cross(a, b)))
        .fold([0.0; 3], |n, m| if size(m) > size(n) { m } else { n })
}

/// How `now` stands to `was`.
#[derive(Debug, PartialEq, Clone, Copy)]
enum Rel { Same, Overlaps, Disjoint, Off }

fn rel(was: &Place, now: &Place) -> Rel {
    if was == now { return Rel::Same; }
    if was.is_empty() || now.is_empty() { return Rel::Off; }
    if let ([a, b], [c, d]) = (was.as_slice(), now.as_slice()) {
        let (from, along) = (f(*a), sub(f(*b), f(*a)));
        let [c, d] = [c, d].map(|&p| sub(f(p), from));
        if size(along) < 1e-9 { return Rel::Off; }
        if size(cross(along, c)) > 1e-4 || size(cross(along, d)) > 1e-4 { return Rel::Off; }
        let [s, t] = [c, d].map(|p| dot(along, p) / dot(along, along));
        return if s.max(t) > 1e-6 && s.min(t) < 1.0 - 1e-6 { Rel::Overlaps } else { Rel::Disjoint };
    }
    if was.len() < 3 || now.len() < 3 { return Rel::Off; }
    let n = normal(was);
    if !now.iter().all(|&p| dot(n, sub(f(p), f(was[0]))).abs() < 1e-3) { return Rel::Off; }
    // In-plane boxes.
    let apart = (0..3).any(|i| {
        let lo = |w: &Place| w.iter().map(|p| p[i]).min().unwrap();
        let hi = |w: &Place| w.iter().map(|p| p[i]).max().unwrap();
        let thin = |w: &Place| hi(w) - lo(w) < 5;
        !(thin(was) && thin(now)) && (hi(was) <= lo(now) + 1 || hi(now) <= lo(was) + 1)
    });
    if apart { Rel::Disjoint } else { Rel::Overlaps }
}

#[derive(Default, Debug)]
pub struct Tally {
    held: usize, lost: usize, told: usize, missed: usize, indexed: usize, unbuilt: usize,
    grown_or_trimmed: usize,
    half: Vec<String>, unsaid: Vec<String>, another: Vec<String>, disjoint: Vec<String>,
    over: Vec<String>, twins: Vec<String>, dup_edits: Vec<String>, missed_list: Vec<String>, refused: Vec<String>,
    dup_rows: usize,
}
impl Tally {
    fn add(&mut self, o: Tally) {
        self.held += o.held; self.lost += o.lost; self.told += o.told; self.missed += o.missed;
        self.indexed += o.indexed; self.unbuilt += o.unbuilt; self.grown_or_trimmed += o.grown_or_trimmed; self.dup_rows += o.dup_rows;
        self.half.extend(o.half); self.unsaid.extend(o.unsaid); self.another.extend(o.another);
        self.disjoint.extend(o.disjoint); self.over.extend(o.over); self.twins.extend(o.twins);
        self.dup_edits.extend(o.dup_edits); self.missed_list.extend(o.missed_list); self.refused.extend(o.refused);
    }
    fn show(&self, what: &str) {
        println!("== {what}: held {} (moved ends {}), lost {}, told {}, missed {}, indexed {}, unbuilt {}, rows said twice {} | half {} unsaid {} another {} disjoint {} over {} twins {} dupedits {} refused {}",
            self.held, self.grown_or_trimmed, self.lost, self.told, self.missed, self.indexed, self.unbuilt, self.dup_rows, self.half.len(), self.unsaid.len(),
            self.another.len(), self.disjoint.len(), self.over.len(), self.twins.len(), self.dup_edits.len(), self.refused.len());
        for (k, l) in [("HALF", &self.half), ("UNSAID", &self.unsaid), ("ANOTHER", &self.another), ("DISJOINT", &self.disjoint),
            ("OVER", &self.over), ("TWINS", &self.twins), ("DUPEDIT", &self.dup_edits), ("REFUSED", &self.refused)] {
            for e in l.iter().take(6) { println!("  {k}: {e}"); }
        }
        for e in self.missed_list.iter().take(2) { println!("  missed: {e}"); }
    }
}

/// The name with what stands under an instance's mark blanked, as text.
fn own_text(name: &StableName) -> String {
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                if let Some(x) = m.get_mut("OfPart") { *x = serde_json::Value::Null; }
                m.values_mut().for_each(strip)
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(name).unwrap();
    strip(&mut v);
    v.to_string()
}

pub fn strict(doc: &ProfileDoc, opts: &EvalOptions, target: RecipeNodeId, all: bool) -> Tally {
    let mut out = Tally::default();
    let before = fixture::run(doc, opts);
    let mut below = BTreeSet::from([target]);
    loop {
        let more: Vec<_> = doc.ids().into_iter()
            .filter(|id| !below.contains(id) && doc.upstream(*id).iter().any(|at| below.contains(at))).collect();
        if more.is_empty() { break; }
        below.extend(more);
    }
    let mut holding = doc.clone();
    let mut held = Vec::new();
    for id in doc.ids().into_iter().filter(|id| all || below.contains(id)) {
        for (port, var) in (0u8..).zip(doc.outputs(id)) {
            let one = matches!(before.read_body(var, 0), Ok(Ok(_))) && !matches!(before.read_body(var, 1), Ok(Ok(_)));
            let Some(table) = before.table(var).filter(|_| one) else { continue };
            for (name, entry) in table.iter() {
                if !matches!(entry, Entry::Unique(_)) { continue; }
                let read = BodyRead::plain(Operand::output(id, port));
                let node = match name.kind {
                    EntityKind::Edge => Node::chamfer(read, len(0.01), vec![name.clone()]),
                    EntityKind::Face => Node::shell(read, len(0.01), opened(name.clone())),
                    _ => continue,
                };
                let (d, holder) = fixture::insert(holding, node);
                holding = d;
                held.push((var, holder, name.clone()));
            }
        }
    }
    let plan = match editor_core::continuation::splice(&holding, target) {
        Ok(p) => p.unwrap(),
        Err(e) => { out.refused.push(format!("splice: {e:?}")); return out; }
    };
    let mut seen = BTreeSet::new();
    for e in &plan.edits {
        let key = match e {
            DocEdit::SetParam { node, slot, .. } => format!("SetParam {node:?} {slot:?}"),
            DocEdit::SetMembers { node, .. } => format!("SetMembers {node:?}"),
            DocEdit::Rebind { body, from, .. } => format!("Rebind {body:?} {from:?}"),
            DocEdit::DefineVar { var, .. } => format!("DefineVar {var:?}"),
            DocEdit::SetProduct { .. } => "SetProduct".into(),
            _ => "other".into(),
        };
        if !seen.insert(key.clone()) { out.dup_edits.push(key); }
    }
    let (now, rows) = match try_deleted(&holding, target).unwrap() {
        Ok(r) => r, Err(e) => { out.refused.push(e); return out; }
    };
    let mut said: BTreeMap<String, usize> = BTreeMap::new();
    let mut names_said = BTreeSet::new();
    for r in &rows {
        if let Maintenance::StrandedSelection { name, .. } = r {
            *said.entry(format!("{:?}", r.stranded_name())).or_default() += 1;
            names_said.insert(name.name().clone());
        }
    }
    out.dup_rows = said.values().filter(|&&n| n > 1).count();
    let bare = deleted(doc, target);
    let after = fixture::run(&bare, opts);
    let gone: Vec<String> = doc.ids().into_iter().filter(|&id| bare.node(id).is_none())
        .flat_map(|id| {
            let vars = doc.outputs(id).into_iter().map(|v| serde_json::to_value(v).unwrap().to_string());
            vars.chain([serde_json::to_value(id).unwrap().to_string()])
        }).collect();
    let mut stood = BTreeMap::new();
    let mut stands = BTreeMap::new();
    let mut landed: BTreeMap<(VarId, VarId, StableName), Vec<(StableName, Place)>> = BTreeMap::new();
    for (was_in, holder, was) in held {
        if now.node(holder).is_none() { continue; }
        let select = now.selection(fixture::selection_read(&now, holder)).unwrap();
        let (is_in, [is]) = (select.body.read, select.names.as_slice()) else { panic!("one stays one") };
        let table = before.table(was_in).unwrap();
        let old = stood.entry(was_in).or_insert_with(|| places(&before, was_in, table));
        let Some(Entry::Unique(ent)) = table.lookup(&was) else { unreachable!() };
        let place = old[&ent.key].clone();
        let text = own_text(is);
        let spells = gone.iter().any(|g| text.contains(g.as_str()));
        let what = || format!("{was}\n      now {is}\n      stood {place:?}");
        if spells && *is != was { out.half.push(what()); }
        if spells && !names_said.contains(is) { out.unsaid.push(what()); }
        if select.body.is_indexed() { out.indexed += 1; continue; }
        let Some(table) = after.table(is_in) else { out.unbuilt += 1; continue };
        let new = stands.entry(is_in).or_insert_with(|| places(&after, is_in, table));
        match table.denotes(is) {
            Some(Entry::Unique(ent)) => {
                if names_said.contains(is) { out.over.push(what()); }
                let at = new[&ent.key].clone();
                landed.entry((was_in, is_in, is.clone())).or_default().push((was.clone(), place.clone()));
                let exact = new.values().any(|p| *p == place);
                match rel(&place, &at) {
                    Rel::Same => out.held += 1,
                    Rel::Overlaps if !exact => { out.held += 1; out.grown_or_trimmed += 1; }
                    Rel::Disjoint if !exact => {
                        let rest = new.iter().filter(|(k, p)| **k != ent.key && rel(&place, p) == Rel::Overlaps).count();
                        out.disjoint.push(format!("{}\n      at {at:?}; {rest} others overlap the old place; changed {}", what(), *is != was));
                    }
                    r => out.another.push(format!("{r:?} {}\n      at {at:?}; changed {}", what(), *is != was)),
                }
            }
            Some(_) => { out.missed += 1; out.missed_list.push(format!("TIE {}", what())); }
            None if new.values().any(|p| *p == place) => {
                if spells { out.told += 1 } else { out.missed += 1; out.missed_list.push(what()); }
            }
            None => out.lost += 1,
        }
    }
    for ((_, _, is), from) in landed {
        if from.len() > 1 { out.twins.push(format!("{is} <- {from:?}")); }
    }
    out
}

fn every_target(what: &str, doc: &ProfileDoc, opts: &EvalOptions) {
    for id in doc.ids() {
        if doc.outputs(id).is_empty() { continue; }
        let r = catch_unwind(AssertUnwindSafe(|| strict(doc, opts, id, true)));
        match r {
            Ok(t) => t.show(&format!("{what}, delete {id} ({})", kind(doc, id))),
            Err(_) => println!("== {what}, delete {id}: PANIC"),
        }
    }
}
fn kind(doc: &ProfileDoc, id: RecipeNodeId) -> String {
    format!("{:?}", doc.node(id).unwrap()).chars().take_while(|c| c.is_alphanumeric()).collect()
}

// ---- marks ----

/// The block two parts deep, in a host that draws the same block.
fn nested() -> Chain {
    let mut c = Chain::placed();
    let mut store = PartStore::new();
    let drawn = |id: &str| {
        let doc = ProfileDoc::empty_derived(id, Tol::witness());
        let (doc, b) = block(doc, (0.0, 4.0), (0.0, 3.0), 2.0);
        let (doc, stood) = fixture::insert(doc, fixture::stood(b));
        (doc, b, stood)
    };
    let product = |doc: ProfileDoc, at| doc.apply(&DocEdit::SetProduct { product: Some(Operand::Node(at)) }, Tol::witness()).unwrap().doc;
    let (inner, _, s) = drawn("rc-inner");
    let inner = store.insert(product(inner, s), Tol::witness());
    // The middle part: a slot cut in its copy of the inner one.
    let (mid, _, beside) = drawn("rc-mid");
    let (mid, copy) = fixture::insert(mid, fixture::mated_instance(inner));
    let (mid, bar) = block(mid, (3.0, 3.4), (1.0, 2.0), 9.0);
    let (mid, bar) = fixture::slid(mid, beside, bar, [0.0, 0.0, -1.0]);
    let (mid, cut) = fixture::insert(mid, Node::Subtract { from: read(copy), tool: listed(&[bar]) });
    let mid = store.insert(product(mid, cut), Tol::witness());
    let (host, b, beside) = drawn("rc-host");
    let (host, copy) = fixture::insert(host, fixture::mated_instance(mid));
    c.doc = host; c.block = b; c.beside = beside; c.end = Operand::output(copy, 0); c.opts = with_resolver(store);
    c
}

#[test]
fn rc_nested_marks() {
    for (n, mk) in [("nested", nested as fn() -> Chain), ("placed", Chain::placed), ("plain", Chain::new)] {
        let mut c = mk();
        let (part, notch, boss) = (c.at(), c.notch(), c.bar((1.0, 2.0), (1.0, 2.0), (1.0, 3.0)));
        c.cut_by(part, &[notch]);
        let bev = c.bevel(1);
        let uni = c.unite(&[bev, boss]);
        let slot = c.bar((2.0, 2.3), (-1.0, 1.5), (1.5, 9.0));
        let last = c.cut_by(uni, &[slot]);
        let all = c.bar((0.5, 21.0), (-20.0, 20.0), (-20.0, 20.0));
        c.intersect(&[last, all]);
        c.bevel(2);
        every_target(n, &c.doc, &c.opts);
    }
}

/// A row of a part's copies: members over marks.
#[test]
fn rc_family_of_copies() {
    for (n, mk) in [("nested", nested as fn() -> Chain), ("placed", Chain::placed)] {
        let mut c = mk();
        let inst = c.at();
        let (doc, _, row) = fixture::row(c.doc.clone(), inst, ("k", 3), TargetAxis::X, 10.0);
        c.doc = doc;
        let m = |i| BodyRead::indexed(Operand::Node(row), vec![Formula::count(i)]);
        let edge = {
            let (d, one) = fixture::member(c.doc.clone(), row, 0);
            let probe = Chain { doc: d, end: Operand::output(one, 0), ..c.clone() };
            let name = probe.upright(0);
            match name.path.as_slice() { [RoleSeg::Member { of, .. }] => of.name().clone(), _ => name.clone() }
        };
        let bev = c.insert(Node::chamfer(m(0), len(0.25), vec![edge]));
        let boss = c.bar((1.0, 12.0), (1.0, 2.0), (1.0, 3.0));
        let uni = c.insert(Node::Union { members: Bodies::spelled(vec![read(bev), m(1), read(boss)]) });
        c.end = Operand::output(uni, 0);
        let slot = c.bar((2.0, 2.3), (-1.0, 1.5), (1.5, 9.0));
        let cut = c.cut_by(uni, &[slot]);
        c.shifted(cut, [0.0, 7.0, 0.0]);
        let ev = fixture::run(&c.doc, &c.opts);
        for id in c.doc.ids() { if ev.stand(id).is_err() { println!("   family {n}: {id} {:?}", ev.node_error(id).map(|e| &e.kind)); } }
        every_target(&format!("family {n}"), &c.doc, &c.opts);
    }
}

/// A fillet written once per member, its member 1 read by what follows; the fillet deleted.
#[test]
fn rc_each_member_filleted() {
    for (n, mk) in [("plain", Chain::new as fn() -> Chain), ("placed", Chain::placed)] {
        for between in ["nothing", "chamfer", "copy", "union", "cut"] {
            let build = |filleted: bool| {
                let mut c = mk();
                let inst = c.at();
                let near = c.upright(0);
                let (doc, _, row) = fixture::row(c.doc.clone(), inst, ("k", 2), TargetAxis::X, 10.0);
                c.doc = doc;
                let here = fixture::member_here(&c.doc, Operand::Node(row));
                let at = |fam: RecipeNodeId| BodyRead::indexed(Operand::Node(fam), vec![Formula::count(1)]);
                let corner = |c: &Chain, fam: RecipeNodeId, i: usize| {
                    let (d, one) = fixture::member(c.doc.clone(), fam, 1);
                    let name = Chain { doc: d, end: Operand::output(one, 0), ..c.clone() }.upright(i);
                    // Read alone, a member's names do not say which it is.
                    match name.path.as_slice() { [RoleSeg::Member { of, .. }] => of.name().clone(), _ => name.clone() }
                };
                let (gone, fam) = if filleted {
                    let fl = c.insert(Node::fillet(here, len(0.25), vec![near]));
                    c.doc = fixture::yielded(c.doc.clone(), fl);
                    (Some(fl), fl)
                } else { (None, row) };
                let mid = match between {
                    "nothing" => None,
                    "chamfer" => { let e = corner(&c, fam, 1); Some(c.insert(Node::chamfer(at(fam), len(0.25), vec![e]))) }
                    "copy" => Some(c.insert(fixture::stood(at(fam)))),
                    "union" => { let b = c.bar((11.0, 12.0), (1.0, 2.0), (1.0, 3.0)); Some(c.insert(Node::Union { members: Bodies::spelled(vec![at(fam), read(b)]) })) }
                    _ => { let b = c.bar((11.0, 12.0), (1.0, 2.0), (-1.0, 3.0)); Some(c.insert(Node::Subtract { from: at(fam), tool: listed(&[b]) })) }
                };
                let last = match mid {
                    None => { let e = corner(&c, fam, 2); c.insert(Node::chamfer(at(fam), len(0.25), vec![e])) }
                    Some(m) => { c.end = Operand::output(m, 0); c.put(Step::Chamfer(2), 0.0) }
                };
                (c, gone, last)
            };
            let r = catch_unwind(AssertUnwindSafe(|| {
                let (w, gone, last) = build(true);
                let b = built(&w.doc, last, &w.opts);
                let a = match try_deleted(&w.doc, gone.unwrap()) {
                    None => "splice refuses".into(),
                    Some(Err(e)) => format!("door refuses {e}"),
                    Some(Ok((d, rows))) => format!("{:?} rows {}", built(&d, last, &w.opts), rows.iter().filter(|r| r.stranded_name().is_some()).count()),
                };
                let (wo, _, last) = build(false);
                println!("== each {n}, {between}: with {b:?}; after {a}; without {:?}", built(&wo.doc, last, &wo.opts));
            }));
            if r.is_err() { println!("== each {n}, {between}: PANIC"); }
        }
    }
}

// ---- a picked piece of a copy ----

#[test]
fn rc_picked_piece() {
    let mut store = PartStore::new();
    let doc = ProfileDoc::empty_derived("rc-pick-part", Tol::witness());
    let (doc, b) = block(doc, (0.0, 4.0), (0.0, 3.0), 2.0);
    let (doc, one) = fixture::insert(doc, fixture::stood(b));
    let (doc, far) = block(doc, (20.0, 24.0), (0.0, 3.0), 2.0);
    let (doc, two) = fixture::insert(doc, fixture::stood(far));
    let (doc, both) = fixture::insert(doc, Node::Assemble { members: listed(&[one, two]) });
    let near = doc.output(one, 0).unwrap();
    let doc = doc.apply(&DocEdit::SetProduct { product: Some(Operand::Node(both)) }, Tol::witness()).unwrap().doc;
    let part = store.insert(doc, Tol::witness());
    let mut c = Chain::new();
    let (doc, beside) = fixture::insert(c.doc.clone(), fixture::stood(c.block));
    let (doc, inst) = fixture::insert(doc, fixture::mated_instance(part));
    c.doc = doc; c.beside = beside; c.opts = with_resolver(store);
    let pick = Operand::pick(Operand::Node(inst), vec![near]);
    let notch = c.notch();
    let cut = c.insert(Node::Subtract { from: BodyRead::plain(pick), tool: listed(&[notch]) });
    c.end = Operand::output(cut, 0);
    c.bevel(1);
    let bev = c.at();
    let boss = c.boss();
    let uni = c.unite(&[bev, boss]);
    let slot = c.bar((3.0, 3.4), (-1.0, 0.3), (-1.0, 9.0));
    c.cut_by(uni, &[slot]);
    c.put(Step::Split, 0.0);
    every_target("picked", &c.doc, &c.opts);
}

// ---- two names that come back as one ----

/// Drafts wall 3 of the block about z = 1.
fn mid_draft(c: &mut Chain, body: RecipeNodeId) -> RecipeNodeId {
    let wall = fixture::fname(c.block, fixture::wall(&c.doc, c.block, 3));
    let up = Operand::select(Operand::output(c.beside, 0), vec![fixture::prism_edges(&c.doc, c.block, 4)[2].clone()]);
    let neutral = fixture::plane_on(&c.doc, c.beside, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    c.insert(Node::draft(read(body), vec![wall], neutral.read, fixture::axis(up), ang(0.05)))
}

#[test]
fn rc_two_names_become_one() {
    let mut c = Chain::new();
    let a = c.block;
    let d = mid_draft(&mut c, a);
    let all = c.bar((-20.0, 20.0), (-20.0, 20.0), (-20.0, 20.0));
    for op in ["union", "cut list"] {
        let mut c = c.clone();
        let u = if op == "union" { c.unite(&[a, d]) } else { c.cut_by(all, &[a, d]) };
        let ev = fixture::run(&c.doc, &c.opts);
        println!("== {op} {:?} {:?}", ev.node_error(d).map(|e| &e.kind), ev.node_error(u).map(|e| &e.kind));
        let Some(t) = ev.table_at(u) else { continue };
        let wall = fixture::fname(a, fixture::wall(&c.doc, a, 3));
        let both: Vec<_> = t.iter().map(|(n, _)| n.clone()).filter(|n| matches!(n.path.as_slice(), [RoleSeg::From { of, .. }] if *of.name() == wall)).collect();
        println!("   walls {both:?}");
        if both.len() < 2 { continue; }
        let h = c.insert(Node::shell(read(u), len(0.1), Some(topo::Opening { faces: [both[0].clone(), both[1].clone()].into(), mode: topo::OpeningMode::Flat })));
        match try_deleted(&c.doc, d) {
            Some(Ok((doc, rows))) => println!("   applied: now {:?}; rows {rows:?}; u {:?}", fixture::selected(&doc, fixture::selection_read(&doc, h)), fixture::run(&doc, &c.opts).node_error(u).map(|e| &e.kind)),
            Some(Err(e)) => println!("   door refused {e}"),
            None => println!("   splice refused"),
        }
        strict(&c.doc, &c.opts, d, false).show(op);
    }
}

// ---- a union's member read through a source whose body goes for good ----

#[test]
fn rc_source_that_goes() {
    let mut c = Chain::new();
    let boss = c.boss();
    let (doc, x) = block(c.doc.clone(), (3.0, 3.5), (1.0, 2.0), 3.0);
    c.doc = doc;
    let copy = c.shifted(x, [0.0, 0.0, 0.5]);
    for through in [false, true] {
        let mut c = c.clone();
        let m: BodyRead<Formula> = if through {
            let name = VarName::new("src").unwrap();
            let edit = DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Source(read(copy)) };
            c.doc = c.doc.apply(&edit, Tol::witness()).unwrap().doc;
            BodyRead::plain(Operand::Name(name))
        } else { read(copy) };
        let u = c.insert(Node::Union { members: Bodies::spelled(vec![read(c.block), read(boss), m]) });
        let ev = fixture::run(&c.doc, &c.opts);
        let names: Vec<_> = ev.table_at(u).unwrap().iter().filter(|(n, e)| n.kind == EntityKind::Edge && matches!(e, Entry::Unique(_)) && format!("{n:?}").contains(&format!("{x:?}"))).map(|(n, _)| n.clone()).collect();
        let hs: Vec<_> = names.iter().map(|n| c.insert(Node::chamfer(read(u), len(0.05), vec![n.clone()]))).collect();
        let (doc, rows) = try_deleted(&c.doc, copy).unwrap().unwrap();
        let ev = fixture::run(&doc, &c.opts);
        let broken = hs.iter().filter(|&&h| ev.stand(h).is_err()).count();
        let told = rows.iter().filter(|r| r.stranded_name().is_some()).count();
        println!("== source {through}: {} names, union stands {}, {broken} selections broken, {told} rows said; all rows {}; first {}", names.len(), ev.stand(u).is_ok(), rows.len(), names[0]);
    }
}

// ---- what the row about a name that never resolved holds now ----

#[test]
fn rc_never_resolved_premise() {
    let mut chain = Chain::placed();
    let copy = chain.end.clone();
    let bare = chain.upright(2);
    chain.put(Step::Chamfer(1), 0.0);
    let past = chain.upright(2);
    let held = chain.insert(Node::chamfer(BodyRead::plain(copy), len(0.25), vec![past.clone()]));
    let ev = fixture::run(&chain.doc, &chain.opts);
    println!("== premise: same name {}, the held selection's chamfer builds {}", bare == past, ev.stand(held).is_ok());
}

// ---- their recipes, every node deleted ----

#[test]
fn rc_recipes_every_target() {
    for (what, recipe) in RECIPES {
        let (c, _) = recipe();
        every_target(what, &c.doc, &c.opts);
    }
}

// ---- shared walls, edges and lines ----

#[test]
fn rc_shared() {
    type R = (&'static str, fn() -> Chain);
    let rows: [R; 7] = [
        ("two slots on one line", || {
            let mut c = Chain::new();
            let a = c.bar((1.0, 1.5), (-1.0, 1.0), (1.0, 4.0));
            let b = c.bar((2.5, 3.0), (-1.0, 1.0), (1.0, 4.0));
            let x = c.cut_by(c.block, &[a]);
            let y = c.cut_by(x, &[b]);
            let boss = c.bar((0.5, 3.5), (1.0, 2.0), (1.0, 3.0));
            c.unite(&[y, boss]);
            c
        }),
        ("a boss's wall meets the top on both sides of a slot", || {
            let mut c = Chain::new();
            let boss = c.bar((0.5, 3.5), (1.0, 2.0), (1.0, 3.0));
            let u = c.unite(&[c.block, boss]);
            let slot = c.bar((1.5, 2.0), (0.0, 1.5), (1.5, 2.5));
            let v = c.cut_by(u, &[slot]);
            let slot2 = c.bar((2.5, 3.0), (0.0, 1.5), (1.5, 2.5));
            let w = c.cut_by(v, &[slot2]);
            c.shifted(w, [0.0, 9.0, 0.0]);
            c
        }),
        ("a filler makes two stretches one", || {
            let mut c = Chain::new();
            let slot = c.bar((1.5, 2.0), (-1.0, 1.5), (1.0, 2.5));
            let v = c.cut_by(c.block, &[slot]);
            let fill = c.bar((1.5, 2.0), (0.0, 1.0), (1.0, 2.0));
            let w = c.unite(&[v, fill]);
            let boss = c.bar((0.5, 3.5), (0.5, 2.0), (1.5, 3.0));
            let z = c.unite(&[w, boss]);
            let s2 = c.bar((3.0, 3.2), (-1.0, 1.0), (1.0, 9.0));
            c.cut_by(z, &[s2]);
            c
        }),
        ("a slot's seam on another stretch once an intersect goes", || {
            let mut c = Chain::new();
            let half = c.bar((-1.0, 2.0), (-1.0, 9.0), (-1.0, 9.0));
            let i = c.intersect(&[c.block, half]);
            let slot = c.bar((1.0, 3.0), (1.0, 2.0), (1.0, 9.0));
            let v = c.cut_by(i, &[slot]);
            let plug = c.bar((0.5, 2.0), (0.5, 2.5), (0.5, 2.0));
            let w = c.unite(&[v, plug]);
            c.cut_by(w, &[slot]);
            c
        }),
        ("a covered stretch and a trimmed block", || {
            let mut c = Chain::new();
            let half = c.bar((-1.0, 2.0), (-1.0, 9.0), (-1.0, 9.0));
            let boss = c.bar((1.0, 3.0), (1.0, 2.0), (1.0, 3.0));
            let i = c.intersect(&[c.block, half]);
            let u = c.unite(&[i, boss]);
            let cov = c.bar((0.5, 2.0), (0.5, 1.5), (1.0, 2.5));
            let v = c.unite(&[u, cov]);
            c.unite(&[v, c.block]);
            c
        }),
        ("flush bosses in a row", || {
            let mut c = Chain::new();
            let a = c.bar((0.0, 1.0), (0.0, 1.0), (1.0, 3.0));
            let b = c.bar((1.0, 2.0), (0.0, 1.0), (1.0, 3.0));
            let d = c.bar((2.5, 3.5), (0.0, 1.0), (1.0, 3.0));
            let u = c.unite(&[c.block, a]);
            let v = c.unite(&[u, b]);
            let w = c.unite(&[v, d]);
            let s = c.bar((-1.0, 9.0), (0.4, 0.6), (2.5, 9.0));
            c.cut_by(w, &[s]);
            c
        }),
        ("a lump cut by drafted and plain walls", || {
            let mut c = Chain::new();
            let a = c.block;
            let d = mid_draft(&mut c, a);
            let u = c.unite(&[a, d]);
            let s = c.bar((-1.0, 9.0), (1.0, 2.0), (1.5, 9.0));
            c.cut_by(u, &[s]);
            c
        }),
    ];
    for (what, mk) in rows {
        match catch_unwind(mk) {
            Ok(c) => {
                let ev = fixture::run(&c.doc, &c.opts);
                for id in c.doc.ids() { if ev.stand(id).is_err() { println!("   {what}: {id} {:?}", ev.node_error(id).map(|e| &e.kind)); } }
                every_target(what, &c.doc, &c.opts)
            }
            Err(_) => println!("== {what}: did not draw"),
        }
    }
}

// ---- random, on a grid, so that walls and lines are shared ----

#[test]
fn rc_grid() {
    let mut rng = test_utils::fuzz::start("recheck-11560-grid");
    let mut sum = Tally::default();
    let (mut deletes, mut drawn) = (0, 0);
    for case in 0..test_utils::fuzz::scaled(40) {
        let mut chain = match rng.below(5) { 0 => Chain::placed(), 1 => nested(), _ => Chain::new() };
        let mut ends = vec![chain.at()];
        let mut log = Vec::new();
        for _ in 0..3 + rng.below(4) {
            let mut next = chain.clone();
            let (kind, end) = (rng.below(16), chain.at());
            let mut span = |lo: usize, n: usize, w: usize| { let a = (lo + rng.below(n)) as f64 * 0.5 - 1.0; (a, a + 0.5 * (1 + rng.below(w)) as f64) };
            let (x, y, z) = (span(1, 9, 6), span(1, 7, 5), span(1, 5, 5));
            let (x2, y2, z2) = (span(1, 9, 6), span(1, 7, 5), span(1, 5, 5));
            let old = ends[rng.below(ends.len())];
            let corner = rng.below(4);
            let put = catch_unwind(AssertUnwindSafe(|| {
                match kind {
                    0 => { next.bevel(corner); }
                    1 => { next.put(Step::Fillet(corner), 0.0); }
                    2 => { next.put(Step::Split, 0.0); }
                    3 => { let (d, p) = fixture::stood_in(next.doc.clone(), end, next.beside); next.doc = d; next.end = Operand::output(p, 0); }
                    4 | 5 | 6 => { let b = next.bar(x, y, z); next.unite(&[end, b]); }
                    7 | 8 | 9 => { let b = next.bar(x, y, z); next.cut_by(end, &[b]); }
                    10 => { let b = next.bar(x, y, z); let d = next.bar(x2, y2, z2); next.cut_by(end, &[b, d]); }
                    11 => { let b = next.bar(x, y, z); let d = next.bar(x2, y2, z2); next.unite(&[end, b, d]); }
                    12 => { let b = next.bar((-5.0, 9.0), (-5.0, y.1.max(1.0)), (-5.0, 9.0)); next.intersect(&[end, b]); }
                    13 => { next.unite(&[end, old]); }
                    14 => { let b = next.shifted(old, [x.1, 0.0, 0.0]); next.unite(&[end, b]); }
                    _ => { next.intersect(&[end, old]); }
                }
                let ev = fixture::run(&next.doc, &next.opts);
                assert!(next.doc.ids().into_iter().all(|id| ev.stand(id).is_ok()));
            }));
            if put.is_ok() {
                log.push(format!("{kind} x{x:?} y{y:?} z{z:?} / x{x2:?} y{y2:?} z{z2:?} old {old} corner {corner}"));
                ends.push(next.at());
                chain = next;
            }
        }
        drawn += 1;
        let ids: Vec<_> = chain.doc.ids().into_iter().filter(|&id| id != chain.beside && !chain.doc.outputs(id).is_empty()).collect();
        for _ in 0..2 {
            let target = ids[rng.below(ids.len())];
            let r = catch_unwind(AssertUnwindSafe(|| strict(&chain.doc, &chain.opts, target, false)));
            match r {
                Ok(t) => {
                    deletes += 1;
                    if !(t.half.is_empty() && t.unsaid.is_empty() && t.another.is_empty() && t.disjoint.is_empty() && t.over.is_empty() && t.twins.is_empty() && t.dup_edits.is_empty()) || t.refused.iter().any(|r| !r.starts_with("splice")) {
                        t.show(&format!("case {case} delete {target} ({}) of {log:#?}", kind(&chain.doc, target)));
                    }
                    sum.add(t);
                }
                Err(_) => println!("case {case}: PANIC deleting {target} of {log:?}"),
            }
        }
    }
    println!("GRID drawn {drawn}, deletes {deletes}: held {} moved {} lost {} told {} missed {} unbuilt {} half {} unsaid {} another {} disjoint {} over {} twins {} dupedits {} refused {}",
        sum.held, sum.grown_or_trimmed, sum.lost, sum.told, sum.missed, sum.unbuilt, sum.half.len(), sum.unsaid.len(), sum.another.len(), sum.disjoint.len(), sum.over.len(), sum.twins.len(), sum.dup_edits.len(), sum.refused.len());
}

/// How often one action says one stranded name, and how.
#[test]
fn rc_rows_said() {
    let mut c = Chain::new();
    let boss = c.boss();
    let u = c.unite(&[c.block, boss]);
    let ev = fixture::run(&c.doc, &c.opts);
    let x = c.doc.ids().into_iter().find(|id| *id != c.block && matches!(c.doc.node(*id), Some(Node::Extrude { .. }))).unwrap();
    let profile = c.doc.upstream(x).into_iter().find(|p| matches!(c.doc.node(*p), Some(Node::Profile(_)))).unwrap();
    // an edge of the boss, and the seam at its foot, each past the union
    let names: Vec<_> = ev.table_at(u).unwrap().iter().filter(|(n, e)| n.kind == EntityKind::Edge && matches!(e, Entry::Unique(_)))
        .map(|(n, _)| n.clone()).collect();
    let of_boss = names.iter().find(|n| matches!(n.path.as_slice(), [RoleSeg::From { of, .. }] if of.name().node == x)).unwrap().clone();
    let foot = names.iter().find(|n| matches!(n.path.as_slice(), [RoleSeg::Seam { .. }])).unwrap().clone();
    let third = c.bar((3.0, 3.5), (1.0, 2.0), (1.0, 3.0));
    for three in [false, true] {
        let mut c = c.clone();
        let (u, map): (_, Box<dyn Fn(&StableName) -> StableName>) = if three {
            let v = c.unite(&[c.block, boss, third]);
            (v, Box::new(move |n: &StableName| StableName { kind: n.kind, node: v, path: n.path.clone() }))
        } else { (u, Box::new(|n: &StableName| n.clone())) };
        let bev = c.bevel(2);
        for n in [&of_boss, &foot] { c.insert(Node::chamfer(read(bev), len(0.05), vec![map(n)])); }
        for (t, what) in [(boss, "placement"), (x, "extrude"), (profile, "profile")] {
            let (_, rows) = try_deleted(&c.doc, t).unwrap().unwrap();
            let said: Vec<_> = rows.iter().filter(|r| r.stranded_name().is_some()).map(|r| format!("{r}")).collect();
            println!("\n== three {three}, delete the {what}: {} rows about 2 names", said.len());
            for s in said { println!("     {s}"); }
        }
    }
}

/// What the row's own oracle says of a face that came back on another area of its plane.
#[test]
fn rc_oracle_on_faces() {
    let was = vec![[0, 1500000, 1500000], [0, 1500000, 2000000], [1000000, 1500000, 1500000], [1000000, 1500000, 2000000]];
    let now = vec![[1000000, 1500000, 500000], [1000000, 1500000, 1000000], [1500000, 1500000, 500000], [1500000, 1500000, 1000000]];
    println!("\n== oracle accepts a disjoint face: {}; mine says {:?}", same_carrier(&was, &now, false), rel(&was, &now));
}
