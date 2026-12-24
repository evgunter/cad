use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{CancelToken, EvalOptions, Evaluation, evaluate};
fn run() {
    let tol = geom_core::Tol::witness();
    for want in std::env::var("ZZ_CASE").unwrap().split(';') {
        let name = want.split('#').next().unwrap();
        let doc = editor_core::load(&std::fs::read_to_string(format!("{}/{name}.json", std::env::var("ZZ_DOCS").unwrap())).unwrap(), tol).unwrap();
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        for _ in 0..std::env::var("ZZ_REPEAT").map_or(1, |n| n.parse().unwrap()) {
            let t = std::time::Instant::now();
            let _w: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
            let f = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            let r = drive(&doc, &analyzed, &DriveConfig { max_leaves: 8, parallel: false, ..DriveConfig::default() }, &editor_core::Stop::default(), tol).unwrap();
            println!("ROW {want} boxed=1 c{} r{} s{} drive={:.3} f64_eval={f:.4}", r.receipt().certified, r.receipt().refused, r.receipt().splits, t.elapsed().as_secs_f64());
        }
    }
}
fn main() { std::thread::Builder::new().stack_size(64 << 20).spawn(run).unwrap().join().unwrap(); }
