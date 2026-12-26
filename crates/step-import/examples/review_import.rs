//! Review probe, not for merge: STEP files read at another tolerance, each
//! sphere face's `same_sense` turned, under this branch (0) and main (1).
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use step_import::{ImportOptions, import_step};
fn main() {
    let tol = geom_core::Tol::witness();
    let go = |text: &str| -> String {
        [0u32, 1]
            .map(|m| {
                topo::REVIEW_MODE.store(m, std::sync::atomic::Ordering::Relaxed);
                match std::panic::catch_unwind(|| import_step(text, &ImportOptions::default(), tol)) {
                    Ok(Ok(_)) => "PASSES".to_string(),
                    Ok(Err(e)) => format!("{e}").chars().take(260).collect(),
                    Err(_) => "PANIC".into(),
                }
            })
            .join("\n      | main: ")
    };
    for path in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&path).unwrap();
        let name = path.rsplit('/').next().unwrap();
        println!("{name} eps {:e}\n   built: {}", tol.eps(), go(&text));
        let spheres: Vec<String> = text
            .lines()
            .filter(|l| l.contains("SPHERICAL_SURFACE"))
            .map(|l| l.split('=').next().unwrap().trim().to_string())
            .collect();
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            if !l.contains("ADVANCED_FACE") || !spheres.iter().any(|s| l.contains(&format!(",{s},")) || l.contains(&format!(", {s},"))) {
                continue;
            }
            let turned = if l.contains(".T.);") { l.replace(".T.);", ".F.);") } else { l.replace(".F.);", ".T.);") };
            assert_ne!(turned, *l);
            let mut all = lines.clone();
            all[i] = &turned;
            println!("   turned: {}", go(&all.join("\n")));
        }
    }
}
