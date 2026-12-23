use mini_tour::*;
use pncad::topo::Body;
fn main() {
    let tol = pncad::geom_core::Tol::witness();
    let which = std::env::args().nth(1).unwrap();
    let t = std::time::Instant::now();
    let bodies: Vec<(String, Body<f64>)> = if which == "lily" {
        vec![("lily_leaf_a".into(), lily::leaf_a::<f64>(lily::leaf_a_plan(), tol))]
    } else if which == "teapot" {
        let (r, ev) = teapot::evaluated(tol);
        vec![("teapotvessel".into(), teapot::body_at(&ev, r.joined, tol).clone())]
    } else {
        let stops = skinned::stops(tol);
        stops.into_iter().flat_map(|s| s.bodies).map(|b| (b.name, b.body)).collect()
    };
    eprintln!("built {:?}", t.elapsed());
    for (name, body) in bodies {
        if !["lily_leaf_a", "twisted_loft", "teapotvessel"].contains(&name.as_str()) { continue; }
        let errors = std::env::var("ERRORS").unwrap_or_else(|_| "none".into());
        for error in errors.split(',') {
        // One thread, before the question is asked.
        unsafe { std::env::set_var("SUPPOSE", error) };
        let t = std::time::Instant::now();
        eprintln!("BODY {name} error {error}");
        let g = pncad::topo::geometric(&body, tol).expect("geometric");
        let v = pncad::topo::clearance::embedded(&g, body.faces().map(|(k, _)| k).collect(),
            pncad::geom_core::Band::linear(tol).unwrap(),
            pncad::topo::clearance::Budgets { max_cell_depth: pncad::topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 });
        let v = format!("{:?}", v.verdict);
        eprintln!("VERDICT {name} {:?} {}", t.elapsed(), &v[..v.len().min(700)]);
        }
    }
}
