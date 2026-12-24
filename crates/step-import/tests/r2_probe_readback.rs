//! Review probe (r2) of PR 10418: the STEP files the sweep probe wrote
//! (`/home/user/r2-step/*.step`, bodies cut on a hyperbola) read back.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, import_step};

#[test]
fn r2_the_exported_cuts_read_back() {
    let tol = Tol::witness();
    let Ok(dir) = std::fs::read_dir("/home/user/r2-step") else {
        println!("[r2] no exported files");
        return;
    };
    for entry in dir {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let nurbs = text.matches("B_SPLINE_CURVE").count();
        let back = import_step(&text, &ImportOptions::default(), tol);
        match &back {
            Ok(step_import::StepImport::Solid { body, .. }) => {
                let m = topo::mass_properties(
                    &topo::test_support::finished("read back", body.clone(), tol),
                    tol,
                    topo::test_support::pinned_resolution(tol),
                );
                println!(
                    "[r2] {path:?}: {nurbs} spline curves, read back, volume {:?}",
                    m.map(|m| (m.enclosure.volume, m.enclosure.volume_pad)).map_err(|e| format!("{e:?}"))
                );
            }
            other => {
                let s = format!("{other:?}");
                println!("[r2] {path:?}: {nurbs} spline curves, NOT A SOLID: {}", s.chars().take(500).collect::<String>());
            }
        }
    }
}
