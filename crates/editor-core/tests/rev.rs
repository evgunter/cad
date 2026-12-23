//! Review drive, never-merge.
#![allow(clippy::all, dead_code, unused, missing_docs)]
#[path = "corpus/mod.rs"]
mod corpus;
mod fixture;
use editor_core::{AnalysisPolicy, Distribution, DocEdit, DriveConfig, FreeVar, VarRef, analyzed_box, apply};
use geom_core::Tol;
#[test]
fn rev_drive() {
    if std::env::var("REV_MUT").is_ok_and(|m| m == "redraw") { geom::REV.store(1, core::sync::atomic::Ordering::Relaxed); }
    let docs = corpus::documents();
    let get = |k: &str| std::env::var(k).ok();
    let Some(i) = get("REV_DOC").and_then(|s| s.parse::<usize>().ok()) else { println!("DOCS {}", docs.len()); return };
    let w: f64 = get("REV_W").unwrap().parse().unwrap();
    let leaves: usize = get("REV_LEAVES").map_or(1, |s| s.parse().unwrap());
    let d = &docs[i];
    let vars: Vec<_> = d.doc.free_vars().filter_map(|(id, f)| matches!(f, FreeVar::Continuous { .. }).then_some(id)).collect();
    let from: usize = get("REV_FROM").map_or(0, |s| s.parse().unwrap());
    let began = std::time::Instant::now();
    for (k, &var) in vars.iter().enumerate().skip(from) {
        if began.elapsed().as_secs() > 40 { println!("CUT {} at {k} of {}", d.name, vars.len()); break; }
        let edit = DocEdit::SetVarDistribution { var: VarRef::Id(var), distribution: Some(Distribution::Band { lo: -w, hi: w }) };
        let Ok(a) = apply(&d.doc, &edit, Tol::witness()) else { println!("RES {} v{k} NOEDIT", d.name); continue };
        let analyzed = analyzed_box(&a.doc, &AnalysisPolicy::default());
        let depth = if leaves == 1 { 0 } else { 24 };
        match editor_core::drive::drive(&a.doc, &analyzed, &DriveConfig { max_depth: depth, max_leaves: leaves, parallel: false, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness()) {
            Err(_) => println!("RES {} v{k} NODRIVE", d.name),
            Ok(v) => println!("RES {} v{k} {}/{} {}", d.name, v.certified().len(), v.refused().len(),
                v.refused().iter().take(1).map(|l| format!("{:?}", l.reason).chars().take(300).collect::<String>()).collect::<String>()),
        }
    }
}

/// Every prefix of the corpus document's edits up to its split, boxed on
/// one variable: does it certify, and what is undecided.
#[test]
fn rev_shape() {
    if std::env::var("REV_MUT").is_ok_and(|m| m == "redraw") { geom::REV.store(1, core::sync::atomic::Ordering::Relaxed); }
    use editor_core::analysis::ParamBox;
    use editor_core::{CancelToken, EvalOptions, evaluate, Node};
    use geom_core::sym::report::{ShapeOutcome, start_shape_report, take_shape_report};
    let d = corpus::part_select::document();
    let mut r = corpus::Recorder::new();
    for e in d.edits.unwrap() {
        let split = matches!(&e, DocEdit::InsertNode { node, .. } if matches!(**node, Node::Split { .. }));
        r.push(e);
        if split { break; }
    }
    let base = r.doc;
    let vars: Vec<_> = base.free_vars().filter_map(|(id, f)| matches!(f, FreeVar::Continuous { .. }).then_some(id)).collect();
    println!("VARS {}", vars.len());
    for w in [1e-3, 1e-4] {
        for (k, &var) in vars.iter().enumerate() {
            let edit = DocEdit::SetVarDistribution { var: VarRef::Id(var), distribution: Some(Distribution::Band { lo: -w, hi: w }) };
            let Ok(a) = apply(&base, &edit, Tol::witness()) else { continue };
            let analyzed = analyzed_box(&a.doc, &AnalysisPolicy::default());
            let v = editor_core::drive::drive(&a.doc, &analyzed, &DriveConfig { max_depth: 0, max_leaves: 1, parallel: false, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness());
            let v = v.map(|v| format!("{}/{}", v.certified().len(), v.refused().len())).unwrap_or("nodrive".into());
            let many = editor_core::drive::drive(&a.doc, &analyzed, &DriveConfig { max_depth: 12, max_leaves: 256, parallel: false, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness());
            let many = many.map(|v| format!("{}/{}", v.certified().len(), v.refused().len())).unwrap_or("nodrive".into());
            let opts = EvalOptions { param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))), ..EvalOptions::default() };
            start_shape_report();
            let budget = geom_core::SymBudget { max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS, max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE };
            let dials = editor_core::drive::SymbolicDials::default();
            geom_core::sym::with_session_retry(budget, dials.rules, dials.retry, || {
                let _: editor_core::Evaluation<geom_core::Sym<geom_core::Interval>> = evaluate(&a.doc, None, &CancelToken::new(), &opts, Tol::witness());
            });
            let mut und = std::collections::BTreeMap::new();
            let mut asked = 0;
            for s in take_shape_report() {
                if s.predicate == "edge_line_holds" { asked += 1; }
                if matches!(s.outcome, ShapeOutcome::Indeterminate | ShapeOutcome::Invalid) { *und.entry(s.predicate).or_insert(0) += 1; }
            }
            println!("SPLIT w {w} v{k} whole {v} 256-leaf {many} asked {asked} undecided {und:?}");
        }
    }
}
