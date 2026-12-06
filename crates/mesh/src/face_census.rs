//! **The per-face census** (unit 6's acceptance instrument; evidence,
//! not a mesh rule). With the `face-census` feature built and
//! `CAD_FACE_CENSUS=<dir>` set, each outermost `tessellate` call also
//! meshes its body at 2δ and δ/2, and every face of all three runs that
//! a lane ran on writes one JSON line to `<dir>/<pid>.jsonl`: the lane,
//! the triangle count before the join's split, or the refusal's variant
//! with the body's validity at rest. A memo hit runs no lane and writes
//! nothing.
#![allow(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stderr,
    missing_docs
)]

use std::cell::Cell;
use std::hash::{Hash, Hasher};
use std::io::Write as _;
use std::sync::{Mutex, OnceLock};

use geom_core::Tol;
use topo::{Body, FaceKey};

use crate::tessellate::Lane;
use crate::types::TessellateError;

thread_local! {
    static NESTED: Cell<bool> = const { Cell::new(false) };
    static WALKED: Cell<bool> = const { Cell::new(false) };
}

/// The chart lane walked the face whose lane runs on this thread.
pub(crate) fn walked() {
    if cfg!(feature = "face-census") {
        WALKED.with(|w| w.set(true));
    }
}

/// One `tessellate` run's identity in the census.
#[derive(Clone, Copy)]
pub(crate) struct Ctx {
    body: u64,
    base_delta: f64,
    scale: f64,
}

fn dir() -> Option<&'static str> {
    static DIR: OnceLock<Option<String>> = OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var("CAD_FACE_CENSUS")
            .ok()
            .filter(|d| !d.is_empty())
    })
    .as_deref()
}

fn sink() -> &'static Mutex<std::fs::File> {
    static FILE: OnceLock<Mutex<std::fs::File>> = OnceLock::new();
    FILE.get_or_init(|| {
        let d = dir().unwrap();
        std::fs::create_dir_all(d).unwrap();
        let path = format!("{d}/{}.jsonl", std::process::id());
        Mutex::new(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap(),
        )
    })
}

fn who() -> &'static str {
    static WHO: OnceLock<String> = OnceLock::new();
    WHO.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        let bin = args
            .first()
            .map(|a| a.rsplit('/').next().unwrap_or(a))
            .unwrap_or("")
            .split('-')
            .next()
            .unwrap_or("")
            .to_string();
        // nextest runs one test per process: `<bin> --exact <name> ...`.
        let test = args
            .iter()
            .skip(1)
            .find(|a| !a.starts_with('-'))
            .cloned()
            .unwrap_or_default();
        format!("{bin}::{test}").replace('"', "'")
    })
}

fn body_hash(body: &Body<f64>) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (_, p) in body.vertex_points() {
        p.x.to_bits().hash(&mut h);
        p.y.to_bits().hash(&mut h);
        p.z.to_bits().hash(&mut h);
    }
    for (fk, _) in body.faces() {
        format!("{fk:?}").hash(&mut h);
        if let Ok(s) = body.face_surface(fk) {
            format!("{s:?}").hash(&mut h);
        }
    }
    h.finish()
}

/// **The census's entry at `tessellate`'s door**: `None` unless armed.
/// The outermost call meshes `body` at 2δ and δ/2 first, each recorded
/// under the same base δ.
pub(crate) fn enter(body: &Body<f64>, chordal: f64, tol: Tol) -> Option<Ctx> {
    if !cfg!(feature = "face-census") {
        return None;
    }
    dir()?;
    if NESTED.with(Cell::get) {
        return None;
    }
    let ctx = Ctx {
        body: body_hash(body),
        base_delta: chordal,
        scale: 1.0,
    };
    NESTED.with(|n| n.set(true));
    for scale in [2.0, 0.5] {
        SCALED.with(|s| {
            s.set(Some(Ctx { scale, ..ctx }));
        });
        // Off the books: the budget meter and the K funnel record
        // nothing of the extra runs.
        let _ = crate::budget::unarmed(|| {
            geom_core::k_stats::detached(|| {
                crate::tessellate::tessellate(body, chordal * scale, tol)
            })
        });
    }
    SCALED.with(|s| s.set(None));
    NESTED.with(|n| n.set(false));
    Some(ctx)
}

thread_local! {
    static SCALED: Cell<Option<Ctx>> = const { Cell::new(None) };
}

/// The census context of a nested (2δ, δ/2) run on this thread.
pub(crate) fn nested() -> Option<Ctx> {
    if !cfg!(feature = "face-census") {
        return None;
    }
    SCALED.with(Cell::get)
}

fn variant(e: &TessellateError) -> String {
    let s = format!("{e:?}");
    let head: String = s
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    // The domain read's cause rides one level in.
    if head == "DomainUnread" {
        let cause: String = s
            .split("cause: ")
            .nth(1)
            .unwrap_or("")
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        return format!("{head}:{cause}");
    }
    head
}

fn at_rest(body: &Body<f64>) -> String {
    let t = |ok: bool| if ok { "ok" } else { "no" };
    format!(
        "{}/{}/{}",
        t(topo::validate(body).is_ok()),
        t(topo::validate_closed(body).is_ok()),
        t(topo::validate_geometric(body, Tol::witness()).is_ok()),
    )
}

/// One face's line: `lane` is `None` where the route refused before a
/// lane ran.
pub(crate) fn record(
    ctx: Ctx,
    body: &Body<f64>,
    fk: FaceKey,
    lane: Option<Lane>,
    got: Result<usize, &TessellateError>,
) {
    let surface = body
        .face_surface(fk)
        .map(|s| format!("{:?}", s.kind()))
        .unwrap_or_default();
    let walked = WALKED.with(|w| w.replace(false));
    let lane = lane.map_or("none".to_string(), |l| {
        if walked {
            "Walked".to_string()
        } else {
            format!("{l:?}")
        }
    });
    let (tris, err, rest) = match got {
        Ok(n) => (n.to_string(), "null".to_string(), "null".to_string()),
        Err(e) => (
            "null".to_string(),
            format!("\"{}\"", variant(e)),
            format!("\"{}\"", at_rest(body)),
        ),
    };
    let line = format!(
        "{{\"who\":\"{}\",\"body\":\"{:016x}\",\"delta\":{:e},\"scale\":{},\"face\":\"{:?}\",\"surface\":\"{}\",\"lane\":\"{}\",\"tris\":{},\"err\":{},\"at_rest\":{}}}\n",
        who(),
        ctx.body,
        ctx.base_delta,
        ctx.scale,
        fk,
        surface,
        lane,
        tris,
        err,
        rest
    );
    sink().lock().unwrap().write_all(line.as_bytes()).unwrap();
}
