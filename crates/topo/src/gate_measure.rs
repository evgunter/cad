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
    set_active(true);
    trace(&format!(
        "ASK\t{}\t{}\t{}\n",
        test_name(),
        std::any::type_name::<T>(),
        faces
    ));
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
    trace(&format!("ASKEND\t{secs:.3}\t{:?}\n", r.receipt));
    set_active(false);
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

thread_local! {
    static ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static NOTE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    static OUT: std::cell::RefCell<Option<std::io::BufWriter<std::fs::File>>> =
        const { std::cell::RefCell::new(None) };
}

/// MEASUREMENT ONLY (spring-pairs): whether the walk is inside the
/// gate's ask, so its cell pairs are traced.
pub fn active() -> bool {
    ACTIVE.with(std::cell::Cell::get)
}

pub fn set_active(on: bool) {
    ACTIVE.with(|a| a.set(on));
    if !on {
        trace_flush();
    }
}

pub fn note_clear() {
    NOTE.with(|n| n.borrow_mut().clear());
}

pub fn note(s: &str) {
    NOTE.with(|n| {
        let mut n = n.borrow_mut();
        if !n.is_empty() {
            n.push('|');
        }
        n.push_str(s);
    });
}

pub fn note_take() -> String {
    NOTE.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

pub fn trace(line: &str) {
    let Ok(dir) = std::env::var("CAD_GATE_LOG") else {
        return;
    };
    OUT.with(|o| {
        let mut o = o.borrow_mut();
        if o.is_none() {
            *o = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(format!("{dir}/{}.trace", std::process::id()))
                .ok()
                .map(std::io::BufWriter::new);
        }
        if let Some(f) = o.as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    });
}

pub fn trace_flush() {
    OUT.with(|o| {
        if let Some(f) = o.borrow_mut().as_mut() {
            let _ = f.flush();
        }
    });
}
