//! Review probe: cups read back from STEP (`BOF_STEP` names the directory).
use geom_core::Tol;
#[test]
fn cups_read_back() {
    let Ok(dir) = std::env::var("BOF_STEP") else { return };
    let tol = Tol::witness();
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let body = match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
            Ok(step_import::StepImport::Solid { body, .. }) => body,
            other => { println!("STEP {:?}: import {}", f.file_name().unwrap(), format!("{other:?}").chars().take(300).collect::<String>()); continue }
        };
        let r = topo::clearance::embedded(&body.geometric(), body.faces().map(|(f, _)| f).collect(),
            geom_core::Band::linear(tol).unwrap(),
            topo::clearance::Budgets { max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 });
        println!("STEP {:?}: {:?} {}", f.file_name().unwrap(), r.verdict, r.receipt.splits);
    }
}
