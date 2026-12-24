//! PROBE, not a contract: the tables of today with `From` taken off at
//! every operation and a mark put on by what copies a body.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::collections::{BTreeMap, BTreeSet};

use crate::blocks::{block, block_on};
use crate::fixture::{self, len};
use editor_core::{
    Bodies, BodyRead, DocEdit, EntityKind, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId,
    VarId,
    names::{EntityKey, Entry, NameTable, VerbatimEdge, verbatim_edge},
};
use geom_core::{Point3, Tol};
use serde_json::Value;

/// Names whose maker the walk did not reach, by where they are read and
/// what made them.
static NOWHERE: std::sync::Mutex<BTreeMap<String, usize>> = std::sync::Mutex::new(BTreeMap::new());

fn nowhere(doc: &ProfileDoc, how: &str, at: RecipeNodeId, to: RecipeNodeId, v: &Value) {
    let made = doc
        .node(to)
        .map_or_else(|| "a node not here".to_owned(), |_| kind(doc, to));
    let seg = v["path"][0].as_object().map_or_else(
        || v["path"][0].to_string(),
        |m| m.keys().next().unwrap().clone(),
    );
    *NOWHERE
        .lock()
        .unwrap()
        .entry(format!("{how} at {} of {made}: {seg}", kind(doc, at)))
        .or_default() += 1;
}

const SETS: [&str; 4] = ["Merged", "Borders", "Keeps", "EdgeCrossing"];

struct W<'a> {
    doc: &'a ProfileDoc,
    /// Put the copy mark on.
    mark: bool,
    /// Drop the node of a seam or a crossing.
    free: bool,
    /// Keep the read that a `⊔` puts on.
    asm: bool,
    /// A cell a draft moved is said as the draft's.
    draft: bool,
}

impl W<'_> {
    fn id(v: &Value) -> Option<RecipeNodeId> {
        serde_json::from_value(v.clone()).ok()
    }
    /// What a name `v` of `to` came through, read at `from`, outermost
    /// first, and whether it is a part's.
    fn chain(
        &self,
        from: RecipeNodeId,
        to: RecipeNodeId,
        own_row: bool,
    ) -> Option<(Vec<(RecipeNodeId, bool)>, bool)> {
        let (mut at, mut out) = (from, vec![]);
        loop {
            let edge = verbatim_edge(self.doc, self.doc.node(at)?);
            let copies = matches!(edge, Some(VerbatimEdge::Copied { .. }));
            if at == to && (own_row || !copies) {
                return Some((out, false));
            }
            let edge = edge?;
            match edge {
                VerbatimEdge::Copied { source: None } => {
                    out.push((at, false));
                    return Some((out, true));
                }
                VerbatimEdge::Copied { .. } | VerbatimEdge::Reflected { .. } => {
                    out.push((at, false))
                }
                VerbatimEdge::Drafted { .. } => out.push((at, true)),
                VerbatimEdge::Intact { .. } => {}
            }
            at = self.doc.read_operation(edge.carried_read()?)?;
        }
    }
    fn moved(&self, draft: RecipeNodeId, raw: &Value) -> bool {
        if raw["kind"] != "Face" {
            return true;
        }
        let Some(VerbatimEdge::Drafted { walls, .. }) = self
            .doc
            .node(draft)
            .and_then(|n| verbatim_edge(self.doc, n))
        else {
            panic!()
        };
        let sel = self.doc.selection(walls).unwrap();
        serde_json::to_value(&sel.names)
            .unwrap()
            .to_string()
            .contains(&raw.to_string())
    }
    /// `v`, a name read in the table of `at`.
    fn name(&self, at: RecipeNodeId, v: &Value) -> Value {
        let to = Self::id(&v["node"]).unwrap();
        let own_row = v["path"][0] == "OutputBody" || v["path"][0].get("OutputBody").is_some();
        let Some((chain, part)) = self.chain(at, to, own_row) else {
            nowhere(self.doc, "read", at, to, v);
            return self.unwrapped(to, v);
        };
        let inner = if part {
            v.clone()
        } else {
            self.unwrapped(to, v)
        };
        chain.into_iter().rev().fold(inner, |of, (n, draft)| {
            let on = if draft {
                self.draft && self.moved(n, v)
            } else {
                self.mark
            };
            if !on {
                return of;
            }
            let seg = if draft { "Drafted" } else { "Copy" };
            serde_json::json!({"kind": of["kind"], "node": n, "path": [{seg: of}]})
        })
    }
    /// `v` in its minter's own table.
    fn unwrapped(&self, node: RecipeNodeId, v: &Value) -> Value {
        let mut m = v.as_object().unwrap().clone();
        let path = m["path"].as_array().unwrap().clone();
        let rest: Vec<Value> = path[1..].iter().map(|s| self.inside(node, s)).collect();
        if let Some(f) = path[0].get("From") {
            let read: VarId = serde_json::from_value(f["read"].clone()).unwrap();
            let below = self.doc.read_operation(read).unwrap();
            let of = self.name(below, &f["of"]);
            if self.asm && matches!(self.doc.node(node), Some(Node::Assemble { .. })) {
                let mut p = vec![serde_json::json!({"From": {"read": f["read"], "of": of}})];
                p.extend(rest);
                m.insert("path".into(), Value::Array(p));
                return Value::Object(m);
            }
            return Self::extend(of, rest);
        }
        let first = self.inside(node, &path[0]);
        if let Some([one]) = first
            .get("Merged")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
        {
            return Self::extend(one.clone(), rest);
        }
        let meets = ["Seam", "Crossing", "EdgeCrossing"]
            .iter()
            .any(|k| path[0].get(*k).is_some());
        if self.free && meets {
            m.insert("node".into(), Value::Null);
        }
        let mut p = vec![first];
        p.extend(rest);
        m.insert("path".into(), Value::Array(p));
        Value::Object(m)
    }
    fn extend(mut n: Value, rest: Vec<Value>) -> Value {
        n["path"].as_array_mut().unwrap().extend(rest);
        n
    }
    /// What a segment of `node` holds.
    fn inside(&self, node: RecipeNodeId, v: &Value) -> Value {
        match v {
            Value::Object(m) if m.contains_key("path") && m.contains_key("node") => {
                let to = Self::id(&m["node"]);
                if to == Some(node) || to.is_none() {
                    return self.unwrapped(node, v);
                }
                // Read in one of the inputs' tables.
                let up = self.doc.upstream(node).into_iter();
                let mut at = up
                    .clone()
                    .find(|&u| matches!(self.chain(u, to.unwrap(), false), Some((_, false))));
                at = at.or_else(|| {
                    up.into_iter()
                        .find(|&u| self.chain(u, to.unwrap(), false).is_some())
                });
                match at {
                    Some(at) => self.name(at, v),
                    None => {
                        nowhere(self.doc, "cited", node, to.unwrap(), v);
                        self.unwrapped(to.unwrap(), v)
                    }
                }
            }
            Value::Object(m) => {
                let mut out = serde_json::Map::new();
                for (k, v) in m {
                    let mut v = self.inside(node, v);
                    if k == "Merged" {
                        let flat: Vec<Value> = v
                            .as_array()
                            .unwrap()
                            .iter()
                            .flat_map(|c| match c["path"].as_array().unwrap().as_slice() {
                                [one] if one.get("Merged").is_some() => {
                                    one["Merged"].as_array().unwrap().clone()
                                }
                                _ => vec![c.clone()],
                            })
                            .collect();
                        v = Value::Array(flat);
                    }
                    if let Some(a) = v.as_array_mut() {
                        if SETS.contains(&k.as_str()) || k == "Ends" {
                            a.sort_by_key(ToString::to_string);
                        }
                        if ["Merged", "Borders", "Keeps"].contains(&k.as_str()) {
                            a.dedup();
                        }
                    }
                    if k == "Seam" {
                        let (a, b) = (v["a"].clone(), v["b"].clone());
                        if b.to_string() < a.to_string() {
                            v = serde_json::json!({"a": b, "b": a});
                        }
                    }
                    out.insert(k.clone(), v);
                }
                Value::Object(out)
            }
            Value::Array(a) => a.iter().map(|v| self.inside(node, v)).collect(),
            other => other.clone(),
        }
    }
}

fn kind(doc: &ProfileDoc, n: RecipeNodeId) -> String {
    let s = format!("{:?}", doc.node(n).unwrap());
    s.split([' ', '{', '(']).next().unwrap().to_owned()
}

/// The names of the faces across `f`'s edges, with multiplicity taken off.
fn rim(
    names: &BTreeMap<String, String>,
    body: &topo::Body<f64>,
    f: topo::FaceKey,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (he, _) in body.half_edges() {
        if body.face_of_half_edge(he) == Some(f) {
            let over = body.face_of_half_edge(body.mate(he).unwrap()).unwrap();
            out.insert(names[&format!("{over:?}")].clone());
        }
    }
    out
}

/// Whether what a gather's member calls `n` is still a row, at every
/// gather: (held today, how it stands by origin) to a count.
fn resolves(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    asm: bool,
) -> (
    BTreeMap<(&'static str, &'static str, &'static str), usize>,
    usize,
) {
    let w = W {
        doc,
        mark: true,
        free: false,
        asm,
        draft: false,
    };
    let (mut out, mut skipped) = (BTreeMap::new(), 0);
    for &g in &ev.order {
        let (what, reads): (&str, Vec<BodyRead<_>>) = match doc.node(g).unwrap() {
            Node::Union { members, .. } => ("union", members.reads().cloned().collect()),
            Node::Intersect { members, .. } => ("intersect", members.reads().cloned().collect()),
            Node::Assemble { members, .. } => ("assemble", members.reads().cloned().collect()),
            Node::Subtract { from, tool } => (
                "cut",
                core::iter::once(from)
                    .chain(tool.reads())
                    .cloned()
                    .collect(),
            ),
            _ => continue,
        };
        let Some(table) = ev.table_at(g) else {
            continue;
        };
        let mut rows: BTreeMap<String, usize> = BTreeMap::new();
        let mut merged: BTreeSet<String> = BTreeSet::new();
        let mut today: BTreeSet<String> = BTreeSet::new();
        for (n, _) in table.iter() {
            let raw = serde_json::to_value(n).unwrap();
            today.insert(raw.to_string());
            let new = w.name(g, &raw);
            if let Some(set) = new["path"][0].get("Merged").and_then(Value::as_array) {
                merged.extend(set.iter().map(ToString::to_string));
            }
            *rows.entry(new.to_string()).or_default() += 1;
        }
        for read in reads {
            let Some(t) = ev.table(read.read).filter(|_| read.at.is_empty()) else {
                skipped += 1;
                continue;
            };
            for (n, _) in t
                .iter()
                .filter(|(n, _)| matches!(n.kind, EntityKind::Face | EntityKind::Edge))
            {
                let of = serde_json::to_value(n).unwrap();
                let wrapped = serde_json::json!({"kind": of["kind"], "node": g, "path": [{"From": {"read": read.read, "of": of}}]});
                let new = w.name(g, &wrapped).to_string();
                let by = match rows.get(&new) {
                    Some(1) => "one row",
                    Some(_) => "SEVERAL ROWS",
                    None if merged.contains(&new) => "only inside a Merged",
                    None => "no row",
                };
                let was = if today.contains(&wrapped.to_string()) {
                    "held today"
                } else {
                    "not today"
                };
                *out.entry((what, was, by)).or_default() += 1;
            }
        }
    }
    (out, skipped)
}

#[derive(Default, Clone, Copy)]
struct Tally {
    rows: usize,
    ties: usize,
    shared: usize,
    from: usize,
    only: usize,
    wholes: usize,
}

fn nested(v: &Value, key: &str) -> usize {
    match v {
        Value::Object(m) => m
            .iter()
            .map(|(k, v)| usize::from(k == key) + nested(v, key))
            .sum(),
        Value::Array(a) => a.iter().map(|v| nested(v, key)).sum(),
        _ => 0,
    }
}

/// A `Merged` whose every member is one face or a piece of it.
fn merged_with_itself(v: &Value) -> bool {
    let Some(set) = v["path"][0].get("Merged").and_then(Value::as_array) else {
        return false;
    };
    let bases: BTreeSet<String> = set
        .iter()
        .map(|m| {
            let mut m = m.clone();
            m["path"]
                .as_array_mut()
                .unwrap()
                .retain(|s| s.get("Fragment").is_none());
            m.to_string()
        })
        .collect();
    bases.len() == 1
}

fn say(title: &str, doc: &ProfileDoc, ev: &Evaluation<f64>, loud: bool) -> Vec<Tally> {
    let mut all = vec![];
    for (mark, asm, draft) in [
        (false, false, false),
        (false, true, false),
        (true, false, false),
        (true, true, false),
        (true, true, true),
    ] {
        let w = W {
            doc,
            mark,
            free: false,
            asm,
            draft,
        };
        let mut t = Tally::default();
        let mut egs = vec![];
        for &n in &ev.order {
            for table in fixture::tables(ev, n) {
                let mut by: BTreeMap<String, Vec<(EntityKey, String)>> = BTreeMap::new();
                let mut faces = BTreeMap::new();
                for (name, e) in table.iter() {
                    t.rows += 1;
                    let raw = serde_json::to_value(name).unwrap();
                    let new = w.name(n, &raw);
                    t.from += usize::from(nested(&raw, "From") > 0);
                    t.only += usize::from(nested(&new, "From") > 0);
                    t.wholes += usize::from(merged_with_itself(&new));
                    let Entry::Unique(r) = e else {
                        t.ties += 1;
                        continue;
                    };
                    if let EntityKey::Face(f) = r.key {
                        faces.insert(format!("{f:?}"), new.to_string());
                    }
                    by.entry(new.to_string())
                        .or_default()
                        .push((r.key, raw.to_string()));
                }
                for (name, who) in by.into_iter().filter(|(_, w)| w.len() > 1) {
                    t.shared += 1;
                    if !loud {
                        continue;
                    }
                    let body = ev
                        .value(n)
                        .and_then(|v| v.payload.one_body().flatten())
                        .map(fixture::in_space);
                    let mut rims = String::new();
                    if let Some(body) = &body {
                        let fs: Vec<_> = who
                            .iter()
                            .filter_map(|(k, _)| match k {
                                EntityKey::Face(f) => Some(rim(&faces, body, *f)),
                                _ => None,
                            })
                            .collect();
                        if fs.len() > 1 {
                            let distinct: BTreeSet<_> = fs.iter().collect();
                            rims = format!(
                                " RIMS {}",
                                if distinct.len() == fs.len() {
                                    "differ"
                                } else {
                                    "ALIKE"
                                }
                            );
                        }
                    }
                    egs.push(format!(
                        "    {} x{} {}{rims}\n",
                        kind(doc, n),
                        who.len(),
                        name.chars().take(230).collect::<String>()
                    ));
                }
            }
        }
        if loud {
            println!(
                "{title}: copies {mark} keep-asm {asm} drafts {draft}: rows {}, ties today {}, shared {}, merged-with-itself {}",
                t.rows, t.ties, t.shared, t.wholes
            );
            if mark {
                for e in &egs {
                    if e.contains("RIMS") {
                        print!("{e}");
                    }
                }
                for e in egs.iter().filter(|e| !e.contains("RIMS")).take(2) {
                    print!("{e}");
                }
            }
        }
        all.push(t);
    }
    all
}

#[test]
fn a_the_corpus() {
    let mut sum = vec![Tally::default(); 5];
    let (mut docs, mut with) = (0, vec![]);
    let (mut res, mut skips) = (BTreeMap::new(), 0);
    for d in crate::corpus::documents() {
        let ev = crate::corpus::eval::<f64>(&d.doc);
        docs += 1;
        let (r, k) = resolves(&d.doc, &ev, true);
        skips += k;
        for (k, v) in r {
            *res.entry(k).or_insert(0) += v;
        }
        let t = say(d.name, &d.doc, &ev, false);
        if t.iter().any(|t| t.shared > 0) {
            with.push((d.name, t.iter().map(|t| t.shared).collect::<Vec<_>>()));
        }
        for (s, t) in sum.iter_mut().zip(t) {
            s.rows += t.rows;
            s.ties += t.ties;
            s.shared += t.shared;
            s.from += t.from;
            s.only += t.only;
            s.wholes += t.wholes;
        }
    }
    println!("CORPUS {docs} documents; ");
    for (what, t) in ["none", "asm", "copies", "copies+asm", "copies+asm+draft"]
        .iter()
        .zip(&sum)
    {
        println!(
            "CORPUS {what}: rows {}, ties {}, shared {}, rows with a From today {}, still with one {}, merged-with-itself {}",
            t.rows, t.ties, t.shared, t.from, t.only, t.wholes
        );
    }
    println!("CORPUS {with:?}");
    println!(
        "CORPUS names whose maker is off the walk, over every pass: {:#?}",
        NOWHERE.lock().unwrap()
    );
    println!("CORPUS RESOLVES, {skips} indexed reads skipped");
    for (k, v) in res {
        println!("CORPUS    {k:?} {v}");
    }
}

fn ins(doc: &mut ProfileDoc, node: editor_core::AuthoredNode) -> RecipeNodeId {
    let (d, id) = fixture::insert(doc.clone(), node);
    *doc = d;
    id
}
fn list(of: &[RecipeNodeId]) -> Bodies<BodyRead<editor_core::Formula>> {
    Bodies::spelled(
        of.iter()
            .map(|&n| BodyRead::plain(Operand::Node(n)))
            .collect(),
    )
}
fn cut(doc: &mut ProfileDoc, from: RecipeNodeId, tool: RecipeNodeId) -> RecipeNodeId {
    ins(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(from)),
            tool: list(&[tool]),
        },
    )
}
fn unite(doc: &mut ProfileDoc, of: &[RecipeNodeId]) -> RecipeNodeId {
    ins(doc, Node::Union { members: list(of) })
}
fn on(
    doc: &mut ProfileDoc,
    plate: RecipeNodeId,
    x: (f64, f64),
    y: (f64, f64),
    z: f64,
    dz: f64,
) -> RecipeNodeId {
    let (d, id) = block_on(doc.clone(), plate, x, y, z, dz);
    *doc = d;
    id
}
fn plate() -> (ProfileDoc, RecipeNodeId) {
    block(
        ProfileDoc::empty_derived("origin-names", Tol::witness()),
        (0.0, 12.0),
        (0.0, 4.0),
        1.0,
    )
}

/// Every entity of `n`, its points, by its origin name.
fn shapes(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    n: RecipeNodeId,
) -> BTreeMap<String, (EntityKind, Vec<[i64; 3]>)> {
    let w = W {
        doc,
        mark: true,
        free: false,
        asm: true,
        draft: false,
    };
    let body = fixture::in_space(ev.value(n).unwrap().payload.one_body().unwrap().unwrap());
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64)
    };
    let mut out = BTreeMap::new();
    for (name, e) in ev.table_at(n).unwrap().iter() {
        let Entry::Unique(r) = e else { continue };
        let mut pts = match r.key {
            EntityKey::Edge(e) => {
                let (a, c) = body.edge_vertices(e).unwrap();
                vec![at(a), at(c)]
            }
            EntityKey::Face(f) => fixture::face_vertices(&body, f)
                .into_iter()
                .map(at)
                .collect(),
            _ => continue,
        };
        pts.sort_unstable();
        out.insert(
            w.name(n, &serde_json::to_value(name).unwrap()).to_string(),
            (name.kind, pts),
        );
    }
    out
}

fn done(title: &str, doc: &ProfileDoc, end: RecipeNodeId) {
    let ev = fixture::run(doc, &Default::default());
    if let Some(e) = fixture::own_failure(&ev, end) {
        println!(
            "{title}: REFUSES {}",
            format!("{:?}", e.kind)
                .chars()
                .take(300)
                .collect::<String>()
        );
        return;
    }
    say(title, doc, &ev, true);
    println!("    RESOLVES {:?}", resolves(doc, &ev, true));
}

#[test]
fn b_bodies_that_share_an_origin() {
    // (a) one plate cut two ways, both cuts inside it.
    for (title, a, b) in [
        (
            "two pockets",
            ((2.0, 3.0), (1.0, 2.0)),
            ((6.0, 7.0), (1.0, 2.0)),
        ),
        (
            "two slots across",
            ((2.0, 3.0), (-1.0, 5.0)),
            ((6.0, 7.0), (-1.0, 5.0)),
        ),
        (
            "slots that overlap",
            ((2.0, 5.0), (-1.0, 5.0)),
            ((4.0, 7.0), (-1.0, 5.0)),
        ),
        (
            "left and right, apart",
            ((4.0, 13.0), (-1.0, 5.0)),
            ((-1.0, 8.0), (-1.0, 5.0)),
        ),
        (
            "left and right, touching",
            ((6.0, 13.0), (-1.0, 5.0)),
            ((-1.0, 6.0), (-1.0, 5.0)),
        ),
        (
            "left and right, overlapping",
            ((8.0, 13.0), (-1.0, 5.0)),
            ((-1.0, 4.0), (-1.0, 5.0)),
        ),
    ] {
        for op in ["union", "intersect", "assemble"] {
            let (mut doc, p) = plate();
            let ta = on(&mut doc, p, a.0, a.1, -1.0, 3.0);
            let tb = on(&mut doc, p, b.0, b.1, -1.0, 3.0);
            let (ca, cb) = (cut(&mut doc, p, ta), cut(&mut doc, p, tb));
            let members = list(&[ca, cb]);
            let end = ins(
                &mut doc,
                match op {
                    "union" => Node::Union { members },
                    "intersect" => Node::Intersect { members },
                    _ => Node::Assemble { members },
                },
            );
            done(&format!("{title}, {op}"), &doc, end);
        }
    }
    // (b) a body less a slid copy of itself, and united with it.
    for op in ["less", "with"] {
        let (mut doc, p) = plate();
        let q = {
            let (d, q) = fixture::slid(doc.clone(), p, p, [5.0, 1.5, 0.5]);
            doc = d;
            q
        };
        let end = if op == "less" {
            cut(&mut doc, p, q)
        } else {
            unite(&mut doc, &[p, q])
        };
        done(&format!("a plate {op} a slid copy of itself"), &doc, end);
    }
    // (c) one tool in two cuts, the hole partly filled between.
    for (title, fill) in [("half filled", (2.0, 2.5)), ("all filled", (1.5, 3.5))] {
        let (mut doc, p) = plate();
        let t = on(&mut doc, p, (2.0, 3.0), (1.0, 2.0), -1.0, 3.0);
        let f = on(&mut doc, p, fill, (1.0, 2.0), 0.0, 1.0);
        let c = cut(&mut doc, p, t);
        let u = unite(&mut doc, &[c, f]);
        let end = cut(&mut doc, u, t);
        done(&format!("one tool twice, {title} between"), &doc, end);
    }
}

/// Insertions about a union, read by origin names.
#[test]
fn c_insertions_about_a_union() {
    let build = |edit: &str| {
        let (mut doc, p) = plate();
        let holes: Vec<_> = (0..4)
            .map(|i| {
                let x = 1.0 + 2.0 * f64::from(i);
                on(&mut doc, p, (x, x + 0.5), (1.0, 2.0), -1.0, 3.0)
            })
            .collect();
        let boss = on(&mut doc, p, (10.0, 11.0), (1.0, 2.0), 0.5, 1.5);
        let boss2 = on(&mut doc, p, (10.0, 11.0), (2.5, 3.5), 0.5, 1.5);
        let mut at = cut(&mut doc, p, holes[0]);
        if edit == "a cut before the union" {
            at = cut(&mut doc, at, holes[3]);
        }
        at = unite(&mut doc, &[at, boss]);
        if edit == "a union after the union" {
            at = unite(&mut doc, &[at, boss2]);
        }
        at = cut(&mut doc, at, holes[1]);
        (doc, at)
    };
    // The names cite ids minted in the build, so an edit's build is made
    // to mint the same ones by inserting into the finished document.
    let (doc0, end0) = build("");
    let ev0 = fixture::run(&doc0, &Default::default());
    let was = shapes(&doc0, &ev0, end0);
    for edit in ["a cut before the union", "a union after the union"] {
        // By edits on doc0: insert, then re-point the next operation.
        let mut doc = doc0.clone();
        let ops: Vec<RecipeNodeId> = ev0
            .order
            .iter()
            .copied()
            .filter(|&n| matches!(kind(&doc0, n).as_str(), "Subtract" | "Union"))
            .collect();
        let p = ev0
            .order
            .iter()
            .copied()
            .find(|&n| kind(&doc0, n) == "Extrude")
            .unwrap();
        let (c0, u, c1) = (ops[0], ops[1], ops[2]);
        assert_eq!(c1, end0);
        if edit == "a cut before the union" {
            let t = on(&mut doc, p, (7.0, 7.5), (1.0, 2.0), -1.0, 3.0);
            let new = cut(&mut doc, c0, t);
            let Node::Union { members } = doc.node(u).unwrap() else {
                panic!()
            };
            let mut reads: Vec<RecipeNodeId> = members
                .rows()
                .iter()
                .map(|(_, m)| doc.operation_of(m.read).unwrap())
                .collect();
            for r in &mut reads {
                if *r == c0 {
                    *r = new;
                }
            }
            doc = fixture::step(
                doc,
                DocEdit::SetMembers {
                    node: u,
                    members: list(&reads),
                },
            )
            .0;
        } else {
            let t = on(&mut doc, p, (10.0, 11.0), (2.5, 3.5), 0.5, 1.5);
            let new = unite(&mut doc, &[u, t]);
            doc = fixture::step(
                doc,
                DocEdit::SetParam {
                    node: c1,
                    slot: editor_core::SlotId::Operand(editor_core::OperandSlot::From),
                    value: editor_core::SlotValue::Read(Operand::Node(new)),
                    fresh: Vec::new(),
                },
            )
            .0;
        }
        let ev = fixture::run(&doc, &Default::default());
        if let Some(e) = fixture::own_failure(&ev, end0) {
            println!("{edit}: REFUSES {:?}", e.kind);
            continue;
        }
        let is = shapes(&doc, &ev, end0);
        let held = was.keys().filter(|k| is.contains_key(*k)).count();
        let same = was.iter().filter(|(k, v)| is.get(*k) == Some(v)).count();
        let today: BTreeSet<_> = ev0
            .table_at(end0)
            .unwrap()
            .iter()
            .map(|(n, _)| n.clone())
            .collect();
        let now = ev.table_at(end0).unwrap();
        let today_held = today
            .iter()
            .filter(|n| {
                matches!(n.kind, EntityKind::Face | EntityKind::Edge) && now.lookup(n).is_some()
            })
            .count();
        println!(
            "{edit}: faces and edges {}, name holds by origin {held}, of those the same shape {same}; name holds today {today_held}",
            was.len()
        );
        for (k, v) in was.iter().filter(|(k, _)| !is.contains_key(*k)).take(4) {
            println!(
                "    lost {:?} {}",
                v.0,
                k.chars().take(300).collect::<String>()
            );
        }
    }
}

fn raw(title: &str, doc: &ProfileDoc, ev: &Evaluation<f64>, n: RecipeNodeId) {
    let t = ev.table_at(n).unwrap();
    println!("{title}: {n:?}");
    for (name, _) in t.iter().filter(|(n, _)| n.kind == EntityKind::Face).take(3) {
        println!(
            "    {}",
            serde_json::to_string(name)
                .unwrap()
                .chars()
                .take(700)
                .collect::<String>()
        );
    }
    let _ = doc;
}

fn drafted(doc: &mut ProfileDoc, p: RecipeNodeId, z0: f64) -> RecipeNodeId {
    let read = Operand::output(p, 0);
    let walls = (0..4)
        .map(|i| fixture::fname(p, fixture::wall(doc, p, i)))
        .collect::<Vec<_>>();
    let level = |z| fixture::plane_on(doc, read.clone(), [0.0, 0.0, z], [0.0, 0.0, 1.0]);
    let d = Node::draft(
        read.clone(),
        walls,
        level(z0),
        editor_core::pose::RoleRead::through(level(0.0).read, editor_core::pose::PoseRole::Normal),
        fixture::ang(2.0 * core::f64::consts::PI / 180.0),
    );
    ins(doc, d)
}

#[test]
fn d_a_draft_beside_its_undrafted_self() {
    for z0 in [0.0, 0.5] {
        for op in ["union", "intersect", "assemble", "less", "less from"] {
            let (mut doc, p) = plate();
            let d = drafted(&mut doc, p, z0);
            let members = list(&[p, d]);
            let end = match op {
                "union" => ins(&mut doc, Node::Union { members }),
                "intersect" => ins(&mut doc, Node::Intersect { members }),
                "assemble" => ins(&mut doc, Node::Assemble { members }),
                "less" => cut(&mut doc, p, d),
                _ => cut(&mut doc, d, p),
            };
            done(&format!("draft from {z0}, {op}"), &doc, end);
        }
    }
    // Apart, by a copy.
    let (mut doc, p) = plate();
    let d = drafted(&mut doc, p, 0.5);
    let q = {
        let (n, q) = fixture::slid(doc.clone(), p, d, [5.0, 1.5, 0.5]);
        doc = n;
        q
    };
    let end = unite(&mut doc, &[p, q]);
    done("draft slid, union", &doc, end);
}

#[test]
fn e_a_part_whose_ids_are_its_hosts() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let tol = Tol::witness();
    for op in ["union", "assemble", "less", "cut twice", "two, then cut"] {
        let mut store = PartStore::new();
        let part = {
            let (doc, p) = block(
                ProfileDoc::empty(editor_core::DocumentId::derive("ids-pin"), tol),
                (0.0, 2.0),
                (0.0, 1.0),
                3.0,
            );
            store.insert(fixture::place(doc, p).0, tol)
        };
        let (mut doc, p) = block(
            ProfileDoc::empty(editor_core::DocumentId::derive("ids-host"), tol),
            (0.0, 12.0),
            (0.0, 4.0),
            1.0,
        );
        let (d, host) = fixture::place(doc, p);
        doc = d;
        let i = ins(&mut doc, fixture::mated_instance(part));
        let opts = with_resolver(store);
        let j = ins(&mut doc, fixture::mated_instance(part));
        let at = |x: f64, y: f64| {
            editor_core::Placed::of(
                &doc,
                Vec::new(),
                vec![
                    (
                        editor_core::Coord::slide(editor_core::TargetAxis::X),
                        len(x),
                    ),
                    (
                        editor_core::Coord::slide(editor_core::TargetAxis::Y),
                        len(y),
                    ),
                ],
            )
        };
        let (a, b) = (at(1.0, 1.5), at(6.0, 1.5));
        doc = fixture::write_bundle(doc, i, a.bundle()).0;
        doc = fixture::write_bundle(doc, j, b.bundle()).0;
        let end = match op {
            "union" => unite(&mut doc, &[host, i, j]),
            "assemble" => {
                let m = list(&[host, i]);
                ins(&mut doc, Node::Assemble { members: m })
            }
            "less" => ins(
                &mut doc,
                Node::Subtract {
                    from: BodyRead::plain(Operand::Node(host)),
                    tool: list(&[i, j]),
                },
            ),
            "cut twice" => {
                let c = cut(&mut doc, host, i);
                cut(&mut doc, c, j)
            }
            _ => {
                let c = cut(&mut doc, i, j);
                cut(&mut doc, c, host)
            }
        };
        let ev = fixture::run(&doc, &opts);
        if let Some(e) = fixture::own_failure(&ev, end) {
            println!(
                "part, {op}: REFUSES {}",
                format!("{:?}", e.kind)
                    .chars()
                    .take(300)
                    .collect::<String>()
            );
            continue;
        }
        say(&format!("part, {op}"), &doc, &ev, true);
        if op == "two, then cut" {
            raw(
                "part names on main after two cuts of an instance",
                &doc,
                &ev,
                end,
            );
        }
    }
}

#[test]
fn f_a_family_less_a_member() {
    for (title, pitch) in [("row that overlaps", 0.75), ("row apart", 1.5)] {
        let one =
            |k: i64, n: RecipeNodeId| BodyRead::indexed(n, vec![editor_core::Formula::count(k)]);
        for op in [
            "(∪ row) − row[1]",
            "row[0] − row[1]",
            "(plate − row[0]) − row[1]",
            "∪ of row[0], row[2]",
            "(row[0] − row[1]) ∪ row[1]",
            "⊔ row",
        ] {
            let (doc, p) = plate();
            let (doc, b) = block_on(doc, p, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
            let (mut doc, _, row) =
                fixture::row(doc, b, ("k", 3), editor_core::TargetAxis::X, pitch);
            let whole = Bodies::Family(BodyRead::plain(Operand::Node(row)));
            let sub = |doc: &mut ProfileDoc, from, tool: BodyRead<editor_core::Formula>| {
                ins(
                    doc,
                    Node::Subtract {
                        from,
                        tool: tool.into(),
                    },
                )
            };
            let plain = |n| BodyRead::plain(Operand::Node(n));
            let end = match op {
                "(∪ row) − row[1]" => {
                    let u = ins(&mut doc, Node::Union { members: whole });
                    sub(&mut doc, plain(u), one(1, row))
                }
                "row[0] − row[1]" => sub(&mut doc, one(0, row), one(1, row)),
                "(plate − row[0]) − row[1]" => {
                    let c = sub(&mut doc, plain(p), one(0, row));
                    sub(&mut doc, plain(c), one(1, row))
                }
                "∪ of row[0], row[2]" => ins(
                    &mut doc,
                    Node::Union {
                        members: Bodies::spelled(vec![one(0, row), one(2, row)]),
                    },
                ),
                "⊔ row" => ins(&mut doc, Node::Assemble { members: whole }),
                _ => {
                    let c = sub(&mut doc, one(0, row), one(1, row));
                    ins(
                        &mut doc,
                        Node::Union {
                            members: Bodies::spelled(vec![plain(c), one(1, row)]),
                        },
                    )
                }
            };
            let ev = fixture::run(&doc, &Default::default());
            if op == "row[0] − row[1]" && fixture::own_failure(&ev, end).is_none() {
                raw("member names on main", &doc, &ev, end);
            }
            done(&format!("{title}, {op}"), &doc, end);
        }
    }
}

#[test]
fn g_the_halves_of_a_split() {
    for op in ["union", "assemble"] {
        let (mut doc, p) = plate();
        let tool = fixture::plane_on(&doc, Operand::Node(p), [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let s = ins(
            &mut doc,
            Node::Split {
                target: BodyRead::plain(Operand::Node(p)),
                tool,
            },
        );
        let members = Bodies::spelled(vec![
            BodyRead::plain(Operand::output(s, 0)),
            BodyRead::plain(Operand::output(s, 1)),
        ]);
        let end = ins(
            &mut doc,
            if op == "union" {
                Node::Union { members }
            } else {
                Node::Assemble { members }
            },
        );
        done(&format!("halves, {op}"), &doc, end);
    }
}

/// A half's section rim chamfered, then the halves united and assembled.
#[test]
fn h_a_chamfered_half() {
    for op in ["union", "assemble"] {
        let (mut doc, p) = plate();
        let tool = fixture::plane_on(&doc, Operand::Node(p), [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let s = ins(
            &mut doc,
            Node::Split {
                target: BodyRead::plain(Operand::Node(p)),
                tool,
            },
        );
        let ev = fixture::run(&doc, &Default::default());
        let var = doc.outputs(s)[0];
        let body = fixture::in_space(ev.value(s).unwrap().payload.output_body(0).unwrap());
        let on =
            |v| (body.get_point(body.get_vertex(v).unwrap().point).unwrap().x - 6.0).abs() < 1e-9;
        let rim: Vec<_> = ev
            .table(var)
            .unwrap()
            .iter()
            .filter_map(|(n, e)| match e {
                Entry::Unique(r) => match r.key {
                    EntityKey::Edge(e) => {
                        let (a, b) = body.edge_vertices(e).unwrap();
                        (on(a) && on(b)).then(|| n.clone())
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        println!("the section's rim: {} edges", rim.len());
        let c = ins(
            &mut doc,
            Node::chamfer(Operand::output(s, 0), len(0.1), rim),
        );
        let members = Bodies::spelled(vec![
            BodyRead::plain(Operand::Node(c)),
            BodyRead::plain(Operand::output(s, 1)),
        ]);
        let end = ins(
            &mut doc,
            if op == "union" {
                Node::Union { members }
            } else {
                Node::Assemble { members }
            },
        );
        done(&format!("chamfered half, {op}"), &doc, end);
    }
}

/// A cut between a member's read and what read it: the names it had, and
/// has.
#[test]
fn i_a_cut_after_a_members_read() {
    let (doc, b) = block(
        ProfileDoc::empty_derived("origin-names", Tol::witness()),
        (0.0, 1.0),
        (0.0, 1.0),
        1.0,
    );
    let (mut doc, _, row) = fixture::row(doc, b, ("k", 3), editor_core::TargetAxis::X, 1.5);
    let hole = on(&mut doc, b, (0.25, 0.5), (0.25, 0.75), -1.0, 3.0);
    let alone = ins(
        &mut doc,
        Node::Subtract {
            from: BodyRead::indexed(row, vec![editor_core::Formula::count(0)]),
            tool: list(&[hole]),
        },
    );
    let from = fixture::member_here(&doc, Operand::Node(row));
    let each = ins(
        &mut doc,
        Node::Subtract {
            from,
            tool: list(&[hole]),
        },
    );
    let doc = fixture::yielded(doc, each);
    let ev = fixture::run(&doc, &Default::default());
    raw("the row", &doc, &ev, row);
    raw("a cut of row[0]", &doc, &ev, alone);
    raw("{k: row[k] - hole}", &doc, &ev, each);
    let edge = ev
        .table_at(b)
        .unwrap()
        .iter()
        .find(|(n, _)| n.kind == EntityKind::Edge)
        .unwrap()
        .0
        .clone();
    for (what, read) in [("row[0]", row), ("the cut of row[0]", alone)] {
        let body = if read == row {
            BodyRead::indexed(row, vec![editor_core::Formula::count(0)])
        } else {
            BodyRead::plain(Operand::Node(alone))
        };
        let mut d = doc.clone();
        let f = ins(&mut d, Node::fillet(body, len(0.05), vec![edge.clone()]));
        let ev = fixture::run(&d, &Default::default());
        println!(
            "the edge by its source's name, filleted on {what}: {:?}",
            fixture::own_failure(&ev, f).map(|e| format!("{:?}", e.kind)
                .chars()
                .take(120)
                .collect::<String>())
        );
    }
}
