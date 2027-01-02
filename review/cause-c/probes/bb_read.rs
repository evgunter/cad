//! Reads STEP files: args are paths. Prints verdict, counts, volume, or the whole refusal.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::Tol;
fn main() {
    let t = Tol::witness();
    for p in std::env::args().skip(1) {
        let text = std::fs::read(&p).unwrap(); let n = std::path::Path::new(&p).file_name().unwrap().to_string_lossy().into_owned(); let c = std::time::Instant::now();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match step_import::import_step(&text, &step_import::ImportOptions::default(), t) {
            Ok(step_import::StepImport::Solid { body, .. }) => format!("ok {}v{}e{}f {:?}", body.vertices().count(), body.edges().count(), body.faces().count(), topo::mass_properties(&body, t, topo::test_support::pinned_resolution(t)).map(|m| m.enclosure)),
            Ok(_) => "other".into(),
            Err(e) => format!("ERR {e:?} || {e}"),
        })).unwrap_or_else(|_| "PANIC".into());
        println!("{n} {r} @{}ms", c.elapsed().as_millis());
    }
}
