#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::Tol;
use sweep::test_support::finished;
use topo::{AtRestBody, Body, MergeCoplanarError};

fn ring(seam: f64, tol: Tol) -> AtRestBody<f64> {
    let a = seam.to_radians();
    let f = geom_core::RigidMotion::<f64>::identity();
    let body = sweep::tube_along_arc(f, 1.0, sweep::TubeWindow::Full, 0.3, tol)
        .unwrap()
        .body;
    let _ = a;
    finished("ring", body, tol)
}
fn torus_faces(b: &Body<f64>) -> usize {
    b.faces()
        .filter(|(f, _)| matches!(b.face_surface(*f), Ok(geom::Surface::Torus { .. })))
        .count()
}
#[test]
fn reason_edge_is_live() {
    let tol = Tol::witness();
    let r = ring(0.0, tol);
    let blk = finished(
        "blk",
        sweep::test_support::brick::<f64>((-1.6, -0.5), (-0.45, 0.35), (-0.5, 0.5), tol),
        tol,
    );
    for (n, out) in [
        ("union", topo::union(&r, &blk, tol)),
        ("subtract", topo::subtract(&r, &blk, tol)),
    ] {
        let topo::BooleanResult::Body(bb) = out.unwrap() else { panic!() };
        eprintln!("PROBE {n} torus faces {}", torus_faces(&bb.body));
        for s in &bb.naming.merge_skipped {
            let MergeCoplanarError::PeriodClosure { edge } = s.reason else { panic!() };
            eprintln!(
                "PROBE {n} skip faces {} edge {edge:?} live {}",
                s.faces.len(),
                bb.body.get_edge(edge).is_some()
            );
        }
    }
}
#[test]
fn a_ring_cut_flat() {
    let tol = Tol::witness();
    let r = ring(0.0, tol);
    let blk = finished(
        "blk",
        sweep::test_support::brick::<f64>((-3.0, 0.8), (-3.0, 3.0), (-1.0, 1.0), tol),
        tol,
    );
    let topo::BooleanResult::Body(bb) = topo::subtract(&r, &blk, tol).unwrap() else { panic!() };
    eprintln!(
        "PROBE flat faces {} torus {} edges {} skipped {} absorbed {:?}",
        bb.body.faces().count(),
        torus_faces(&bb.body),
        bb.body.edges().count(),
        bb.naming.merge_skipped.len(),
        bb.naming.merge_groups.iter().map(|g| g.1.len()).collect::<Vec<_>>()
    );
}
