//! NEVER MERGE. The corner gap probe. GAP_VAR is the index among kitchen_sink's
//! continuous variables (0-based; 5, 19, 34, 36 are mint ordinals 22, 77, 163,
//! 231), GAP_DIV the divisor of eps giving the half-width (default 16).
//! GAP_MODE: 0 as main, 1 one record per gapped reading, 2 one record and the gap
//! always carried. zz_gap_probe drives one leaf; zz_gap_part prints both records
//! at the parting. GAP_FOOT=1 prints a backtrace at each undecided foot gap;
//! GAP_TRACE=1 prints each overlap corner reading's two rays.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]
use editor_core::{AnalysisPolicy, Distribution, DocEdit, DriveConfig, FreeVar, VarRef, analyzed_box, apply, drive};
use geom_core::Tol;

#[test]
fn zz_gap_probe() {
    let want = std::env::var("GAP_DOC").unwrap_or_else(|_| "kitchen_sink".into());
    let only: Option<usize> = std::env::var("GAP_VAR").ok().map(|s| s.parse().unwrap());
    let div: f64 = std::env::var("GAP_DIV").ok().map_or(16.0, |s| s.parse().unwrap());
    let tol = Tol::witness();
    let d = crate::corpus::documents().into_iter().find(|d| d.name == want).unwrap();
    let vars: Vec<_> = d.doc.free_vars().filter_map(|(id, f)| matches!(f, FreeVar::Continuous { .. }).then_some(id)).collect();
    eprintln!("GAPDOC {want} vars {}", vars.len());
    for (i, var) in vars.iter().enumerate() {
        if only.is_some_and(|o| o != i) { continue; }
        let mut doc = d.doc.clone();
        for v in &vars {
            let half = tol.eps() / div;
            let dist = (v == var).then_some(Distribution::Band { lo: -half, hi: half });
            doc = apply(&doc, &DocEdit::SetVarDistribution { var: VarRef::Id(*v), distribution: dist }, tol).unwrap().doc;
        }
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = DriveConfig { max_leaves: std::env::var("GAP_LEAVES").ok().map_or(1, |s| s.parse().unwrap()), ..DriveConfig::default() };
        let t = std::time::Instant::now();
        match drive(&doc, &analyzed, &config, &editor_core::Stop::default(), tol) {
            Ok(v) => eprintln!("GAPVAR {i} {var:?} certified {} refused {:?} {:?}", v.certified().len(), v.refused().iter().map(|r| format!("{:?}", r.reason).chars().take(600).collect::<String>()).collect::<Vec<_>>(), t.elapsed()),
            Err(e) => eprintln!("GAPVAR {i} {var:?} refusal {e:?}"),
        }
    }
}

#[test]
fn zz_gap_part() {
    use editor_core::analysis::ParamBox;
    use editor_core::{CancelToken, EvalOptions, Evaluation, evaluate};
    use geom_core::{Interval, Sym, SymRules};
    let want = std::env::var("GAP_DOC").unwrap_or_else(|_| "kitchen_sink".into());
    let only: usize = std::env::var("GAP_VAR").unwrap().parse().unwrap();
    let tol = Tol::witness();
    let d = crate::corpus::documents().into_iter().find(|d| d.name == want).unwrap();
    let vars: Vec<_> = d.doc.free_vars().filter_map(|(id, f)| matches!(f, FreeVar::Continuous { .. }).then_some(id)).collect();
    let mut doc = d.doc.clone();
    for (i, v) in vars.iter().enumerate() {
        let half = tol.eps() / std::env::var("GAP_DIV").ok().map_or(16.0, |s| s.parse::<f64>().unwrap());
        let dist = (i == only).then_some(Distribution::Band { lo: -half, hi: half });
        doc = apply(&doc, &DocEdit::SetVarDistribution { var: VarRef::Id(*v), distribution: dist }, tol).unwrap().doc;
    }
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let w: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
    let opts = EvalOptions { param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))), ..EvalOptions::default() };
    geom_core::sym::with_session_rules(DriveConfig::default().symbolic.budget(), SymRules::shipped(), || {
        let ev: Evaluation<Sym<Interval>> = evaluate(&doc, None, &CancelToken::new(), &opts, tol);
        for id in &ev.order {
            if let Some(e) = ev.result(*id).and_then(|r| r.escalations()) {
                let mut m = std::collections::BTreeMap::new();
                for x in e.iter() { m.entry(x.predicate()).or_insert_with(Vec::new).push(format!("{:?}", x.source.margin)); }
                for (k, v) in m { eprintln!("GAPESC {only} {id:?} {k} x{} first {}", v.len(), v[0]); }
            }
            let (Some(x), Some(y)) = (w.result(*id).and_then(|r| r.verdicts()), ev.result(*id).and_then(|r| r.verdicts())) else { continue };
            let c = x.iter().zip(y.iter()).take_while(|(p, q)| p == q).count();
            let n = x.len().max(y.len());
            if c < n {
                eprintln!("GAPPART {only} escalations box {:?}", ev.result(*id).and_then(|r| r.escalations()).map(|e| e.len()));
                eprintln!("GAPPART {only} {id:?} parts at {c} of {} / {}", x.len(), y.len());
                for (lane, v) in [("f64", x), ("box", y)] {
                    for (k, r) in v.iter().enumerate().skip(c.saturating_sub(5)).take(14) {
                        eprintln!("GAPPART {only}   {lane} {k} {} {:?} {:?}", r.predicate, r.sign, r.role);
                    }
                }
                let hist = |v: &[geom_core::k_stats::Verdict]| { let mut m = std::collections::BTreeMap::new(); for r in v.iter() { *m.entry(r.predicate).or_insert(0i64) += 1; } m };
                let (a, b) = (hist(&x.iter().copied().collect::<Vec<_>>()), hist(&y.iter().copied().collect::<Vec<_>>()));
                for k in a.keys().chain(b.keys()).collect::<std::collections::BTreeSet<_>>() {
                    let (p, q) = (a.get(k).copied().unwrap_or(0), b.get(k).copied().unwrap_or(0));
                    if p != q { eprintln!("GAPPART {only}   count {k} f64 {p} box {q}"); }
                }
            }
        }
    });
}

/// Wide boxes: GAP_DOC a corpus document or `study:<name>`, GAP_H the
/// half-width in the variable's own unit, GAP_VAR an index or `dist` (every
/// variable that already carries a distribution).
#[test]
fn zz_gap_wide() {
    let want = std::env::var("GAP_DOC").unwrap();
    let h: f64 = std::env::var("GAP_H").unwrap().parse().unwrap();
    let pick = std::env::var("GAP_VAR").unwrap();
    let leaves: usize = std::env::var("GAP_LEAVES").unwrap().parse().unwrap();
    let tol = Tol::witness();
    let base = match want.strip_prefix("study:") {
        Some(name) => {
            let study = crate::m10_9_pins_interval::measured_studies(tol).into_iter().find(|s| s.name == name).unwrap();
            (study.at)(study.certifies_at * tol.eps())
        }
        None => crate::corpus::documents().into_iter().find(|d| d.name == want).unwrap().doc,
    };
    let vars: Vec<_> = base.free_vars().filter_map(|(id, f)| match f { FreeVar::Continuous { distribution, .. } => Some((id, distribution.is_some())), _ => None }).collect();
    let mut doc = base.clone();
    for (i, (v, has)) in vars.iter().enumerate() {
        let on = if pick == "dist" { *has } else { pick.parse::<usize>().unwrap() == i };
        doc = apply(&doc, &DocEdit::SetVarDistribution { var: VarRef::Id(*v), distribution: on.then_some(Distribution::Band { lo: -h, hi: h }) }, tol).unwrap().doc;
    }
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig { max_leaves: leaves, parallel: false, ..DriveConfig::default() };
    let t = std::time::Instant::now();
    match drive(&doc, &analyzed, &config, &editor_core::Stop::default(), tol) {
        Ok(v) => {
            let mut why = std::collections::BTreeMap::new();
            for r in v.refused() { *why.entry(format!("{:?}", r.reason).chars().take(150).collect::<String>()).or_insert(0) += 1; }
            eprintln!("GAPWIDE {want} h {h:e} var {pick} mode {} | certified {} refused {} | {:?} | {why:?} | {:.1}s", std::env::var("GAP_MODE").unwrap_or_default(), v.certified().len(), v.refused().len(), v.accounting(), t.elapsed().as_secs_f64());
        }
        Err(e) => eprintln!("GAPWIDE {want} h {h:e} var {pick} refusal {:.200}", format!("{e:?}")),
    }
}
