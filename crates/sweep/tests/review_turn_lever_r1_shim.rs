//! The unit's head: the reach's two bounds.
pub(crate) fn lever(
    body: &topo::Body<f64>,
    edge: topo::EdgeKey,
    band: geom_core::Band,
) -> (f64, Option<f64>) {
    let read = topo::edge_wedge_reach(body, edge, band).unwrap();
    (
        read.below().length(),
        read.bounds().above(band).map(geom_core::Lever::length),
    )
}

/// **A fold's arm bounds a reach no cover bounds** (T2, the first
/// review's M4 re-run): a reach with no bound from above, folded with a
/// curvature arm, is at most that arm. (Head only.)
#[test]
fn a_folds_arm_bounds_a_reach_with_no_cover_r1() {
    use geom_brep::{Acts, Levered, ReachBounds, ReachRows};
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Sign, Tol};
    let band = Band::linear(Tol::witness()).unwrap();
    let small = Tol::witness().eps() / 10.0;
    let rows = |acts| ReachRows {
        name: "dihedral_wedge",
        straddle: "dihedral_wedge_straddle",
        acts,
    };
    // Points reach 5, no cover; the arm is 1 (it binds), then 50 (it does not).
    for (arm, want) in [(1.0, Some(1.0)), (50.0, Some(50.0))] {
        let reach = ReachBounds::below_only(fixture_lever(5.0)).folded(fixture_lever(arm));
        let above = reach.above(band).map(geom_core::Lever::length);
        println!("FOLD arm={arm} above={above:?}");
        assert_eq!(above, want);
        let zero = geom_brep::decide_at_reach(rows(Acts::EverySign), Levered::first(small), reach, band);
        println!("FOLD   a Zero: {zero:?}");
    }
    // E1 at the door: Zero below, Positive above; then Zero below, Negative above.
    struct Far;
    impl geom_brep::ReadAbove<f64> for Far {
        fn above(&self) -> Option<geom_core::Lever<f64>> {
            Some(fixture_lever(1e3))
        }
    }
    let reach = ReachBounds::lazy(fixture_lever(1.0), &Far);
    for (x, acts, served) in [
        (small, Acts::EverySign, false),
        (small, Acts::ZeroAs(Sign::Positive), true),
        (-small, Acts::ZeroAs(Sign::Positive), false),
        (-small, Acts::ZeroAs(Sign::Negative), true),
    ] {
        let got = geom_brep::decide_at_reach(rows(acts), Levered::first(x), reach, band);
        println!("ACTS x={x:e} {acts:?}: {:?}", got.as_ref().map(|d| d.sign).map_err(|e| e.predicate));
        assert_eq!(got.is_ok(), served);
    }
}

/// **E4: can a plane face's cover miss its own vertex by rounding?** A
/// brick far from the origin, every edge's bound from above read (which
/// reads both plane faces' covers and asks whether each holds its stored
/// vertices). A miss panics on head. Run at each ε
/// (`CAD_TOLERANCE_EPS`). (Head only.)
#[test]
fn a_far_bricks_plane_covers_hold_their_vertices_r1() {
    let tol = geom_core::Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    for exp in [0, 2, 3, 4, 5, 6, 7, 8] {
        let s = 10f64.powi(exp);
        // An odd offset and odd sides, so no coordinate is a round number.
        let (x, y, z) = (s * 1.234_567, s * 0.987_654_3, s * 1.111_111_1);
        let built = std::panic::catch_unwind(|| {
            topo::test_support::brick::<f64>((x, x + 0.3), (y, y + 0.7), (z, z + 1.1), geom_core::Tol::witness())
        });
        let Ok(body) = built else {
            println!("FAR offset 1e{exp}: the brick does not build");
            continue;
        };
        let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let ((), log) = geom_core::k_stats::detached(|| {
                for (e, _) in body.edges() {
                    let reach = topo::edge_wedge_reach(&body, e, band).unwrap();
                    let _ = reach.bounds().above(band);
                }
            });
            let log = log.recorded();
            let count = |sign| {
                log.verdicts
                    .iter()
                    .filter(|v| v.predicate == "cover_holds_point" && v.sign == sign)
                    .count()
            };
            (
                count(geom_core::Sign::Zero),
                count(geom_core::Sign::Positive),
                log.escalations.iter().filter(|e| e.predicate() == "cover_holds_point").count(),
            )
        }));
        println!("FAR eps={:e} offset 1e{exp}: cover_holds_point (zero, positive, undecided) = {read:?}", tol.eps());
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
