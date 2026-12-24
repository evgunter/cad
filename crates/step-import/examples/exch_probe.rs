//! PR 10536 review: import each file at each forced uncertainty and print
//! the verdict, the volume, the time and the largest carrier moves.
//! Usage: `exch_probe <file> <file|metres> …`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use geom_core::Tol;
use step_import::{ImportOptions, NormalizationKind, StepImport, import_step};
fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("a path");
    let text = std::fs::read_to_string(&path).unwrap();
    let watched = [7362u64, 7364, 9254, 9256];
    for eps in args {
        let options = ImportOptions {
            eps_in: eps.parse().ok(),
        };
        let at = std::time::Instant::now();
        let got = import_step(&text, &options, Tol::witness());
        let took = at.elapsed().as_secs_f64();
        match got {
            Err(e) => println!("{path} @ {eps}: {took:.2}s REFUSED {}", e),
            Ok(StepImport::Wireframe { .. }) => println!("{path} @ {eps}: wireframe"),
            Ok(StepImport::Solid {
                body,
                normalizations,
                eps_in,
                ..
            }) => {
                let vol = topo::test_support::pinned_volume(
                    &path,
                    &topo::test_support::finished(&path, body.into_body(), Tol::witness()),
                    Tol::witness(),
                );
                println!(
                    "{path} @ {eps}: {took:.2}s SOLID eps_in {eps_in:e} {:?}",
                    vol
                );
                let mut moves: Vec<(u64, f64)> = normalizations
                    .iter()
                    .filter_map(|n| match n.kind {
                        NormalizationKind::CarrierBuilt { moved_by } => Some((n.face, moved_by)),
                        _ => None,
                    })
                    .collect();
                moves.sort_by(|a, b| b.1.total_cmp(&a.1));
                println!(
                    "  {} carriers built, largest {:?}",
                    moves.len(),
                    &moves[..moves.len().min(8)]
                );
                println!(
                    "  watched {:?}",
                    moves
                        .iter()
                        .filter(|m| watched.contains(&m.0))
                        .collect::<Vec<_>>()
                );
            }
        }
    }
}
