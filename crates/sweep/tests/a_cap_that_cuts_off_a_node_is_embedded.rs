//! **Two walls whose node a cap cut off**: two unit rods square to each
//! other, one capped `δ` past the other's axis. Their section's two arcs
//! would cross at a node `δ` beyond the cap, so the walls share both arcs, no
//! vertex between them, and stand `(δ² − t²)/2` apart along the cut, `t` from
//! its middle.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::germ_pair::{repose, spin};
use geom::Surface;
use geom_core::{Band, Tol, Vec3};
use sweep::test_support::finished;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

fn rod(z0: f64, z1: f64) -> Body<f64> {
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let b = extrude(&p, Extrusion::straight(z1 - z0, ExtrudeSide::Along), tol)
        .unwrap()
        .body;
    spin(&b, Vec3::new(0.0, 0.0, 1.0), 0.4)
}

/// The pairs of cylinder faces of `body` that share two edges or more, and how
/// many.
fn walls_sharing_two(body: &AtRestBody<f64>) -> Vec<(FaceKey, FaceKey, usize)> {
    let mut shared = std::collections::BTreeMap::<_, usize>::new();
    for (e, _) in body.edges() {
        let [a, b] = topo::edge_faces(body, e);
        *shared.entry((a.min(b), a.max(b))).or_default() += 1;
    }
    let round = |f: FaceKey| {
        let s = body.get_surface(body.get_face(f).unwrap().surface).unwrap();
        matches!(s, Surface::Cylinder { .. })
    };
    shared
        .into_iter()
        .filter(|&((a, b), _)| a != b && round(a) && round(b))
        .map(|((a, b), n)| (a, b, n))
        .collect()
}

#[test]
fn explore() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let ds = [1.1, 1.3]
        .map(|c: f64| (2.0 * c * band.escalate()).sqrt())
        .into_iter()
        .chain([1e-4]);
    let most: usize = std::env::var("MOST").map_or(4096, |s| s.parse().unwrap());
    for d in ds {
        for (what, a, b) in [
            ("A", rod(d, 2.0), across(&rod(-2.0, 2.0))),
            ("B", rod(-2.0, 2.0), across(&rod(d, 2.0))),
        ] {
            for (pose, a, b) in [
                ("direct", a.clone(), b.clone()),
                ("reposed", repose(&a), repose(&b)),
            ] {
                let (a, b) = (finished("A", a, tol), finished("B", b, tol));
                for (order, x, y) in [("AB", &a, &b), ("BA", &b, &a)] {
                    for (op, r) in [
                        ("union", topo::union(x, y, tol)),
                        ("inter", topo::intersect(x, y, tol)),
                        ("minus", topo::subtract(x, y, tol)),
                    ] {
                        let name = format!("{d:.2e} {what} {pose} {order} {op}");
                        if !std::env::var("ONLY")
                            .map_or(true, |only| only.split(',').any(|o| name.contains(o)))
                        {
                            continue;
                        }
                        let Ok(BooleanResult::Body(out)) = r else {
                            println!("ROW {d:e} {what} {pose} {order} {op} no body");
                            continue;
                        };
                        if std::env::var("WHOLE").is_ok() {
                            let t = std::time::Instant::now();
                            let r = embedded(
                                &out.body.geometric(),
                                out.body.faces().map(|(f, _)| f).collect(),
                                band,
                                Budgets {
                                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                                    max_cell_pairs: most,
                                },
                            );
                            println!(
                                "WHOLE {d:e} {what} {pose} {order} {op}: {:?} splits {} {:.2}s",
                                r.verdict,
                                r.receipt.splits,
                                t.elapsed().as_secs_f64()
                            );
                            continue;
                        }
                        for (f, g, n) in walls_sharing_two(&out.body) {
                            let t = std::time::Instant::now();
                            let r = embedded(
                                &out.body.geometric(),
                                vec![f, g],
                                band,
                                Budgets {
                                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                                    max_cell_pairs: most,
                                },
                            );
                            println!(
                                "ROW {d:e} {what} {pose} {order} {op} {f:?}/{g:?} sharing {n}: {:?} splits {} cand {} {:.2}s",
                                r.verdict,
                                r.receipt.splits,
                                r.receipt.candidates,
                                t.elapsed().as_secs_f64()
                            );
                        }
                    }
                }
            }
        }
    }
}
