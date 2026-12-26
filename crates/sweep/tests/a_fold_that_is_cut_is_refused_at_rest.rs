//! **Tier 3 refuses a body whose corner turns where its faces do not lie
//! flat, once the edge ends there too** (DESIGN `[topology.conventions]`): a
//! vertex between two edges of the same two faces, convex on one side and
//! concave on the other. The loft cuts no fold, so these are cut by hand.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use geom_brep::ChangeKind;
use geom_core::Tol;
use sweep::test_support::{loft_body_unparted, rectangle_to_split_circle};
use topo::construction::Construct;
use topo::{EdgeKey, ValidationError, VertexKey};

/// The struts of the rectangle and the circle turned `phase` degrees, built
/// with no edge read for a turn and each cut `at` of its length, or a little
/// `off` it in metres: the body's findings at rest, and the vertex and the
/// two edges of each cut.
fn cut(phase: f64, at: f64, off: f64) -> (Vec<ValidationError>, Vec<(VertexKey, [EdgeKey; 2])>) {
    let tol = Tol::witness();
    let (sections, places) = rectangle_to_split_circle(phase);
    let mut built = loft_body_unparted::<f64>(&sections, &places, 1, tol).expect("it builds");
    let struts: Vec<EdgeKey> = built.seam_edges[0]
        .iter()
        .flatten()
        .map(|seam| seam.own().expect("its own edge").first())
        .collect();
    let mut cuts = Vec::new();
    for strut in struts {
        let (t0, t1, long) = {
            let view = built.body.edge(strut).expect("a strut");
            let curve = view.certified().expect("certified");
            let (t0, t1) = curve.params();
            let ends = [t0, t1].map(|t| curve.carrier().eval(t));
            (t0, t1, (ends[1] - ends[0]).norm())
        };
        let t = t0 + (t1 - t0) * (at + off / long);
        let made = built.body.split_edge(strut, t, tol).expect("it cuts");
        cuts.push((made.vertex, [strut, made.new_edge]));
    }
    let body = built.body;
    (
        topo::validate_geometric(&body, tol)
            .err()
            .unwrap_or_default(),
        cuts,
    )
}

/// The findings of a turn at a vertex.
fn turns(findings: &[ValidationError]) -> Vec<(VertexKey, [EdgeKey; 2], ChangeKind)> {
    let read = |finding: &ValidationError| match finding {
        ValidationError::TurnFolds {
            vertex,
            edges,
            kind,
        } => Some((*vertex, *edges, *kind)),
        ValidationError::TurnUndecidedAtRest { .. } => panic!("{finding:?}"),
        _ => None,
    };
    findings.iter().filter_map(read).collect()
}

/// **A fold that is cut is refused, and names the vertex and both edges**:
/// cut where the walls fold, and less than a band to either side of it. The
/// walls of these struts fold at 15 / 22 of the way up.
#[test]
fn a_strut_cut_where_its_walls_fold_is_refused_at_rest() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for off in [0.0, 0.4 * zero, -0.4 * zero] {
        let (findings, cuts) = cut(45.0, 15.0 / 22.0, off);
        let told = turns(&findings);
        assert!(!told.is_empty(), "{off:e}: {findings:?}");
        for (vertex, edges, kind) in told {
            assert_eq!(kind, ChangeKind::Fold);
            let of = cuts.iter().find(|(v, _)| *v == vertex).expect("a cut");
            let mut named = [edges, of.1];
            named.iter_mut().for_each(|pair| pair.sort_unstable());
            assert_eq!(named[0], named[1]);
        }
        let words = findings[0].to_string();
        assert!(words.contains("pass through each other"), "{words}");
    }
}

/// **A crease that is cut anywhere, and a turn that is cut where it lies
/// flat, are no finding of a turn.** At -135 degrees no strut turns; at -30
/// each turns flat, at the height where the loft cuts it.
#[test]
fn a_crease_and_a_flat_turn_cut_by_hand_are_no_fold() {
    for at in [0.1, 0.5, 0.9] {
        let (findings, _) = cut(-135.0, at, 0.0);
        assert_eq!(turns(&findings), [], "a crease cut at {at}");
    }
    let (sections, places) = rectangle_to_split_circle(-30.0);
    let tol = Tol::witness();
    let built = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 1, tol)
        .expect("it builds");
    let run = built.seam_edges[0][0][0].own().expect("its own");
    let turn = run.turns().next().expect("it turns").vertex;
    let at = built.body.vertex_points().find(|&(key, _)| key == turn);
    let (findings, _) = cut(-30.0, at.expect("its own").1.z / 10.0, 0.0);
    assert_eq!(turns(&findings), [], "a flat turn: {findings:?}");
}

/// **A wall that pinches where it is cut is refused as a pinch.** At 0
/// degrees one wall of each strut has no direction off it at one height, where
/// the way that the rectangle's side runs and the way that the arc starts blend
/// to nothing.
#[test]
fn a_strut_cut_where_a_wall_pinches_is_refused_at_rest() {
    let (findings, _) = cut(0.0, 0.726_151_224_132_716_7, 0.0);
    let told = turns(&findings);
    assert!(!told.is_empty(), "{findings:?}");
    assert!(told.iter().all(|t| t.2 == ChangeKind::Pinch), "{told:?}");
}

/// **A cut that misses the fold is refused too, however near it**: the edge
/// that holds the fold has a short folded stretch at its end, through which
/// check 4 reads no class. It is said of the edge, by whichever of check 4's
/// two readings tells it, the stations' or the turn's.
#[test]
fn a_strut_cut_beside_its_fold_is_refused_at_rest() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let mut passed = Vec::new();
    for by in [
        2.0 * zero,
        10.0 * zero,
        1e3 * zero,
        1e-4,
        1e-3,
        1e-2,
        0.1,
        0.5,
    ] {
        for off in [by, -by] {
            let (findings, _) = cut(45.0, 15.0 / 22.0, off);
            let said = |finding: &ValidationError| {
                matches!(
                    finding,
                    ValidationError::EdgeTurnFolds {
                        kind: ChangeKind::Fold,
                        ..
                    } | ValidationError::MixedDihedral { .. }
                )
            };
            if !findings.iter().any(said) {
                passed.push(off);
            }
        }
    }
    assert!(
        passed.is_empty(),
        "passed when cut off the fold by {passed:?}"
    );
}

/// **A longer folded stretch can slip past check 4's class as a shorter one
/// does.** Cut 3% of the strut past its fold, the edge that holds the fold has
/// no class, though 0.1% and 1% past it check 4 finds the turn itself: which
/// of them it meets turns on where the reading's pieces fall. The turn inside
/// the edge is what refuses it.
#[test]
fn a_strut_cut_well_past_its_fold_is_refused_for_the_turn_inside_it() {
    let (findings, cuts) = cut(45.0, 15.0 / 22.0 + 3e-2, 0.0);
    for (_, [holds, _]) in cuts {
        let told = |finding: &ValidationError| {
            matches!(finding, ValidationError::EdgeTurnFolds { edge, kind: ChangeKind::Fold }
                if *edge == holds)
        };
        assert!(findings.iter().any(told), "{holds:?}: {findings:?}");
    }
}
