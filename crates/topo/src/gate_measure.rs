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

pub static STRIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub static HITS: std::sync::Mutex<std::collections::BTreeMap<u32, u64>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
pub static FLOOR: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub static TALLY: std::sync::Mutex<std::collections::BTreeMap<String, u64>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

pub fn tally(k: String) {
    if on() {
        *TALLY.lock().unwrap().entry(k).or_default() += 1;
    }
}

pub fn hit(line: u32) {
    *HITS.lock().unwrap().entry(line).or_default() += 1;
}

pub fn floor(s: String) {
    let mut f = FLOOR.lock().unwrap();
    if f.len() < 6 {
        f.push(s);
    }
}

thread_local! {
    static TIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
    STRIP.store(0, std::sync::atomic::Ordering::Relaxed);
    HITS.lock().unwrap().clear();
    TALLY.lock().unwrap().clear();
    FLOOR.lock().unwrap().clear();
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

pub fn log<T: geom_core::Real>(body: &Body<T>, faces: usize, r: &EmbeddingReport, secs: f64) {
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
    write(&format!(
        "GATE\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\tstrip_exits={}\n",
        bin(),
        test_name(),
        std::any::type_name::<T>(),
        faces,
        secs,
        verdict.replace(['\t', '\n'], " "),
        names.join("/"),
        kinds.join("/"),
        ties(),
        STRIP.load(std::sync::atomic::Ordering::Relaxed),
    ));
    let mut hits: Vec<(u64, u32)> = HITS.lock().unwrap().iter().map(|(l, n)| (*n, *l)).collect();
    hits.sort_unstable_by(|a, b| b.cmp(a));
    let top: Vec<String> = hits.iter().take(8).map(|(n, l)| format!("L{l}x{n}")).collect();
    write(&format!("HITS\t{}\n", top.join(" ")));
    let mut t: Vec<(u64, String)> = TALLY.lock().unwrap().iter().map(|(k, n)| (*n, k.clone())).collect();
    t.sort_unstable_by(|a, b| b.cmp(a));
    for (n, k) in t.iter().take(14) {
        write(&format!("TALLY\t{n}\t{k}\n"));
    }
    for f in FLOOR.lock().unwrap().iter() {
        write(&format!("FLOOR\t{f}\n"));
    }
}
