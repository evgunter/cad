//! Reads each STEP file named and prints whether it imports. Copy to
//! `crates/step-import/examples/`; ε is `CAD_TOLERANCE_EPS`.
use geom_core::Tol;
use step_import::{ImportOptions, import_step};

fn main() {
    for file in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&file).unwrap();
        match import_step(&text, &ImportOptions::default(), Tol::witness()) {
            Ok(_) => println!("OK  {file}"),
            Err(e) => println!("ERR {file} {}", e.render()),
        }
    }
}
