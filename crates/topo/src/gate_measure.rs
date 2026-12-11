//! MEASUREMENT ONLY (embedcone/rate-axis-harness, ported from
//! embedwalk/budget-remeasure-instrument, not for merge): the at-rest
//! gate's ask, logged and passed, and every verdict door's answer logged
//! (`DOOR` rows) with its receipt and the splits that took a named axis. Where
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
    static NAMED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static GATE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EXITS: std::cell::RefCell<std::collections::BTreeMap<u32, usize>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
    static TAGS: std::cell::RefCell<std::collections::BTreeMap<String, usize>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
    static VISITS: std::cell::RefCell<std::collections::BTreeMap<(FaceKey, FaceKey), usize>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// A `Local` exit of `injective`, by line.
pub fn exit(line: u32) {
    EXITS.with(|e| *e.borrow_mut().entry(line).or_default() += 1);
}

/// A named event, counted.
pub fn tag(t: String) {
    TAGS.with(|e| *e.borrow_mut().entry(t).or_default() += 1);
}

pub fn tags_take() -> String {
    let m = TAGS.with(|e| std::mem::take(&mut *e.borrow_mut()));
    let mut v: Vec<(String, usize)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.iter()
        .take(12)
        .map(|(l, n)| format!("{l}:{n}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// A cell pair the walk classified, by its two faces.
pub fn visit(a: FaceKey, b: FaceKey) {
    VISITS.with(|e| *e.borrow_mut().entry((a, b)).or_default() += 1);
}

pub fn exits_take() -> String {
    let m = EXITS.with(|e| std::mem::take(&mut *e.borrow_mut()));
    let mut v: Vec<(u32, usize)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.iter()
        .take(8)
        .map(|(l, n)| format!("L{l}:{n}"))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn visits_take() -> String {
    let m = VISITS.with(|e| std::mem::take(&mut *e.borrow_mut()));
    let mut v: Vec<((FaceKey, FaceKey), usize)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.iter()
        .take(4)
        .map(|((a, b), n)| format!("{a:?}/{b:?}:{n}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// A split that halved an axis a reading named.
pub fn named() {
    NAMED.with(|n| n.set(n.get() + 1));
}

pub fn named_take() -> usize {
    NAMED.with(|n| n.replace(0))
}

pub fn gate_set(on: bool) {
    GATE.with(|g| g.set(on));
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

pub fn log<T: geom_core::Real>(
    body: &Body<T>,
    faces: usize,
    r: &EmbeddingReport,
    secs: f64,
    hinted: usize,
) {
    let (verdict, named): (String, Vec<FaceKey>) = match &r.verdict {
        Embedding::Embedded => ("Embedded".into(), vec![]),
        Embedding::Crosses(c) => (
            format!("Crosses d={:e}", c.distance),
            vec![c.faces.0, c.faces.1],
        ),
        Embedding::Refused(refusal) => match refusal {
            R::Budget { stop, a, b } => (format!("Refused Budget {stop:?}"), vec![*a, *b]),
            R::Uncertified { a, b, shared, arm } => {
                let at = match shared {
                    SharedCell::Vertex(_) => "vertex",
                    SharedCell::Edge(_) => "edge",
                    SharedCell::Face(_) => "face",
                };
                (format!("Refused Uncertified {arm:?} at {at}"), vec![*a, *b])
            }
            R::Sliver { predicate, a, b } => (format!("Refused Sliver {predicate}"), vec![*a, *b]),
            other => {
                let s = format!("{other:?}");
                let head: String = s.chars().take(160).collect();
                (format!("Refused {head}"), vec![])
            }
        },
    };
    let kinds: Vec<String> = named.iter().map(|&f| kind(body, f)).collect();
    let names: Vec<String> = named.iter().map(|f| format!("{f:?}")).collect();
    let tag = if GATE.with(std::cell::Cell::get) {
        "GATE"
    } else {
        "DOOR"
    };
    let c = &r.receipt;
    write(&format!(
        "{tag}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\tsplits={} refused={} discharged={} named={} exits={} visits={} tags={}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        faces,
        secs,
        verdict.replace(['\t', '\n'], " "),
        names.join("/"),
        kinds.join("/"),
        ties(),
        c.splits,
        c.refused,
        c.discharged,
        hinted,
        exits_take(),
        visits_take(),
        tags_take(),
    ));
}
