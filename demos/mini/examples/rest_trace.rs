use mini_tour::*;
use pncad::topo::Body;
fn main() {
    let tol = pncad::geom_core::Tol::witness();
    let which: Vec<String> = std::env::args().skip(1).collect();
    let mut stops: Vec<TourStop> = Vec::new();
    if which.iter().any(|w| w.contains("spring")) { stops.push(projectbox::stop(tol)); }
    if which.iter().any(|w| w.contains("twisted")) { stops.extend(skinned::stops(tol)); }
    let mut bodies: Vec<(String, Body<f64>)> = stops.into_iter().flat_map(|s| s.bodies).map(|b| (b.name.to_string(), b.body)).collect();
    if which.iter().any(|w| w == "lily_leaf_a") { bodies.push(("lily_leaf_a".into(), lily::leaf_a::<f64>(lily::leaf_a_plan(), tol))); }
    for (name, body) in bodies {
        if !which.contains(&name) { continue; }
        for off in ["none", "10051"] {
            unsafe {
                std::env::remove_var("HULL_OFF"); std::env::remove_var("ALONG_OFF"); std::env::remove_var("BEND_OFF");
                if off == "10051" { std::env::set_var("HULL_OFF", "1"); std::env::set_var("BEND_OFF", "1"); } else
                if off == "both" { std::env::set_var("HULL_OFF", "1"); std::env::set_var("ALONG_OFF", "1"); }
                else if off != "none" { std::env::set_var(off, "1"); }
            }
            let t = std::time::Instant::now();
            eprintln!("BODY {name} off {off}");
            let g = pncad::topo::geometric(&body, tol).expect("geometric");
            let v = pncad::topo::clearance::embedded(&g, body.faces().map(|(k, _)| k).collect(),
                pncad::geom_core::Band::linear(tol).unwrap(),
                pncad::topo::clearance::Budgets { max_cell_depth: pncad::topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 });
            let v = format!("{:?}", v.verdict);
            eprintln!("VERDICT {name} off {off} {:?} {}", t.elapsed(), &v[..v.len().min(500)]);
        }
    }
}
