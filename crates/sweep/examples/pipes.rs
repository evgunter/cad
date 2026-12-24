#![allow(missing_docs, clippy::unwrap_used, clippy::print_stdout)]
use geom_core::{Affine3, Band, Point3, Tol, Vec3};
use sweep::test_support::{finished, tube_frame};
use sweep::{TubeWindow, tube_along_arc, tube_along_arc_hollow};
fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let f = || tube_frame(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x(), tol);
    let w = || TubeWindow::Arc { t0: 0.0, t1: 1.5 };
    let budgets = topo::clearance::Budgets { max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 };
    let only = std::env::var("PIPE").unwrap_or_default();
    for (name, made) in [
        ("A", tube_along_arc_hollow(f(), 0.01, w(), 0.003, 0.002, tol)),
        ("B", tube_along_arc_hollow(f(), 0.001, w(), 0.0003, 0.00029, tol)),
        ("C", tube_along_arc(f(), 0.001, w(), 0.00001, tol)),
    ] {
        if !only.is_empty() && only != name { continue; }
        let body = made.unwrap().body;
        let turn = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7);
        let turned = topo::transform_rigid(&body, &geom_core::test_support::rigid(&turn, tol)).unwrap();
        for (pose, body) in [("built", finished(name, body.clone(), tol)), ("turned", finished(name, turned, tol))] {
            eprintln!("BODY {name} {pose}");
            let faces = body.faces().map(|(k, _)| k).collect();
            let t = std::time::Instant::now();
            let r = topo::clearance::embedded(&body.geometric(), faces, band, budgets);
            println!("ASK {name} {pose} {:.3}s {} {:?}", t.elapsed().as_secs_f64(), format!("{:?}", r.verdict).chars().take(120).collect::<String>(), r.receipt);
        }
    }
}
