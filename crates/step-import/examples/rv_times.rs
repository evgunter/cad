//! Review probe: import each file named on stdin, time and what came back.
#![allow(clippy::all, clippy::pedantic, warnings)]
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};
fn main() {
    let tol = Tol::witness();
    let reps: usize = std::env::var("RV_REPS").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    for f in std::io::stdin().lines().map(|l| l.unwrap()) {
        let Ok(text) = std::fs::read_to_string(&f) else { println!("FILE {f} unreadable"); continue };
        let mut best = f64::INFINITY; let mut said = String::new();
        for _ in 0..reps {
            let t = std::time::Instant::now();
            let got = std::panic::catch_unwind(|| import_step(&text, &ImportOptions::default(), tol));
            best = best.min(t.elapsed().as_secs_f64());
            said = match got {
                Ok(Ok(StepImport::Solid { body, .. })) => {
                    let mut kinds = std::collections::BTreeMap::new();
                    for (k, _) in body.faces() { let s = body.face_surface(k).unwrap(); let d = format!("{s:?}"); *kinds.entry(d.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string()).or_insert(0) += 1; }
                    format!("solid {} faces {} edges {} vertices {} {kinds:?}", body.solids().count(), body.faces().count(), body.edges().count(), body.vertices().count()) }
                Ok(Ok(_)) => "other".into(),
                Ok(Err(e)) => format!("refused {}", e.render().replace('\n', " ").chars().take(180).collect::<String>()),
                Err(_) => "panic".into(),
            };
        }
        println!("FILE {} {best:.4} | {said}", f.rsplit('/').next().unwrap());
    }
}
