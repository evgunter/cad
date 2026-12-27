//! PROBE (review of the read door's third method): drives of corpus variables.
#![allow(dead_code, unused, clippy::all)]
mod blocks;
mod corpus;
mod fixture;
use editor_core::drive::drive;
use editor_core::{AnalysisPolicy, Distribution, DocEdit, DriveConfig, FreeVar, VarRef, analyzed_box, apply};
use geom_core::Tol;
use geom_core::sym::early_probe as ep;

#[test]
fn drives() {
    let want = std::env::var("CORPUS_DOC").unwrap();
    let vars: Vec<usize> = std::env::var("VARS").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
    let tol = Tol::witness();
    for d in corpus::documents() {
        if want == "list" {
            println!("DOC {} {}", d.name, d.doc.free_vars().filter(|(_, f)| matches!(f, FreeVar::Continuous { .. })).count());
            continue;
        }
        if d.name != want { continue; }
        for &nth in &vars {
            let Some((var, _)) = d.doc.free_vars().filter(|(_, f)| matches!(f, FreeVar::Continuous { .. })).nth(nth) else { continue };
            let doc = apply(&d.doc, &DocEdit::SetVarDistribution { var: VarRef::Id(var), distribution: Some(Distribution::Band { lo: -1e-3, hi: 1e-3 }) }, tol).unwrap().doc;
            let a = analyzed_box(&doc, &AnalysisPolicy::default());
            ep::take();
            let t = std::time::Instant::now();
            let v = drive(&doc, &a, &DriveConfig { max_leaves: 1, ..DriveConfig::default() }, &editor_core::Stop::default(), tol).unwrap();
            let [asks, read, settled, built, ns, worst] = ep::take();
            println!("DRIVE {want} {nth} mut {} certified {} refused {} in {:.2}s | early asks {asks} read {read} settled {settled} nodes {built} time {:.3}s worst {:.4}s", ep::mutant(), v.certified().len(), v.refused().len(), t.elapsed().as_secs_f64(), ns as f64 / 1e9, worst as f64 / 1e9);
        }
    }
}
