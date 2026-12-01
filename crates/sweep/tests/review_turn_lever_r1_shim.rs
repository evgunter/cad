//! The unit's head: the reach's two bounds.
pub(super) fn lever(
    body: &topo::Body<f64>,
    edge: topo::EdgeKey,
    band: geom_core::Band,
) -> (f64, Option<f64>) {
    let read = topo::edge_wedge_reach(body, edge, band).unwrap();
    let bounds = read.bounds();
    (
        bounds.below().length(),
        bounds.above().map(geom_core::Lever::length),
    )
}

/// **A fold's arm bounds the folded reach from above whatever bounds the
/// faces' extent**, and the door does not use it: a reach with no bound
/// from above, folded with a curvature arm shorter than its bound from
/// below, is at most that arm, yet `above()` reads `None` and a Zero is
/// refused. (Head only: the merge base has no `ReachBounds`.)
#[test]
fn a_folds_arm_does_not_bound_a_reach_with_no_cover() {
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Margin, Tol};
    let band = Band::linear(Tol::witness()).unwrap();
    let small = Tol::witness().eps() / 10.0;
    // The faces run 5 from the edge, nothing bounds them from above; a
    // face's curvature arm is 1, so the folded lever is exactly 1.
    let reach = geom_brep::ReachBounds::below_only(fixture_lever(5.0)).folded(fixture_lever(1.0));
    println!(
        "FOLD below={} above={:?}",
        reach.below().length(),
        reach.above().map(geom_core::Lever::length)
    );
    let zero = geom_brep::decide_at_reach(
        ("dihedral_wedge", "dihedral_wedge_straddle"),
        reach,
        |arm| Margin::levered(small, arm),
        band,
    );
    println!("FOLD a Zero at the folded arm: {zero:?}");
    assert_eq!(reach.below().length(), 1.0);
    assert!(
        reach.above().is_none() && zero.is_err(),
        "REVIEW: the fold's arm is not taken as the bound from above"
    );
}
