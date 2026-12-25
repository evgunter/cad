//! Reviewer probe: every name of every table of the corpus, with where
//! its entity lies, written to a file for a comparison across two trees.
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports)]

use crate::corpus;
use crate::fixture;
use editor_core::names::{EntityKey, Entry};
use editor_core::{EvalOptions, Node};
use std::io::Write;

fn fp(body: &topo::Body<f64>, key: EntityKey) -> String {
    let at = |v| {
        let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        format!("{:.6},{:.6},{:.6}", p.x + 0.0, p.y + 0.0, p.z + 0.0)
            .replace("-0.000000", "0.000000")
    };
    match key {
        EntityKey::Edge(e) => {
            let Some((a, b)) = body.edge_vertices(e) else {
                return "edge?".into();
            };
            let mut ends = vec![at(a), at(b)];
            ends.sort();
            format!("E[{}]", ends.join("|"))
        }
        EntityKey::Face(f) => {
            let mut pts: Vec<String> = fixture::face_vertices(body, f)
                .into_iter()
                .map(at)
                .collect();
            pts.sort();
            format!("F[{}]", pts.join("|"))
        }
        EntityKey::Vertex(v) => format!("V[{}]", at(v)),
        _ => "B".into(),
    }
}

#[test]
fn r2_dump_corpus_names() {
    let Ok(path) = std::env::var("R2_DUMP") else {
        return;
    };
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for d in corpus::documents() {
        let ev = fixture::run(&d.doc, &EvalOptions::default());
        for (node, _) in ev.stands() {
            let Some(var) = ev.at_var(node) else { continue };
            let Some(table) = ev.table(var) else { continue };
            let (kind, from) = match d.doc.node(node) {
                Some(Node::Subtract { from, .. }) => {
                    ("Subtract", serde_json::to_value(&from.read).unwrap())
                }
                Some(Node::Fillet { .. }) => ("Fillet", serde_json::Value::Null),
                Some(Node::Chamfer { .. }) => ("Chamfer", serde_json::Value::Null),
                Some(Node::Shell { .. }) => ("Shell", serde_json::Value::Null),
                Some(Node::InstantiatePart { .. }) => ("Instance", serde_json::Value::Null),
                Some(_) => ("Other", serde_json::Value::Null),
                None => ("None", serde_json::Value::Null),
            };
            let mut rows = Vec::new();
            for (name, entry) in table.iter() {
                let fps: Vec<String> = match entry {
                    Entry::Unique(e) => vec![match ev.read_body(var, e.body) {
                        Ok(Ok(b)) => fp(b.body(), e.key),
                        _ => "nobody".into(),
                    }],
                    Entry::Tied(es) => {
                        let mut v: Vec<String> = es
                            .iter()
                            .map(|e| match ev.read_body(var, e.body) {
                                Ok(Ok(b)) => fp(b.body(), e.key),
                                _ => "nobody".into(),
                            })
                            .collect();
                        v.sort();
                        v
                    }
                };
                rows.push(serde_json::json!({"name": name, "at": fps}));
            }
            let line = serde_json::json!({
                "doc": d.name, "node": node, "kind": kind, "from": from,
                "var": var, "rows": rows,
            });
            writeln!(out, "{line}").unwrap();
        }
    }
}
