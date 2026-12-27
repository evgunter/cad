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
            println!("START {want} {nth} of kind {var:?}");
            let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let seen = done.clone();
            let label = want.clone();
            std::thread::spawn(move || {
                let t = std::time::Instant::now();
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(30));
                    if seen.load(std::sync::atomic::Ordering::Relaxed) { break; }
                    let r = |c: &std::sync::atomic::AtomicU64| c.load(std::sync::atomic::Ordering::Relaxed);
                    println!("TICK {label} {nth} mut {} at {:.0}s: early asks {} settled {} nodes {} time {:.3}s worst {:.4}s", ep::mutant(), t.elapsed().as_secs_f64(), r(&ep::ASKS), r(&ep::SETTLED), r(&ep::BUILT), r(&ep::NANOS) as f64 / 1e9, r(&ep::WORST) as f64 / 1e9);
                }
            });
            let t = std::time::Instant::now();
            let v = drive(&doc, &a, &DriveConfig { max_leaves: 1, ..DriveConfig::default() }, &editor_core::Stop::default(), tol).unwrap();
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            let [asks, read, settled, built, ns, worst] = ep::take();
            println!("DRIVE {want} {nth} mut {} certified {} refused {} in {:.2}s | early asks {asks} read {read} settled {settled} nodes {built} time {:.3}s worst {:.4}s", ep::mutant(), v.certified().len(), v.refused().len(), t.elapsed().as_secs_f64(), ns as f64 / 1e9, worst as f64 / 1e9);
        }
    }
}
