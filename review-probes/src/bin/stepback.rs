//! Is the partial revolve's STEP re-import refusal main's? Two separately drawn regions, united, exported, read back.
use review_probes::*; use sweep::*; use geom_core::*;
fn main() {
    let ax = || RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let a = revolve(&valid(&[rect(1.0, 0.0, 4.0, 4.0), rect(2.0, 1.0, 2.0, 2.0)]).unwrap(), ax(), Revolution::Partial(1.0), tol()).unwrap().body;
    let b = revolve(&valid(&[rect(2.5, 1.5, 1.0, 1.0)]).unwrap(), ax(), Revolution::Partial(1.0), tol()).unwrap().body;
    let mut m: topo::Body<f64> = (*a).clone(); topo::graft_disjoint_all_keyed(&mut m, &b).unwrap(); let m = topo::test_support::finished("m", m, tol());
    let t = step_export::step_string(&m, &step_export::StepOptions::default(), tol()).unwrap();
    println!("solids {}; import: {}", m.solids().count(), match step_import::import_step(&t, &step_import::ImportOptions::default(), tol()) { Ok(_) => "ok".into(), Err(e) => e.render().to_string() });
}
