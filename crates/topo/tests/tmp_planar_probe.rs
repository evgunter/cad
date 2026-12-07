//! MEASUREMENT ONLY: the at-rest gate's ask on the fin crown's unions.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use common::meeting::{apex_pyramid, corners, posed_fin_crown, poses};
use geom_core::{Band, Tol};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{BooleanResult, union};

fn ask(label: &str, body: &topo::AtRestBody<f64>, tol: Tol) {
    let band = Band::linear(tol).unwrap();
    let geometric = body.geometric();
    let b: &topo::Body<f64> = body;
    for (solid, _) in b.solids() {
        let faces = b.faces_of_solid(solid).unwrap_or_default();
        let t0 = std::time::Instant::now();
        let r = embedded(
            &geometric,
            faces.clone(),
            band,
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        let secs = t0.elapsed().as_secs_f64();
        eprintln!(
            "TMP_ASK {label} solid={solid:?} faces={} secs={secs:.2} verdict={:?} receipt={:?}",
            faces.len(),
            r.verdict,
            r.receipt
        );
        if !matches!(r.verdict, Embedding::Embedded) {
            for f in &faces {
                let pts: Vec<_> = b
                    .face(*f)
                    .unwrap()
                    .loops()
                    .map(|(lk, _, _)| lk)
                    .map(|l| {
                        let mut v = Vec::new();
                        if let topo::LoopBoundary::Cycle { first } = b.get_loop(l).unwrap().boundary
                        {
                            let mut h = first;
                            loop {
                                let he = b.get_half_edge(h).unwrap();
                                let q = b.get_point(b.get_vertex(he.start).unwrap().point).unwrap();
                                v.push((he.start, [q.x, q.y, q.z]));
                                h = he.next;
                                if h == first {
                                    break;
                                }
                            }
                        }
                        v
                    })
                    .collect();
                eprintln!("TMP_FACE {label} {f:?} {pts:?}");
            }
        }
    }
}

#[test]
fn tmp_fin_crown_gate() {
    let t = Tol::witness();
    eprintln!("TMP eps={}", t.eps());
    for pose in poses() {
        let crown = posed_fin_crown(&pose, t);
        ask(&format!("{} crown", pose.label), &crown, t);
        for (k, (bearing, rise)) in [(1, (130.0, 0.3)), (2, (130.0, -0.3)), (4, (250.0, -0.3))] {
            let probe = apex_pyramid(&corners(bearing, rise, 0.5), &pose, t);
            for (order, r) in [
                ("x∪y", union(&probe, &crown, t)),
                ("y∪x", union(&crown, &probe, t)),
            ] {
                let Ok(BooleanResult::Body(r)) = r else {
                    eprintln!("TMP {} probe {k} {order} does not build: {r:?}", pose.label);
                    continue;
                };
                ask(&format!("{} probe{k} {order}", pose.label), &r.body, t);
            }
        }
    }
    panic!("TMP: show the output");
}
