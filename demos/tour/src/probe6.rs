//! PROBE (boxfinish/probe-6, M31): never merged. `demo-tour probe6
//! [links]` under `--features probe6`.
//!
//! A. The chain's pins at `Sym<Interval>` over the whole box, as
//!    `chaintol::certified_pin_boxes` reads them: per pin, what the
//!    evaluation holds (finished or leaf), the composing map's widths,
//!    then `export::body_in_space` under the shape report: every
//!    `dihedral_sign` decision's outcome and enclosure, and for a
//!    blocked one its form, sizes, DAG census and explanation; the
//!    refusal; the refusing edges' faces and surfaces.
//! B. The same pins at the recording scalar `Probe` (`f64` values) at
//!    members of the box (nominal, the 2^n corners, a 3^n grid), by a
//!    value edit per joint: `body_in_space` again, and every
//!    `dihedral_sign` margin the move's finish samples.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use std::sync::Arc;

use pncad::analysis::{AnalysisPolicy, DriveConfig, ParamBox, analyzed_box};
use pncad::document::{
    CancelToken, DocEdit, EvalOptions, Evaluation, FreeValue, Held, NodeResult, ProfileDoc,
    VarId, apply, evaluate,
};
use pncad::geom_core::k_stats::{self, Probe};
use pncad::geom_core::sym::report;
use pncad::geom_core::{Bounds, Interval, ParamSymbol, Sym, SymBudget, Tol};

use crate::chain::study;

type S = Sym<Interval>;

fn iv(s: S) -> (f64, f64) {
    let v = s.value();
    (v.lo(), v.hi())
}

fn wid(s: S) -> f64 {
    let (lo, hi) = iv(s);
    hi - lo
}

pub fn run(links: usize, tol: Tol) {
    let built = study(links, tol);
    let analyzed = analyzed_box(&built.doc, &AnalysisPolicy::default());
    let joints: Vec<(VarId, String, f64, f64, f64)> = analyzed
        .varying()
        .map(|(var, p)| {
            (
                var,
                built
                    .doc
                    .var_name(var)
                    .map_or_else(|| "?".to_owned(), |n| format!("{n:?}")),
                p.nominal,
                p.offsets.lo,
                p.offsets.hi,
            )
        })
        .collect();
    println!("P6 links {links} pins {}", built.pins.len());
    for (var, name, nominal, lo, hi) in &joints {
        println!(
            "P6 JOINT {name} digest {:#x} nominal {nominal} offsets [{lo}, {hi}]",
            var.0.digest()
        );
    }
    if std::env::var_os("P6_SKIP_SYM").is_none() {
        sym_part(&built, &joints, links);
    }
    if std::env::var_os("P6_SKIP_F64").is_none() {
        probe_part(&built, &joints, tol);
    }
}

fn sym_part(built: &crate::chain::Chain, joints: &[(VarId, String, f64, f64, f64)], links: usize) {
    let analyzed = analyzed_box(&built.doc, &AnalysisPolicy::default());
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let dials = DriveConfig::default().symbolic;
    let budget = SymBudget {
        max_terms: dials.max_terms,
        max_degree: dials.max_degree,
    };
    let explain: usize = std::env::var("P6_EXPLAIN")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    let ((), _) = (
        pncad::geom_core::sym::with_session_rules(budget, dials.rules, || {
            for (var, name, ..) in joints {
                report::name_param(ParamSymbol::new(var.0.digest()), name);
            }
            let t = std::time::Instant::now();
            let ev: Evaluation<S> =
                evaluate(&built.doc, None, &CancelToken::new(), &opts, Tol::witness());
            println!("P6 SYM evaluate {:.2} s", t.elapsed().as_secs_f64());
            for id in &ev.order {
                if let Some(NodeResult::Failed(e)) = ev.result(*id) {
                    println!("P6 SYM node {id} FAILED {:?}", e.kind);
                }
            }
            for (k, id) in built.pins.iter().enumerate() {
                let payload = &ev.value(*id).expect("the pin evaluated").payload;
                let Some(Some(body)) = payload.one_body() else {
                    panic!("a placed pin evaluates to a body");
                };
                let held = body.holding();
                let kind = match held {
                    Held::Finished(_) => "Finished",
                    Held::Leaf(_) => "Leaf",
                };
                println!("P6 PIN {k} node {id} held {kind}");
                match pncad::document::in_space(body) {
                    None => println!("P6 PIN {k} map none (in the world's coordinates)"),
                    Some(m) => {
                        let o = m.origin();
                        let (u, v, w) = (m.u().get(), m.v().get(), m.w().get());
                        println!(
                            "P6 PIN {k} map origin x {:?} y {:?} z {:?}",
                            iv(o.x),
                            iv(o.y),
                            iv(o.z)
                        );
                        println!(
                            "P6 PIN {k} map u {:?} {:?} {:?} | v {:?} {:?} {:?} | w {:?} {:?} {:?}",
                            iv(u.x),
                            iv(u.y),
                            iv(u.z),
                            iv(v.x),
                            iv(v.y),
                            iv(v.z),
                            iv(w.x),
                            iv(w.y),
                            iv(w.z)
                        );
                        println!(
                            "P6 PIN {k} map widths origin {:.3e} {:.3e} u {:.3e} {:.3e} v {:.3e} {:.3e}",
                            wid(o.x),
                            wid(o.y),
                            wid(u.x),
                            wid(u.y),
                            wid(v.x),
                            wid(v.y)
                        );
                    }
                }
                // the held body before the move: its vertices' widths
                let mut maxw: f64 = 0.0;
                for (_, p) in held.vertex_points() {
                    maxw = maxw.max(wid(p.x)).max(wid(p.y)).max(wid(p.z));
                }
                println!("P6 PIN {k} held vertices' max width {maxw:.3e}");
                report::explain_depth(explain);
                report::start_shape_report();
                let _ = report::p6_take();
                let t = std::time::Instant::now();
                let moved = pncad::export::body_in_space(body, Tol::witness());
                let secs = t.elapsed().as_secs_f64();
                let shapes = report::take_shape_report();
                report::explain_depth(0);
                let dags = report::p6_take();
                let mut counts: std::collections::BTreeMap<(&str, String), usize> =
                    std::collections::BTreeMap::new();
                for s in &shapes {
                    *counts
                        .entry((s.predicate, format!("{:?}", s.outcome)))
                        .or_default() += 1;
                }
                println!("P6 PIN {k} move {secs:.2} s decisions {counts:?}");
                let mut shown_preds: Vec<&str> = Vec::new();
                for (pred, d) in &dags {
                    if (*pred == "dihedral_sign" || *pred == "dihedral_wedge")
                        && !shown_preds.contains(pred)
                    {
                        shown_preds.push(pred);
                        println!("P6 PIN {k} BLOCKED {pred} DAG {d}");
                    } else {
                        println!("P6 PIN {k} BLOCKED {pred} (census {} bytes)", d.len());
                    }
                }
                let mut shown = 0;
                for (i, s) in shapes.iter().enumerate() {
                    let blocked = s.form.is_some();
                    let dag: Option<&(&str, String)> = None;
                    if s.predicate != "dihedral_sign" {
                        continue;
                    }
                    println!(
                        "P6 PIN {k} DS #{i} outcome {:?} enclosure {:?}",
                        s.outcome, s.enclosure
                    );
                    if blocked && shown < 2 {
                        shown += 1;
                        println!("P6 PIN {k} DS #{i} sizes {:?}", s.sizes);
                        if let Some((_, d)) = dag {
                            println!("P6 PIN {k} DS #{i} DAG {d}");
                        }
                        println!("P6 PIN {k} DS #{i} PLAIN {}", s.form.as_deref().unwrap_or(""));
                        println!(
                            "P6 PIN {k} DS #{i} EARLY {}",
                            s.early_form.as_deref().unwrap_or("")
                        );
                        println!(
                            "P6 PIN {k} DS #{i} EXPLAIN\n{}",
                            s.explain.as_deref().unwrap_or("")
                        );
                    }
                }
                // Taken first, then moved: the public doors' spelling.
                if let Some(map) = pncad::document::in_space(body) {
                    report::start_shape_report();
                    let t = std::time::Instant::now();
                    let taken = held.finished(Tol::witness());
                    let after = taken.as_ref().map(|f| {
                        pncad::topo::FinishedBody::moved(&**f, &map, Tol::witness())
                    });
                    let secs = t.elapsed().as_secs_f64();
                    let shapes = report::take_shape_report();
                    let _ = report::p6_take();
                    let mut counts: std::collections::BTreeMap<(&str, String), usize> =
                        std::collections::BTreeMap::new();
                    for s in &shapes {
                        *counts
                            .entry((s.predicate, format!("{:?}", s.outcome)))
                            .or_default() += 1;
                    }
                    println!(
                        "P6 PIN {k} TAKEN-THEN-MOVED take {} move {} in {secs:.3} s decisions {counts:?}",
                        if taken.is_ok() { "ok" } else { "REFUSED" },
                        match &after {
                            Ok(Ok(_)) => "ok".to_owned(),
                            Ok(Err(e)) => format!("REFUSED {e:?}"),
                            Err(_) => "-".to_owned(),
                        }
                    );
                }
                match moved {
                    Ok(_) => println!("P6 PIN {k} body_in_space OK"),
                    Err(e) => {
                        println!("P6 PIN {k} body_in_space REFUSED {e:?}");
                        describe_edges(k, held);
                    }
                }
            }
        }),
        (),
    )
    .0;
    let _ = links;
}

fn describe_edges(k: usize, held: &Held<S>) {
    for (ek, edge) in held.edges() {
        let fp = held.face_of_half_edge(edge.he_plus);
        let fm = held.face_of_half_edge(edge.he_minus);
        let surf = |f: Option<pncad::topo::FaceKey>| {
            f.and_then(|f| held.face(f))
                .map(|fv| {
                    let s = fv.surface().map(|s| match s {
                        pncad::geom::Surface::Plane { .. } => "Plane".to_owned(),
                        pncad::geom::Surface::Cylinder { .. } => "Cylinder".to_owned(),
                        other => format!("{:.60}", format!("{other:?}")),
                    });
                    format!("{:?} sense {} {:?}", fv.key(), fv.sense(), s)
                })
                .unwrap_or_default()
        };
        let curve = held
            .stored_curve(ek)
            .map(|c| format!("{:.120}", format!("{c:?}")))
            .unwrap_or_default();
        println!(
            "P6 PIN {k} EDGE {ek:?} plus-face [{}] minus-face [{}] curve {curve}",
            surf(fp),
            surf(fm)
        );
    }
}

fn members(joints: &[(VarId, String, f64, f64, f64)]) -> Vec<(String, Vec<f64>)> {
    let n = joints.len();
    let mut out = vec![("nominal".to_owned(), vec![0.0; n])];
    for c in 0..(1usize << n) {
        let offs: Vec<f64> = (0..n)
            .map(|j| if c >> j & 1 == 1 { joints[j].4 } else { joints[j].3 })
            .collect();
        out.push((format!("corner{c}"), offs));
    }
    let g: usize = std::env::var("P6_GRID")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    let total = g.pow(n as u32);
    for i in 0..total {
        let mut r = i;
        let offs: Vec<f64> = (0..n)
            .map(|j| {
                let t = r % g;
                r /= g;
                let (lo, hi) = (joints[j].3, joints[j].4);
                if g == 1 {
                    0.5 * (lo + hi)
                } else {
                    lo + (hi - lo) * t as f64 / (g - 1) as f64
                }
            })
            .collect();
        out.push((format!("grid{i}"), offs));
    }
    out
}

fn probe_part(built: &crate::chain::Chain, joints: &[(VarId, String, f64, f64, f64)], tol: Tol) {
    let mut agg: Vec<(f64, f64, usize, usize, usize)> =
        vec![(f64::INFINITY, f64::NEG_INFINITY, 0, 0, 0); built.pins.len()];
    for (label, offs) in members(joints) {
        let mut doc: ProfileDoc = built.doc.clone();
        for ((var, _, nominal, ..), off) in joints.iter().zip(&offs) {
            doc = apply(
                &doc,
                &DocEdit::SetVarValue {
                    var: (*var).into(),
                    value: FreeValue::Continuous(nominal + off),
                },
                tol,
            )
            .expect("a value edit")
            .doc;
        }
        let ev: Evaluation<Probe> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let mut line = format!("P6 F64 {label} offs {offs:?}");
        for (k, id) in built.pins.iter().enumerate() {
            let payload = &ev.value(*id).expect("the pin evaluated").payload;
            let Some(Some(body)) = payload.one_body() else {
                panic!("a placed pin evaluates to a body");
            };
            k_stats::start_recording();
            let moved = pncad::export::body_in_space(body, Tol::witness());
            let samples = k_stats::take_samples();
            let ds: Vec<f64> = samples
                .iter()
                .filter(|s| s.predicate == "dihedral_sign")
                .map(|s| s.margin)
                .collect();
            let (mn, mx) = ds
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &m| {
                    (a.min(m), b.max(m))
                });
            let neg = ds.iter().filter(|m| **m < 0.0).count();
            let a = &mut agg[k];
            a.0 = a.0.min(mn);
            a.1 = a.1.max(mx);
            a.2 += ds.len();
            a.3 += neg;
            a.4 += usize::from(moved.is_err());
            let _ = write_in(&mut line, k, ds.len(), mn, mx, neg, moved.is_ok());
            if std::env::var_os("P6_ALL_DS").is_some() && label == "nominal" {
                println!("P6 F64 nominal pin {k} ds {ds:?}");
            }
        }
        println!("{line}");
    }
    for (k, a) in agg.iter().enumerate() {
        println!(
            "P6 F64 SUMMARY pin {k} dihedral_sign samples {} min {:e} max {:e} negative {} moves refused {}",
            a.2, a.0, a.1, a.3, a.4
        );
    }
}

fn write_in(line: &mut String, k: usize, n: usize, mn: f64, mx: f64, neg: usize, ok: bool) -> std::fmt::Result {
    use std::fmt::Write as _;
    write!(line, " | pin{k} n{n} [{mn:.6e},{mx:.6e}] neg{neg} {}", if ok { "ok" } else { "REFUSED" })
}
