//! MEASUREMENT INSTRUMENT of the BOXFINISH probe M30 (lane 5). Lives on
//! the never-merged branch `boxfinish/probe-5`; nothing here is for
//! main. A lean re-cut of M13's parity hook
//! (`boxfinish/probe-build-record`, `build_record.rs`) on today's API.
//!
//! Switched by `M30_PROBE_DIR` (one JSONL file per process). Every
//! TOP-LEVEL `f64` evaluation (a call of `eval::evaluate` at `f64` not
//! made from inside this hook, with no seed and no symbols, that ran to
//! its end) is replayed, once per distinct build, at `Sym<Interval>`
//! (the drive's default dials, a fresh drive memo) and, with
//! `M30_IV=1`, at plain `Interval`, over the ZERO-WIDTH BOX: the
//! `f64` run's own box where it had one, else the drive witness's box
//! (`ParamBox::of(analyzed_box(doc, default policy)).at_nominal()`:
//! every toleranced parameter an axis spanning [0, 0], the rest fixed).
//! The replay keeps the `f64` run's options otherwise, serial.
//!
//! `M30_WIDTH=<w>` adds a third replay at `Sym<Interval>` over a box of
//! half-width `w` on the document's first continuous parameter (item 5).
//!
//! A drive's or range search's witness build writes a `driven` line, so
//! a reader can tell which documents some row drives over a box.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::{Arc, Mutex, OnceLock};

use geom_core::Decide;
use serde_json::{Value, json};

use crate::eval::{Evaluation, NodeResult};
use crate::node::RecipeNodeId;

pub(crate) fn dir() -> Option<&'static std::path::Path> {
    static DIR: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| std::env::var_os("M30_PROBE_DIR").map(Into::into))
        .as_deref()
}

pub(crate) fn emit(mut line: Value) {
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let Some(dir) = dir() else { return };
    let file = FILE.get_or_init(|| {
        let _ = std::fs::create_dir_all(dir);
        let path = dir.join(format!("{}.jsonl", std::process::id()));
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        let args: Vec<String> = std::env::args().collect();
        let _ = writeln!(f, "{}", json!({"k": "proc", "args": args}));
        Some(Mutex::new(f))
    });
    if let Some(f) = file {
        if let Some(o) = line.as_object_mut() {
            o.insert(
                "thread".into(),
                json!(std::thread::current().name().unwrap_or("")),
            );
        }
        if let Ok(mut f) = f.lock() {
            let _ = writeln!(f, "{line}");
        }
    }
}

fn head<D: core::fmt::Debug>(d: &D) -> String {
    struct Head(String);
    impl core::fmt::Write for Head {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            for c in s.chars() {
                if c.is_alphanumeric() || c == '_' {
                    self.0.push(c);
                } else {
                    return Err(core::fmt::Error);
                }
            }
            Ok(())
        }
    }
    let mut h = Head(String::new());
    let _ = write!(h, "{d:?}");
    h.0
}

fn clip(s: &str, n: usize) -> String {
    if s.len() <= n {
        return s.to_owned();
    }
    let mut end = n;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &s[..end])
}

thread_local! {
    static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn quiet<R>(f: impl FnOnce() -> R) -> R {
    let was = INSIDE.with(|c| c.replace(true));
    let out = f();
    INSIDE.with(|c| c.set(was));
    out
}

/// Per node: kind, standing, escalations (predicate, whole first
/// escalation), the symbolic tier's counts on it.
fn nodes<T: topo::AtRestPolicy + Decide>(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
) -> Vec<Value> {
    ev.order
        .iter()
        .map(|&id| node(doc, ev, id))
        .collect()
}

fn node<T: topo::AtRestPolicy + Decide>(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> Value {
    let kind = doc.node(id).map_or_else(|| "?".to_owned(), head);
    let (standing, fail, esc, sym) = match ev.nodes.get(&id) {
        Some(NodeResult::Ok(v)) => ("ok", None, Some(&v.escalations), Some(v.sym.counts())),
        Some(NodeResult::Failed(e)) => (
            "failed",
            Some(clip(&format!("{:?}", e.kind), 400)),
            Some(&e.escalations),
            Some(e.sym.counts()),
        ),
        Some(NodeResult::Members(_)) => ("members", None, None, None),
        Some(_) => ("poisoned", None, None, None),
        None => ("absent", None, None, None),
    };
    let preds: Vec<&'static str> = esc
        .map(|l| l.iter().map(geom_core::k_stats::Escalation::predicate).collect())
        .unwrap_or_default();
    let first = esc
        .and_then(|l| l.first())
        .map(|e| clip(&format!("{:?}", e.source), 600));
    json!({
        "id": format!("{id:?}"), "kind": kind, "st": standing, "fail": fail,
        "esc": preds, "esc1": first,
        "sym": sym.map(|c| format!("{c:?}")),
    })
}

fn run_sym(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    opts: &crate::eval::EvalOptions,
    tol: geom_core::Tol,
) -> (Evaluation<geom_core::Sym<geom_core::Interval>>, geom_core::SymCounts, u64) {
    let dials = crate::drive::SymbolicDials::default();
    let budget = dials.budget();
    let memo = Arc::new(geom_core::sym::DriveMemo::new(budget, dials.rules));
    let shaping = std::env::var_os("M30_SHAPE").is_some();
    if shaping {
        geom_core::sym::report::start_shape_report();
    }
    let t0 = std::time::Instant::now();
    let (ev, counts) =
        geom_core::sym::with_session_memo_retry(budget, dials.rules, dials.retry, &memo, || {
            let ev: Evaluation<geom_core::Sym<geom_core::Interval>> = crate::eval::evaluate(
                doc,
                None,
                &crate::eval::CancelToken::new(),
                opts,
                tol,
            );
            ev
        });
    #[allow(clippy::cast_possible_truncation)]
    let t = t0.elapsed().as_micros() as u64;
    if shaping {
        let shapes = geom_core::sym::report::take_shape_report();
        let undecided: Vec<Value> = shapes
            .iter()
            .filter(|d| {
                use geom_core::sym::report::ShapeOutcome as O;
                let keep = std::env::var("M30_SHAPE_PRED").unwrap_or_default();
                match d.outcome {
                    O::Definite(_) => false,
                    O::Symbolic => keep.split(',').any(|p| p == d.predicate),
                    _ => true,
                }
            })
            .take(60)
            .map(|d| {
                json!({"p": d.predicate, "o": format!("{:?}", d.outcome),
                    "enc": d.enclosure,
                    "form": d.form.as_deref().map(|f| clip(f, 500)),
                    "early": d.early_form.as_deref().map(|f| clip(f, 300)),
                    "sizes": d.sizes.map(|s| format!("{s:?}"))})
            })
            .collect();
        SHAPES.with(|c| *c.borrow_mut() = Some(json!({"n": shapes.len(), "undecided": undecided})));
    }
    (ev, counts, t)
}

thread_local! {
    static SHAPES: std::cell::RefCell<Option<Value>> = const { std::cell::RefCell::new(None) };
}

fn lane_line<T: topo::AtRestPolicy + Decide>(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
) -> Value {
    json!({"nodes": nodes(doc, ev), "stopped": crate::Stopped::of(ev.outcome).is_some()})
}

/// The zero-width box: every continuous free parameter of the
/// document an axis spanning [0, 0] (toleranced or not: a box that
/// names a variable widens it whatever it carries), in the analyzed
/// box's declaration order where it has one: with `M30_BOX=all`. By
/// default the drive witness's box (toleranced axes only, the rest
/// fixed: a document with no tolerance replays over a box of no axes).
fn zero_box(
    doc: &crate::Doc<crate::program::ProfileProgram>,
) -> crate::analysis::ParamBox {
    let analyzed =
        crate::analysis::analyzed_box(doc, &crate::analysis::AnalysisPolicy::default());
    if std::env::var("M30_BOX").as_deref() != Ok("all") {
        return crate::analysis::ParamBox::of(&analyzed).at_nominal();
    }
    let axes: std::collections::BTreeMap<_, _> = doc
        .free_vars()
        .filter(|(_, p)| matches!(p, crate::doc::FreeVar::Continuous { .. }))
        .map(|(id, _)| (id, crate::analysis::BoxAxis::Varying { lo: 0.0, hi: 0.0 }))
        .collect();
    crate::analysis::ParamBox::from_axes_in(axes, analyzed.order())
}

pub(crate) fn hook<T>(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
    opts: &crate::eval::EvalOptions,
    tol: geom_core::Tol,
) where
    T: crate::eval::OwnRecord + 'static,
{
    if dir().is_none() || INSIDE.with(std::cell::Cell::get) {
        return;
    }
    let Some(ev) = (ev as &dyn core::any::Any).downcast_ref::<Evaluation<f64>>() else {
        return;
    };
    if opts.seed.is_some() || opts.symbols || ev.order.is_empty() {
        return;
    }
    if crate::Stopped::of(ev.outcome).is_some() {
        return;
    }
    quiet(|| {
        // A distinct build: the document's content, the box it ran
        // over, whether a resolver crossed the seam, the sweep.
        let pin = crate::persist::content_pin(doc, tol)
            .map_or_else(|e| format!("unpinned {:?} {}", doc.id(), head(&e)), |p| format!("{p:?}"));
        let given_box = opts.param_box.as_deref().map(|b| format!("{b:?}"));
        let key = format!(
            "{pin}|{given_box:?}|{}|{:?}|{:?}",
            opts.resolver.is_some(),
            opts.boolean_sweep,
            tol
        );
        static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
        if !SEEN.lock().map(|mut s| s.insert(key.clone())).unwrap_or(false) {
            return;
        }
        let zbox = opts
            .param_box
            .as_deref()
            .cloned()
            .unwrap_or_else(|| zero_box(doc));
        let axes = zbox.varying().count();
        let ropts = crate::eval::EvalOptions {
            parallel: false,
            param_box: Some(Arc::new(zbox)),
            ..opts.clone()
        };
        let continuous: Vec<String> = doc
            .free_vars()
            .filter(|(_, p)| matches!(p, crate::doc::FreeVar::Continuous { .. }))
            .map(|(id, p)| format!("{id:?} {}", clip(&format!("{p:?}"), 120)))
            .collect();
        let mut line = json!({
            "k": "build", "key": key, "doc": format!("{:?}", doc.id()),
            "given_box": given_box.is_some(), "axes": axes,
            "resolver": opts.resolver.is_some(),
            "continuous": continuous,
            "f64": lane_line(doc, ev),
        });
        let (sv, counts, t) = run_sym(doc, &ropts, tol);
        if let Some(o) = line.as_object_mut() {
            o.insert("sym".into(), lane_line(doc, &sv));
            o.insert("sym_counts".into(), json!(format!("{counts:?}")));
            o.insert("t_sym_us".into(), json!(t));
            if let Some(sh) = SHAPES.with(|c| c.borrow_mut().take()) {
                o.insert("shapes".into(), sh);
            }
        }
        drop(sv);
        if std::env::var_os("M30_IV").is_some() {
            let t0 = std::time::Instant::now();
            let iv: Evaluation<geom_core::Interval> = crate::eval::evaluate(
                doc,
                None,
                &crate::eval::CancelToken::new(),
                &ropts,
                tol,
            );
            #[allow(clippy::cast_possible_truncation)]
            let t = t0.elapsed().as_micros() as u64;
            if let Some(o) = line.as_object_mut() {
                o.insert("iv".into(), lane_line(doc, &iv));
                o.insert("t_iv_us".into(), json!(t));
            }
        }
        if let Some(w) = std::env::var("M30_WIDTH").ok().and_then(|s| s.parse::<f64>().ok()) {
            let first = doc
                .free_vars()
                .find(|(_, p)| matches!(p, crate::doc::FreeVar::Continuous { .. }))
                .map(|(id, _)| id);
            if let Some(var) = first {
                let mut axes = std::collections::BTreeMap::new();
                axes.insert(var, crate::analysis::BoxAxis::Varying { lo: -w, hi: w });
                let wopts = crate::eval::EvalOptions {
                    parallel: false,
                    param_box: Some(Arc::new(crate::analysis::ParamBox::from_axes(axes))),
                    ..opts.clone()
                };
                let (wv, wc, t) = run_sym(doc, &wopts, tol);
                if let Some(o) = line.as_object_mut() {
                    o.insert("wide_var".into(), json!(format!("{var:?}")));
                    o.insert("wide".into(), lane_line(doc, &wv));
                    o.insert("wide_counts".into(), json!(format!("{wc:?}")));
                    o.insert("t_wide_us".into(), json!(t));
                }
            }
        }
        emit(line);
    });
}

/// A drive's or range search's witness: the document some row drives.
pub(crate) fn driven(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    analyzed: &crate::analysis::AnalyzedBox,
    tol: geom_core::Tol,
) {
    if dir().is_none() {
        return;
    }
    let pin = crate::persist::content_pin(doc, tol)
        .map_or_else(|e| format!("unpinned {:?} {}", doc.id(), head(&e)), |p| format!("{p:?}"));
    emit(json!({"k": "driven", "pin": pin, "doc": format!("{:?}", doc.id()),
        "axes": crate::analysis::ParamBox::of(analyzed).varying().count()}));
}
