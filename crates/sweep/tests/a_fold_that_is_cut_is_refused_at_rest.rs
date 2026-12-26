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
        let (t0, t1) = {
            let view = built.body.edge(strut).expect("a strut");
            view.certified().expect("certified").params()
        };
        let t = t0 + (t1 - t0) * at + off;
        let made = built.body.split_edge(strut, t, tol).expect("it cuts");
        cuts.push((made.vertex, [strut, made.new_edge]));
    }
    let body = built.body.clone().into_body();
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

#[test]
fn scratch_gap() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for by in [
        0.0, 0.5, 2.0, 10.0, 50.0, 200.0, 1e3, 1e4, 1e5, 1e6, 4e6, 1e7, 3e7, 1e8,
    ] {
        for sign in [1.0, -1.0] {
            let off = sign * by * zero;
            if off.abs() > 1.0 {
                continue;
            }
            let (findings, _) = cut(45.0, 15.0 / 22.0, off);
            let kinds: Vec<String> = findings
                .iter()
                .map(|f| format!("{f:?}").chars().take(60).collect())
                .collect();
            println!(
                "PG by {by:e} off {off:e}: {} {:?}",
                findings.len(),
                kinds.first()
            );
        }
    }
}
