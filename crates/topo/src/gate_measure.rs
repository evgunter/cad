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

/// MEASUREMENT ONLY: how often the unshared line readings were asked
/// and read, by share: [alone ok, alone refused, apart ok, apart refused].
pub static UNSHARED: [std::sync::atomic::AtomicUsize; 4] = [const { std::sync::atomic::AtomicUsize::new(0) }; 4];

thread_local! { static CAUSE: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") }; }
static CAUSES: std::sync::Mutex<std::collections::BTreeMap<String, usize>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
pub fn cause(c: &'static str) { CAUSE.with(|x| x.set(c)); }
/// MEASUREMENT ONLY: a Crossing's pair at the walk's violation.
pub fn note(s: String) { write(&format!("NOTE\t{s}\n")); }

pub fn unshared(apart: bool, ok: bool) {
    if !ok {
        let k = format!("{}: {}", if apart { "nothing" } else { "alone" }, CAUSE.with(std::cell::Cell::get));
        *CAUSES.lock().unwrap().entry(k).or_default() += 1;
    }
    UNSHARED[2 * usize::from(apart) + usize::from(!ok)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn log<T: geom_core::Real>(body: &Body<T>, faces: usize, r: &EmbeddingReport, secs: f64) {
    let u: Vec<usize> = UNSHARED.iter().map(|a| a.swap(0, std::sync::atomic::Ordering::Relaxed)).collect();
    write(&format!("UNSHARED\t{}\t{}\t{}\t{}\n", u[0], u[1], u[2], u[3]));
    for (k, n) in std::mem::take(&mut *CAUSES.lock().unwrap()) {
        write(&format!("CAUSE\t{k}\t{n}\n"));
    }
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
