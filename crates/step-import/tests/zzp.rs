//! Probe, comes out before review.
#![allow(clippy::all, missing_docs)]
use geom_core::Tol;
#[test]
fn ridge_file() {
    let tol = Tol::witness();
    let e = tol.eps();
    let dir = std::env::var("ZZDIR").unwrap();
    for d in [0.05, 0.2, 0.4, 0.6, 1.0, 2.0, 5.0, 9.0, 20.0] {
        for (w, l) in [(1.0, 100.0), (0.01, 100.0)] {
            let path = format!("{dir}/ridge-{e:e}-{d}-{w}.step");
            let r = std::panic::catch_unwind(|| {
                if std::env::var_os("ZZWRITE").is_some() {
                    let p = [
                        (0.0, 0.0),
                        (2.0 * w, 0.0),
                        (2.0 * w, 1.0),
                        (w, 1.0 + d * e),
                        (0.0, 1.0),
                    ];
                    let b = topo::test_support::finished(
                        "r",
                        topo::test_support::prism::<f64>(&p, l, tol).body,
                        tol,
                    );
                    std::fs::write(
                        &path,
                        step_export::step_string(&b, &step_export::StepOptions::default(), tol)
                            .unwrap(),
                    )
                    .unwrap();
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    return "no file".to_owned();
                };
                match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
                    Ok(step_import::StepImport::Solid { body, .. }) => format!(
                        "OK f={} v={:.9}",
                        body.faces().count(),
                        topo::test_support::volume_at("v", &body, tol, 1e-6).volume
                    ),
                    Ok(_) => "curves".into(),
                    Err(x) => format!("ERR {}", x.render()).chars().take(330).collect(),
                }
            });
            println!(
                "FILE d={d} w={w} | {}",
                r.unwrap_or_else(|_| "PANIC".into())
            );
        }
    }
}
