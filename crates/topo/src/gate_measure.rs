//! MEASUREMENT ONLY (embedwalk/budget-remeasure-instrument, not for
//! merge): the at-rest gate's ask, logged and passed. Where
//! `CAD_GATE_LOG=<dir>` is set, `AtRestBody::validate` asks
//! `clearance::embedded` over each solid of a body that holds no record,
//! at the gate's budgets (depth 40, 65,536 pairs), and writes a `START`
//! row before and a `GATE` row after each ask to `<dir>/<pid>.log`. The
//! verdict is dropped.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]

use crate::clearance::{Embedding, EmbeddingReport, EngineRefusal as R, SharedCell};
use crate::{Body, FaceKey};
use std::io::Write as _;

thread_local! {
    static TIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static NOTE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// MEASUREMENT ONLY: the last departure split's note on this thread.
pub fn note(s: String) {
    NOTE.with(|n| *n.borrow_mut() = s);
}

/// MEASUREMENT ONLY: writes the last note, at a depth-floor refusal.
pub fn floor(a: crate::FaceKey, b: crate::FaceKey) {
    let s = NOTE.with(|n| n.borrow().clone());
    write(&format!(
        "FLOOR\t{}\t{a:?}/{b:?}\t{}\n",
        test_name(),
        s.replace(['\t', '\n'], " ")
    ));
}

/// The solid's point keys held by more than one of its vertices: ties
/// the gate branch reads as shared and main's question does not.
pub fn set_ties(n: usize) {
    TIES.with(|t| t.set(n));
}

fn ties() -> usize {
    TIES.with(std::cell::Cell::get)
}

pub fn on() -> bool {
    std::env::var_os("CAD_GATE_LOG").is_some()
}

fn test_name() -> String {
    std::env::args()
        .skip(1)
        .find(|a| !a.starts_with('-'))
        .unwrap_or_default()
}

fn bin() -> String {
    let a = std::env::args().next().unwrap_or_default();
    let base = a.rsplit('/').next().unwrap_or("").to_owned();
    match base.rsplit_once('-') {
        Some((n, h)) if h.len() == 16 && h.chars().all(|c| c.is_ascii_hexdigit()) => n.to_owned(),
        _ => base,
    }
}

fn write(line: &str) {
    let Ok(dir) = std::env::var("CAD_GATE_LOG") else {
        return;
    };
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{dir}/{}.log", std::process::id()))
    {
        let _ = f.write_all(line.as_bytes());
    }
}

fn kind<T: geom_core::Real>(body: &Body<T>, f: FaceKey) -> String {
    crate::query::face_surface_kind(body, f).map_or("?".to_owned(), |k| format!("{k:?}"))
}

pub fn start<T>(faces: usize) {
    write(&format!(
        "START\t{}\t{}\t{}\t{}\t{}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        faces,
        ties()
    ));
}

pub fn held<T>(records: usize) {
    write(&format!(
        "RECORDS\t{}\t{}\t{}\t{}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        records
    ));
}

/// MEASUREMENT ONLY: the vertex an Uncertified ask names, with each
/// half-edge leaving it: its face, edge, carrier and far end.
fn vertex_trace<T: geom_core::Real>(body: &Body<T>, v: crate::VertexKey, faces: &[FaceKey]) {
    let cut = |s: String| -> String {
        s.chars()
            .take(260)
            .collect::<String>()
            .replace(['\t', '\n'], " ")
    };
    let point = body
        .vertex_points()
        .find(|(k, _)| *k == v)
        .map(|(_, p)| format!("{p:?}"));
    let mut line = format!(
        "VERTEX\t{}\t{v:?}\t{}",
        test_name(),
        cut(format!("{point:?}"))
    );
    for &f in faces {
        line += &format!(
            "\tFACE {f:?} {}",
            cut(format!("{:?}", body.face_surface(f).ok()))
        );
    }
    for (he, h) in body.half_edges() {
        if h.start != v {
            continue;
        }
        let face = body.face_of_half_edge(he);
        let far = body
            .half_edge_end(he)
            .and_then(|w| body.vertex_points().find(|(k, _)| *k == w).map(|(_, p)| p));
        let curve = body
            .stored_curve(h.edge)
            .ok()
            .map(|c| cut(format!("{c:?}")));
        line += &format!(
            "\tHE {he:?} face={face:?} edge={:?} far={far:?} curve={curve:?}",
            h.edge
        );
    }
    write(&(line + "\n"));
}

pub fn log<T: geom_core::Real>(body: &Body<T>, faces: usize, r: &EmbeddingReport, secs: f64) {
    if let Embedding::Refused(R::Uncertified {
        a,
        b,
        shared: SharedCell::Vertex(v),
        ..
    }) = &r.verdict
    {
        vertex_trace(body, *v, &[*a, *b]);
    }
    let (verdict, named): (String, Vec<FaceKey>) = match &r.verdict {
        Embedding::Embedded => ("Embedded".into(), vec![]),
        Embedding::Crosses(c) => (
            match c {
                crate::clearance::Crossing::Coincidence { distance, .. } => {
                    format!("Crosses d={distance:e}")
                }
                crate::clearance::Crossing::SideChange(p) => {
                    format!("Crosses side-change {:?}", p.distances)
                }
            },
            vec![c.faces().0, c.faces().1],
        ),
        Embedding::Refused(refusal) => match refusal {
            R::Budget { stop, a, b } => (format!("Refused Budget {stop:?}"), vec![*a, *b]),
            R::Uncertified {
                a,
                b,
                shared,
                arm,
                spent,
            } => {
                let at = match shared {
                    SharedCell::Vertex(v) => format!("vertex {v:?}"),
                    SharedCell::Edge(e) => format!("edge {e:?}"),
                    SharedCell::Face(f) => format!("face {f:?}"),
                };
                (
                    format!("Refused Uncertified {arm:?} at {at} spent={spent:?}"),
                    vec![*a, *b],
                )
            }
            R::Sliver {
                predicate, a, b, ..
            } => (format!("Refused Sliver {predicate}"), vec![*a, *b]),
            other => {
                let s = format!("{other:?}");
                let head: String = s.chars().take(160).collect();
                (format!("Refused {head}"), vec![])
            }
        },
    };
    let kinds: Vec<String> = named.iter().map(|&f| kind(body, f)).collect();
    let names: Vec<String> = named.iter().map(|f| format!("{f:?}")).collect();
    write(&format!(
        "GATE\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        faces,
        secs,
        verdict.replace(['\t', '\n'], " "),
        names.join("/"),
        kinds.join("/"),
        ties(),
    ));
}
