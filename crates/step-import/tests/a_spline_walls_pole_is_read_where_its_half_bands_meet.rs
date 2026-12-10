//! PROBE (scratch): the dome of `fixtures/spline-pole/dome.step`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

fn fixture(path: &str) -> String {
    let p = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("reading {p}: {e}"))
}

#[test]
fn probe_the_spline_dome() {
    let tol = Tol::witness();
    let imported = import_step(
        &fixture("spline-pole/dome.step"),
        &ImportOptions::default(),
        tol,
    )
    .unwrap_or_else(|e| panic!("the dome imports: {e_at}", e_at = e.render()));
    let StepImport::Solid {
        body,
        normalizations,
        ..
    } = imported
    else {
        panic!("the dome is a solid");
    };
    let b = &*body;
    eprintln!(
        "census {:?} normalizations {:?}",
        (b.faces().count(), b.edges().count(), b.vertices().count()),
        normalizations.iter().map(|n| n.kind).collect::<Vec<_>>()
    );
    for (f, _) in b.faces() {
        eprintln!("face {f:?}: {:?}", b.face_surface(f).map(|s| s.kind()));
    }
    topo::validate_geometric(b, tol).unwrap_or_else(|e| panic!("tier 3: {e:?}"));
    let faces: Vec<_> = b.faces().map(|(k, _)| k).collect();
    let at_rest = topo::finish(topo::Built::of(b.clone()), tol)
        .unwrap_or_else(|e| panic!("the dome finishes: {e:?}"));
    let t = std::time::Instant::now();
    let report = topo::clearance::embedded(
        &at_rest.geometric(),
        faces,
        geom_core::Band::linear(tol).expect("a band"),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    eprintln!("{:?} in {:?}", report, t.elapsed());
    let geometric = at_rest.geometric();
    let walls: Vec<_> = b
        .faces()
        .map(|(k, _)| k)
        .filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Nurbs(_))))
        .collect();
    let window = |f, which| {
        topo::clearance::Side::windows_of(&geometric, vec![f], which).expect("a wall has a window")
    };
    for (i, &x) in walls.iter().enumerate() {
        for &y in &walls[i + 1..] {
            let sweep = topo::clearance::Sweep {
                bound: topo::clearance::ClearanceBound::StrictlyPositive,
                band: geom_core::Band::linear(tol).expect("a band"),
                budgets: topo::clearance::Budgets {
                    max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            };
            let t = std::time::Instant::now();
            let r = sweep.run(
                &window(x, topo::clearance::Which::First),
                &window(y, topo::clearance::Which::Second),
                true,
                |_| Err::<(), _>("no witness confirmed".to_owned()),
            );
            eprintln!(
                "{x:?} v {y:?}: {:?} {:?} in {:?}",
                r.verdict,
                r.receipt,
                t.elapsed()
            );
        }
    }
    panic!("probe");
}
