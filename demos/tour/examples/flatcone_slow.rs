//! Scratch: time three slow tour bodies' embedding asks.
use pncad::geom_core::{Band, Tol};
use pncad::topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};

const BUDGETS: Budgets = Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 };
const NAMES: [&str; 5] = ["lily_sepal_a", "lily_sepal_b", "lily_sepal_c", "twisted_loft", "twisted_duct_shadow_y"];

fn calls() -> u64 { pncad::geom::surfaces::along::JET_ALONG_CALLS.load(std::sync::atomic::Ordering::Relaxed) }

fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let runs: usize = std::env::var("RUNS").map_or(3, |s| s.parse().unwrap());
    let mut stops = demo_tour::lily::stops(tol);
    stops.extend(demo_tour::skinned::stops(tol));
    for stop in &stops {
        for sb in &stop.bodies {
            if !NAMES.contains(&sb.name.as_ref()) { continue; }
            let geometric = pncad::topo::geometric(&sb.body, tol).unwrap();
            let faces: Vec<_> = sb.body.faces().map(|(k, _)| k).collect();
            for r in 0..runs {
                let c0 = calls();
                let t = std::time::Instant::now();
                let report = embedded(&geometric, faces.clone(), band, BUDGETS);
                let dt = t.elapsed().as_secs_f64();
                println!("SLOW {}/{} run {r} {:.3}s splits {} disc {} jet_along {}", stop.name, sb.name, dt, report.receipt.splits, report.receipt.discharged, calls() - c0);
            }
        }
    }
}
