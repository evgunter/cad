//! Reviewer probe (PR 9647): the sphere-against-torus ring asked the
//! embedding question, its verdict and split count printed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Tol, Vec3};
use topo::FaceKey;
use topo::clearance::Budgets;

#[test]
fn lap_review_the_ring_asked_the_embedding_question() {
    let tol = Tol::witness();
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let ball0 = crate::germ_sphere_torus_placements::probe_placed_ball(origin);
    let ring = crate::germ_sphere_torus_placements::probe_placed_donut(
        Vec3::unit_x(),
        0.7,
        Vec3::new(0.1, 0.35, 0.2),
    );
    let r = topo::union(&ball0, &ring, tol).expect("the ring union builds");
    let built = r.body().expect("a body");
    let body = &built.body;
    let band = geom_core::Band::linear(tol).unwrap();
    let of = topo::geometric(body, tol).unwrap_or_else(|f| panic!("tier 3: {f:?}"));
    let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    let start = std::time::Instant::now();
    let report = topo::clearance::embedded(
        &of,
        faces,
        band,
        Budgets {
            max_cell_pairs: 1 << 16,
            ..Budgets::MIN_SEPARATION
        },
    );
    eprintln!(
        "LAPREVIEW ring verdict={:?} receipt={:?} secs={:.1}",
        report.verdict,
        report.receipt,
        start.elapsed().as_secs_f64()
    );
}

#[test]
fn lap_review_the_three_stuck_unions_asked_the_embedding_question() {
    let tol = Tol::witness();
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let ball0 = crate::germ_sphere_torus_placements::probe_placed_ball(origin);
    let donut0 = crate::germ_sphere_torus_placements::probe_placed_donut(Vec3::unit_x(), 0.0, origin);
    let about = crate::germ_sphere_torus_placements::probe_placed_donut(
        Vec3::new(1.0, 1.0, 0.0),
        0.9,
        Vec3::new(0.05, 0.1, 0.02),
    );
    let moved = crate::germ_sphere_torus_placements::probe_moved_ball();
    for (what, x, y) in [
        ("spline edge (donut u moved ball)", &donut0, &moved),
        ("ball u donut about (1,1,0)", &ball0, &about),
        ("donut u ball", &about, &ball0),
    ] {
        let r = topo::union(x, y, tol).expect("builds");
        let built = r.body().expect("a body");
        let body = &built.body;
        let band = geom_core::Band::linear(tol).unwrap();
        let of = topo::geometric(body, tol).unwrap_or_else(|f| panic!("tier 3: {f:?}"));
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let start = std::time::Instant::now();
        let report = topo::clearance::embedded(
            &of,
            faces,
            band,
            Budgets {
                max_cell_pairs: 1 << 16,
                ..Budgets::MIN_SEPARATION
            },
        );
        eprintln!(
            "LAPREVIEW3 {what}: verdict={:?} splits={} secs={:.1}",
            report.verdict,
            report.receipt.splits,
            start.elapsed().as_secs_f64()
        );
    }
}
