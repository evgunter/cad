//! The unit's head: the reach's bound from above (the bound from below
//! is no longer public; the probes print NaN for it).
pub(crate) fn lever(
    body: &topo::Body<f64>,
    edge: topo::EdgeKey,
    band: geom_core::Band,
) -> (f64, Option<f64>) {
    let read = topo::edge_wedge_reach(body, edge, band).unwrap();
    (f64::NAN, read.bounds().above(band).map(geom_core::Lever::length))
}

/// **K2 of the confirming read: does any cover miss its own face's
/// vertices by rounding?** Bodies far from the origin and turned off the
/// axes; every edge's bound from above read (which asks each face's cover
/// whether it holds its stored vertices; a plane's definite miss panics).
/// Run at each eps (`CAD_TOLERANCE_EPS`).
#[test]
fn far_bodies_covers_hold_their_vertices_r1() {
    use geom_core::{RigidMotion, UnitVec3, Vec3};
    let tol = geom_core::Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let brick = |dx: f64, dy: f64, dz: f64| {
        topo::test_support::brick::<f64>((0.0, dx), (0.0, dy), (0.0, dz), geom_core::Tol::witness())
    };
    let filleted = {
        let block: topo::Body<f64> = sweep::test_support::block(4.0, 4.0, 2.0, tol);
        let pt = |v| topo::readback::vertex_point(&block, v).unwrap();
        let along_z: Vec<_> = block
            .edges()
            .map(|(k, _)| k)
            .filter(|&k| {
                let (s, e) = block.edge_vertices(k).unwrap();
                (pt(s).z - pt(e).z).abs() > 1.0
            })
            .collect();
        let at_rest = sweep::test_support::at_rest(&block, tol);
        topo::Body::clone(&sweep::blend::fillet_edges(&at_rest, &along_z, 0.3, tol).unwrap().body)
    };
    let bodies: Vec<(&str, topo::Body<f64>)> = vec![
        ("brick", brick(0.3, 0.7, 1.1)),
        ("thin long brick", brick(1e-3, 2e-3, 900.0)),
        ("filleted block", filleted),
        ("dome", sweep::test_support::dome(1.0, tol)),
    ];
    let turn = RigidMotion::rotation(UnitVec3::exact_z(), 0.7)
        .unwrap();
    let tip = RigidMotion::rotation(UnitVec3::exact_x(), 0.4).unwrap();
    for (name, body) in &bodies {
        for turned in [false, true] {
            for exp in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 100, 300] {
                let s = 10f64.powi(exp);
                let mut moved = topo::Body::clone(body);
                if turned {
                    moved = topo::transform_rigid(&moved, &turn).unwrap();
                    moved = topo::transform_rigid(&moved, &tip).unwrap();
                }
                let Ok(moved) = topo::transform_rigid(
                    &moved,
                    &RigidMotion::translation(Vec3::new(s * 1.234_567, s * 0.987_654_3, s * 1.111_111_1)).unwrap(),
                ) else {
                    println!("FAR eps={:e} {name} turned={turned} 1e{exp}: transform refuses", tol.eps());
                    continue;
                };
                let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let ((bounded, edges), log) = geom_core::k_stats::detached(|| {
                        let mut bounded = 0;
                        let mut edges = 0;
                        for (e, _) in moved.edges() {
                            let Some(reach) = topo::edge_wedge_reach(&moved, e, band) else { continue };
                            edges += 1;
                            if reach.bounds().above(band).is_some() {
                                bounded += 1;
                            }
                        }
                        (bounded, edges)
                    });
                    let log = log.recorded();
                    let count = |sign| {
                        log.verdicts
                            .iter()
                            .filter(|v| v.predicate == "cover_holds_point" && v.sign == sign)
                            .count()
                    };
                    format!(
                        "{bounded}/{edges} edges bounded; holds zero={} positive={} negative={} logged-undecided={}",
                        count(geom_core::Sign::Zero),
                        count(geom_core::Sign::Positive),
                        count(geom_core::Sign::Negative),
                        log.escalations.iter().filter(|e| e.predicate() == "cover_holds_point").count()
                    )
                }));
                println!(
                    "FAR eps={:e} {name} turned={turned} 1e{exp}: {}",
                    tol.eps(),
                    read.unwrap_or_else(|_| "PANIC".to_owned())
                );
            }
        }
    }
}

/// **E4, through public doors**: the block with eight edges filleted,
/// moved far from the origin by `transform_rigid`, then validated. Is the
/// far body admitted (the session box), and does `validate_geometric`
/// answer or panic? (Head only by its place; it uses nothing of the unit's.)
#[test]
fn a_far_filleted_block_validates_r1() {
    use geom_core::{RigidMotion, Vec3};
    let tol = geom_core::Tol::witness();
    let block: topo::Body<f64> = sweep::test_support::block(4.0, 4.0, 2.0, tol);
    let pt = |v| topo::readback::vertex_point(&block, v).unwrap();
    let mut along_z = Vec::new();
    for (k, _) in block.edges() {
        let (s, e) = block.edge_vertices(k).unwrap();
        if (pt(s).z - pt(e).z).abs() > 1.0 {
            along_z.push(k);
        }
    }
    let at_rest = sweep::test_support::at_rest(&block, tol);
    let filleted = sweep::blend::fillet_edges(&at_rest, &along_z, 0.3, tol).unwrap();
    for exp in [0, 3, 4, 5, 6, 7, 8, 9] {
        let s = 10f64.powi(exp);
        let moved = topo::transform_rigid(
            &filleted.body,
            &RigidMotion::translation(Vec3::new(s * 1.234_567, s * 0.987_654_3, s * 1.111_111_1)).unwrap(),
        );
        let moved = match moved {
            Ok(m) => m,
            Err(e) => {
                println!("FARBLOCK eps={:e} offset 1e{exp}: transform_rigid refuses: {}", tol.eps(), format!("{e:?}").chars().take(200).collect::<String>());
                continue;
            }
        };
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            topo::validate_geometric(&moved, tol)
                .map_err(|e| format!("{e:?}").chars().take(240).collect::<String>())
        }));
        println!(
            "FARBLOCK eps={:e} offset 1e{exp}: validate_geometric = {}",
            tol.eps(),
            match got {
                Ok(v) => format!("{v:?}"),
                Err(_) => "PANIC".to_owned(),
            }
        );
    }
}
