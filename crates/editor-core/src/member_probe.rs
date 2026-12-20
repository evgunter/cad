//! MEASUREMENT INSTRUMENT (BOXFINISH, ordinary-docs-at-a-millionth).
//! Never for main. M30's item-5 hook re-cut: every top-level `f64`
//! build is replayed at `Sym<Interval>` over a box of half-width
//! `MP_WIDTH` on the document's first continuous parameter, with the
//! shape report installed. Where a node fails there that the `f64` build
//! built, the build is replayed again over POINT boxes `[m, m]` at
//! members `m` across the offset, each with the report installed, and
//! the wide run's undecided decisions are aligned with the members' by
//! ordinal (the decision sequences agree up to the stop where every
//! earlier decision is definite at both).

use std::collections::BTreeSet;
use std::io::Write as _;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{Value, json};

use crate::eval::{Evaluation, NodeResult};

fn dir() -> Option<&'static std::path::Path> {
    static DIR: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| std::env::var_os("MP_DIR").map(Into::into))
        .as_deref()
}

fn emit(line: &Value) {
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
    if let Some(f) = file
        && let Ok(mut f) = f.lock()
    {
        let _ = writeln!(f, "{line}");
    }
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

fn standing<T: topo::AtRestPolicy + geom_core::Decide>(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
) -> Vec<(String, String, &'static str, Option<String>, Option<String>)> {
    ev.order
        .iter()
        .map(|&id| {
            let kind = doc
                .node(id)
                .map_or_else(|| "?".to_owned(), |n| clip(&format!("{n:?}"), 40));
            let kind = kind
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or("?")
                .to_owned();
            let (st, fail, esc1) = match ev.nodes.get(&id) {
                Some(NodeResult::Ok(v)) => (
                    "ok",
                    None,
                    v.escalations.first().map(|e| clip(&format!("{:?}", e.source), 500)),
                ),
                Some(NodeResult::Failed(e)) => (
                    "failed",
                    Some(clip(&format!("{:?}", e.kind), 500)),
                    e.escalations.first().map(|e| clip(&format!("{:?}", e.source), 500)),
                ),
                Some(NodeResult::Members(_)) => ("members", None, None),
                Some(_) => ("poisoned", None, None),
                None => ("absent", None, None),
            };
            (format!("{id:?}"), kind, st, fail, esc1)
        })
        .collect()
}

type Shapes = Vec<geom_core::sym::report::DecisionShape>;

fn run_at(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    opts: &crate::eval::EvalOptions,
    tol: geom_core::Tol,
    var: crate::VarId,
    lo: f64,
    hi: f64,
) -> (Evaluation<geom_core::Sym<geom_core::Interval>>, Shapes) {
    let mut axes = std::collections::BTreeMap::new();
    axes.insert(var, crate::analysis::BoxAxis::Varying { lo, hi });
    let o = crate::eval::EvalOptions {
        parallel: false,
        param_box: Some(Arc::new(crate::analysis::ParamBox::from_axes(axes))),
        ..opts.clone()
    };
    let dials = crate::drive::SymbolicDials::default();
    let budget = dials.budget();
    let memo = Arc::new(geom_core::sym::DriveMemo::new(budget, dials.rules));
    geom_core::sym::report::start_shape_report();
    let (ev, _) =
        geom_core::sym::with_session_memo_retry(budget, dials.rules, dials.retry, &memo, || {
            crate::eval::evaluate::<geom_core::Sym<geom_core::Interval>>(
                doc,
                None,
                &crate::eval::CancelToken::new(),
                &o,
                tol,
            )
        });
    (ev, geom_core::sym::report::take_shape_report())
}

fn shape_json(i: usize, d: &geom_core::sym::report::DecisionShape) -> Value {
    json!({"i": i, "p": d.predicate, "o": format!("{:?}", d.outcome), "enc": d.enclosure})
}

pub(crate) fn hook<T: topo::AtRestPolicy + geom_core::Decide + 'static>(
    doc: &crate::Doc<crate::program::ProfileProgram>,
    ev: &Evaluation<T>,
    opts: &crate::eval::EvalOptions,
    tol: geom_core::Tol,
) {
    if dir().is_none() || INSIDE.with(std::cell::Cell::get) {
        return;
    }
    let Some(ev) = (ev as &dyn core::any::Any).downcast_ref::<Evaluation<f64>>() else {
        return;
    };
    if !opts.seeding.is_empty() || opts.symbols || opts.param_box.is_some() || ev.order.is_empty()
    {
        return;
    }
    if crate::Stopped::of(ev.outcome).is_some() {
        return;
    }
    let Some(w) = std::env::var("MP_WIDTH").ok().and_then(|s| s.parse::<f64>().ok()) else {
        return;
    };
    let was = INSIDE.with(|c| c.replace(true));
    let pin = crate::persist::content_pin(doc, tol)
        .map_or_else(|_| format!("unpinned {:?}", doc.id()), |p| format!("{p:?}"));
    let key = format!("{pin}|{}|{:?}", opts.resolver.is_some(), opts.boolean_sweep);
    static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let fresh = SEEN.lock().map(|mut s| s.insert(key.clone())).unwrap_or(false);
    let first = doc
        .free_vars()
        .find(|(_, p)| matches!(p, crate::doc::FreeVar::Continuous { .. }))
        .map(|(id, p)| (id, clip(&format!("{p:?}"), 200)));
    if fresh && let Some((var, vdesc)) = first {
        let f64_st = standing(doc, ev);
        let (wv, wshapes) = run_at(doc, opts, tol, var, -w, w);
        let wst = standing(doc, &wv);
        // A stop: a node the f64 build built and the wide run failed.
        let stops: Vec<&(String, String, &str, Option<String>, Option<String>)> = wst
            .iter()
            .zip(&f64_st)
            .filter(|(w, f)| w.2 == "failed" && f.2 == "ok")
            .map(|(w, _)| w)
            .collect();
        let undecided: Vec<usize> = wshapes
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                !matches!(d.outcome, geom_core::sym::report::ShapeOutcome::Definite(_))
                    && !matches!(d.outcome, geom_core::sym::report::ShapeOutcome::Symbolic)
            })
            .map(|(i, _)| i)
            .collect();
        let mut line = json!({
            "k": "build", "key": key, "var": format!("{var:?}"), "vdesc": vdesc,
            "f64": f64_st.iter().map(|s| json!([s.0, s.1, s.2])).collect::<Vec<_>>(),
            "wide": wst.iter().map(|s| json!([s.0, s.1, s.2, s.3, s.4])).collect::<Vec<_>>(),
            "wide_n": wshapes.len(),
            "wide_undecided": undecided.iter().map(|&i| shape_json(i, &wshapes[i])).collect::<Vec<_>>(),
        });
        if !stops.is_empty() {
            let steps: Vec<f64> = std::env::var("MP_MEMBERS")
                .ok()
                .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
                .unwrap_or_else(|| vec![-1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0]);
            let mut members = Vec::new();
            for t in steps {
                let m = t * w;
                let (pv, pshapes) = run_at(doc, opts, tol, var, m, m);
                let pst = standing(doc, &pv);
                let agree = wshapes
                    .iter()
                    .zip(&pshapes)
                    .take_while(|(a, b)| a.predicate == b.predicate)
                    .count();
                let at: Vec<Value> = undecided
                    .iter()
                    .map(|&i| pshapes.get(i).map_or(Value::Null, |d| shape_json(i, d)))
                    .collect();
                let preds: BTreeSet<&str> = stops
                    .iter()
                    .filter_map(|s| s.4.as_deref())
                    .chain(stops.iter().filter_map(|s| s.3.as_deref()))
                    .flat_map(|t| t.split("predicate: Some(\"").skip(1))
                    .filter_map(|t| t.split('"').next())
                    .collect();
                let small: Vec<Value> = pshapes
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| preds.contains(d.predicate))
                    .filter(|(_, d)| d.enclosure.is_some_and(|(lo, hi)| lo.abs().max(hi.abs()) < 1e-4))
                    .map(|(i, d)| shape_json(i, d))
                    .collect();
                members.push(json!({
                    "m": m, "n": pshapes.len(), "agree": agree, "preds": preds, "small": small,
                    "nodes": pst.iter().map(|s| json!([s.0, s.2, s.3])).collect::<Vec<_>>(),
                    "at": at,
                }));
            }
            if let Some(o) = line.as_object_mut() {
                o.insert("members".into(), json!(members));
            }
        }
        emit(&line);
    }
    INSIDE.with(|c| c.set(was));
}
