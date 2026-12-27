#![allow(clippy::all, clippy::pedantic, warnings)]
//! Cuts a read body by a box and says the two volumes.
use geom_core::Tol;
use step_import::StepImport;
fn main() {
    let tol = Tol::witness();
    let r = topo::test_support::resolution(1e-6);
    let vol = |b: &topo::AtRestBody<f64>| topo::mass_properties(b, tol, r).map(|m| (m.enclosure.volume, m.enclosure.volume_pad)).map_err(|e| format!("{e:?}").chars().take(120).collect::<String>());
    let boxes = [((-9e-3, 0.93e-3), (-9e-3, 9e-3), (-9e-3, 9e-3)), ((-9e-3, 9e-3), (0.31e-3, 9e-3), (-9e-3, 9e-3)), ((-9e-3, 9e-3), (2e-3, 9e-3), (-0.41e-3, 0.53e-3))];
    for f in std::env::args().skip(1) {
        let t = std::fs::read_to_string(&f).unwrap();
        let body = match step_import::import_step(&t, &step_import::ImportOptions::default(), tol) { Ok(StepImport::Solid { body, .. }) => body, Ok(_) => panic!("no solid"), Err(e) => { println!("{f}: {e}"); continue } };
        let w = vol(&body);
        for (k, b) in boxes.iter().enumerate() {
            let brick = topo::finish(topo::Built::of(topo::test_support::brick::<f64>(b.0, b.1, b.2, tol)), tol).unwrap();
            let say = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r { Ok(r) => format!("{:?}", r.body().map(|b| (vol(&b.body), b.body.faces().count()))), Err(e) => format!("ERR {}", format!("{e:?}").chars().take(170).collect::<String>()) };
            println!("CUT {f} box {k}: whole {w:?} I {} D {}", say(topo::intersect(&body, &brick, tol)), say(topo::subtract(&body, &brick, tol)));
        }
    }
}
