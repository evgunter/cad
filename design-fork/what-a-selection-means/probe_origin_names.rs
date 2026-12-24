//! PROBE, not a contract: the tables of today with `From` taken off at
//! every operation and a mark put on by what copies a body.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::collections::{BTreeMap, BTreeSet};

use crate::blocks::{block, block_on};
use crate::fixture;
use editor_core::{
    Bodies, BodyRead, DocEdit, EntityKind, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId,
    VarId,
    names::{EntityKey, Entry, NameTable, VerbatimEdge, verbatim_edge},
};
use geom_core::{Point3, Tol};
use serde_json::Value;

const SETS: [&str; 4] = ["Merged", "Borders", "Keeps", "EdgeCrossing"];

struct W<'a> {
    doc: &'a ProfileDoc,
    /// Put the copy mark on.
    mark: bool,
    /// Drop the node of a seam or a crossing.
    free: bool,
}

impl W<'_> {
    fn id(v: &Value) -> Option<RecipeNodeId> {
        serde_json::from_value(v.clone()).ok()
    }
    /// The copies a name of `to` came through, read at `from`, outermost first.
    fn chain(&self, from: RecipeNodeId, to: RecipeNodeId) -> Option<Vec<RecipeNodeId>> {
        let (mut at, mut out) = (from, vec![]);
        loop {
            if at == to {
                return Some(out);
            }
            let edge = verbatim_edge(self.doc.node(at)?)?;
            match edge {
                VerbatimEdge::Copied { source: None } => {
                    out.push(at);
                    return Some(out);
                }
                VerbatimEdge::Copied { .. } | VerbatimEdge::Reflected { .. } => out.push(at),
                VerbatimEdge::Intact { .. } => {}
            }
            at = self.doc.read_operation(edge.carried_read()?)?;
        }
    }
    fn marked(&self, from: RecipeNodeId, to: Option<RecipeNodeId>, inner: Value) -> Value {
        if !self.mark {
            return inner;
        }
        let Some(chain) = to.and_then(|to| self.chain(from, to)) else {
            return inner;
        };
        chain.into_iter().rev().fold(inner, |of, copy| {
            serde_json::json!({"kind": of["kind"], "node": copy, "path": [{"Copy": of}]})
        })
    }
    /// `v`, a name read in the table of `at`.
    fn name(&self, at: RecipeNodeId, v: &Value) -> Value {
        let m = v.as_object().unwrap();
        let node = Self::id(&m["node"]);
        let own = node.filter(|n| self.doc.node(*n).is_some());
        let inner = self.unwrapped(own.unwrap_or(at), v);
        self.marked(at, node, inner)
    }
    /// `v` in its minter's own table.
    fn unwrapped(&self, node: RecipeNodeId, v: &Value) -> Value {
        let mut m = v.as_object().unwrap().clone();
        let path = m["path"].as_array().unwrap().clone();
        let rest: Vec<Value> = path[1..].iter().map(|s| self.inside(node, s)).collect();
        if let Some(f) = path[0].get("From") {
            let read: VarId = serde_json::from_value(f["read"].clone()).unwrap();
            let below = self.doc.read_operation(read).unwrap();
            return Self::extend(self.name(below, &f["of"]), rest);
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
                let at = up
                    .into_iter()
                    .find(|&u| self.chain(u, to.unwrap()).is_some());
                match at {
                    Some(at) => self.name(at, v),
                    None => self.unwrapped(to.unwrap(), v),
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

/// (rows, ties already there, names that now two or more unique rows share, examples).
fn collisions(w: &W<'_>, at: RecipeNodeId, t: &NameTable) -> (usize, usize, Vec<(String, usize)>) {
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    let (mut rows, mut ties) = (0, 0);
    for (n, e) in t.iter() {
        rows += 1;
        if !matches!(e, Entry::Unique(_)) {
            ties += 1;
            continue;
        }
        *by.entry(w.name(at, &serde_json::to_value(n).unwrap()).to_string())
            .or_default() += 1;
    }
    (rows, ties, by.into_iter().filter(|(_, c)| *c > 1).collect())
}

fn kind(doc: &ProfileDoc, n: RecipeNodeId) -> String {
    let s = format!("{:?}", doc.node(n).unwrap());
    s.split([' ', '{', '(']).next().unwrap().to_owned()
}

fn say(title: &str, doc: &ProfileDoc, ev: &Evaluation<f64>) {
    for (mark, free) in [(false, false), (true, false), (true, true)] {
        let w = W { doc, mark, free };
        let (mut rows, mut ties, mut hits) = (0, 0, vec![]);
        for &n in &ev.order {
            for t in fixture::tables(ev, n) {
                let (r, k, c) = collisions(&w, n, t);
                rows += r;
                ties += k;
                if !c.is_empty() {
                    hits.push((n, c));
                }
            }
        }
        let shared: usize = hits.iter().map(|h| h.1.len()).sum();
        println!(
            "{title}: mark {mark} meets-free {free}: rows {rows}, ties today {ties}, names now shared {shared}"
        );
        if mark {
            for (n, c) in hits.iter().take(3) {
                println!("    at {} {n:?}: {} shared, e.g.", kind(doc, *n), c.len());
                for (name, k) in c.iter().take(2) {
                    println!("       x{k} {}", name.chars().take(420).collect::<String>());
                }
            }
        }
    }
}

#[test]
fn a_the_corpus() {
    for d in crate::corpus::documents() {
        let ev = crate::corpus::eval::<f64>(&d.doc);
        say(d.name, &d.doc, &ev);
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
    say(title, doc, &ev);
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
