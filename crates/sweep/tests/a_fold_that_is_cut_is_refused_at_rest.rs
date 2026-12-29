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
use geom_core::{Point2, Tol};
use sweep::test_support::{loft_body_unparted, rectangle_to_split_circle, stacked_at};
use sweep::{LoftMatch, Lofted};
use topo::construction::Construct;
use topo::{Body, EdgeKey, ValidationError, VertexKey};

/// Which way up a loft stands: as [`rectangle_to_split_circle`] has it, or
/// with its two sections changed over, so that every strut runs the other way
/// past its turn.
const STACKS: [bool; 2] = [false, true];

/// The rectangle and the circle turned `phase` degrees, `over` or not
/// ([`STACKS`]).
fn stack(phase: f64, over: bool) -> (Vec<sweep::Section>, Vec<profile::SketchPlane<f64>>) {
    let (mut sections, places) = rectangle_to_split_circle(phase);
    if over {
        sections.reverse();
    }
    (sections, places)
}

/// The findings of `built` at rest with its `k`th strut cut at `at`'s part of
/// it, and the vertex and the two edges of each cut. `at` is given the body
/// and the strut.
fn cut_at(
    mut built: Lofted<f64, Body<f64>>,
    at: impl Fn(usize, &Body<f64>, EdgeKey) -> f64,
) -> (Vec<ValidationError>, Vec<(VertexKey, [EdgeKey; 2])>) {
    let tol = Tol::witness();
    let struts: Vec<EdgeKey> = built.seam_edges[0]
        .iter()
        .flatten()
        .map(|seam| seam.own().expect("its own edge").first())
        .collect();
    let mut cuts = Vec::new();
    for (k, strut) in struts.into_iter().enumerate() {
        let part = at(k, &built.body, strut);
        let (t0, t1) = curve(&built.body, strut).params();
        let made = built.body.split_edge(strut, t0 + (t1 - t0) * part, tol);
        let made = made.expect("it cuts");
        cuts.push((made.vertex, [strut, made.new_edge]));
    }
    let findings = topo::validate_geometric(&built.body, tol);
    (findings.err().unwrap_or_default(), cuts)
}

fn curve(body: &Body<f64>, edge: EdgeKey) -> &geom_brep::EdgeCurve<f64> {
    let view = body.edge(edge).expect("a strut");
    view.certified().expect("certified")
}

/// [`stack`]'s loft, built with no edge read for a turn and the `k`th strut
/// cut `at(k)` of its length up from the rectangle, or a little `off` that
/// toward the circle, in metres.
fn cut(
    (phase, over): (f64, bool),
    at: impl Fn(usize) -> f64,
    off: f64,
) -> (Vec<ValidationError>, Vec<(VertexKey, [EdgeKey; 2])>) {
    let (sections, places) = stack(phase, over);
    let built = loft_body_unparted::<f64>(&sections, &places, 1, Tol::witness());
    cut_at(built.expect("it builds"), |k, body, strut| {
        let curve = curve(body, strut);
        let (t0, t1) = curve.params();
        let ends = [t0, t1].map(|t| curve.carrier().eval(t));
        let part = at(k) + off / (ends[1] - ends[0]).norm();
        if over { 1.0 - part } else { part }
    })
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
/// walls of these struts fold at 15 / 22 of the way to the circle.
#[test]
fn a_strut_cut_where_its_walls_fold_is_refused_at_rest() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for over in STACKS {
        for off in [0.0, 0.4 * zero, -0.4 * zero] {
            let (findings, cuts) = cut((45.0, over), |_| 15.0 / 22.0, off);
            each_folds(&findings, &cuts, &format!("{over} {off:e}"));
            let words = findings[0].to_string();
            assert!(words.contains("pass through each other"), "{words}");
        }
    }
}

/// Every cut is told a fold, by its vertex and its two edges, and nothing else
/// is found.
fn each_folds(findings: &[ValidationError], cuts: &[(VertexKey, [EdgeKey; 2])], what: &str) {
    let told = turns(findings);
    assert_eq!(told.len(), cuts.len(), "{what}: {findings:?}");
    assert_eq!(told.len(), findings.len(), "{what}: {findings:?}");
    for (vertex, edges, kind) in told {
        assert_eq!(kind, ChangeKind::Fold, "{what}");
        let of = cuts.iter().find(|(v, _)| *v == vertex).expect("a cut");
        let mut named = [edges, of.1];
        named.iter_mut().for_each(|pair| pair.sort_unstable());
        assert_eq!(named[0], named[1], "{what}");
    }
}

/// **So it is where one piece of the reading decides the whole edge past the
/// fold**, whichever way the edge runs. A rectangle under a circle that is
/// small beside it, each strut cut where `changes` finds its fold. Red if the
/// far end of such a piece, which is the edge's other vertex, is taken for
/// this one.
#[test]
fn a_fold_beside_an_edge_read_in_one_piece_is_refused_at_rest() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let rectangle = [(-17.0, -9.0), (17.0, -9.0), (17.0, 9.0), (-17.0, 9.0)]
        .map(|(x, y)| (Point2::new(x, y), 0.0));
    let quarter = core::f64::consts::FRAC_PI_2;
    for radius in [1.0, 0.1, 0.01] {
        for phase in [30.0_f64, 80.0] {
            for over in STACKS {
                let circle = [0.0, 1.0, 2.0, 3.0].map(|k| {
                    let (y, x) = (phase.to_radians() + quarter * k).sin_cos();
                    (Point2::new(radius * x, radius * y), (quarter / 4.0).tan())
                });
                let mut sections = [rectangle, circle]
                    .map(|ring| vec![profile::test_support::bulge_loop(ring.to_vec())]);
                if over {
                    sections.reverse();
                }
                let places = stacked_at(&[0.0, 7.0]);
                let built = loft_body_unparted::<f64>(&sections, &places, 1, tol);
                let what = format!("radius {radius}, {phase} degrees, over {over}");
                let (findings, cuts) = cut_at(built.expect("it builds"), |_, body, strut| {
                    let walk = topo::edge_wedge_walk(body, strut, band).expect("a wedge");
                    let reach = topo::test_support::reach_below(body, strut, band).unwrap();
                    let changes = walk.changes(geom_brep::ReachBounds::exact(reach), band);
                    let changes = changes.expect("rows").expect("read");
                    assert_eq!(changes.len(), 1, "{what}");
                    assert_eq!(changes[0].kind, ChangeKind::Fold, "{what}");
                    let (t0, t1) = curve(body, strut).params();
                    (changes[0].t - t0) / (t1 - t0)
                });
                each_folds(&findings, &cuts, &what);
            }
        }
    }
}

/// **A crease that is cut anywhere, and a turn that is cut where it lies
/// flat, are no finding of a turn.** At -135 degrees no strut turns, and a cut
/// leaves a vertex to join and nothing else; at -30 each turns flat, at the
/// height where the loft cuts it, and cut there by hand the body has no
/// finding.
#[test]
fn a_crease_and_a_flat_turn_cut_by_hand_are_no_fold() {
    for over in STACKS {
        for at in [0.1, 0.5, 0.9] {
            let (findings, cuts) = cut((-135.0, over), |_| at, 0.0);
            let join =
                |f: &ValidationError| matches!(f, ValidationError::JoinableVertexAtRest { .. });
            assert!(findings.iter().all(join), "cut at {at}: {findings:?}");
            assert_eq!(findings.len(), cuts.len(), "cut at {at}");
        }
        let (sections, places) = stack(-30.0, over);
        let tol = Tol::witness();
        let built = sweep::loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 1, tol)
            .expect("it builds");
        let up = |k: usize| {
            let run = built.seam_edges[0][k][0].own().expect("its own");
            let turn = run.turns().next().expect("it turns").vertex;
            let at = built.body.vertex_points().find(|&(key, _)| key == turn);
            let part = at.expect("its own").1.z / 10.0;
            if over { 1.0 - part } else { part }
        };
        assert_eq!(
            cut((-30.0, over), up, 0.0).0,
            [],
            "a flat turn, over {over}"
        );
    }
}

/// **A wall that pinches where it is cut is refused as a pinch.** At 0
/// degrees one wall of each strut has no direction off it at one height: the
/// rectangle's side, 30 or 40 long, runs opposite to the way that the arc
/// starts, whose tangent there is `8 * sqrt 2` long, and the two blend to
/// nothing. The vertices are all that is wrong with the body.
#[test]
fn a_strut_cut_where_a_wall_pinches_is_refused_at_rest() {
    let pinch = |k: usize| {
        let side = if k.is_multiple_of(2) { 30.0 } else { 40.0 };
        side / (side + 8.0 * 2f64.sqrt())
    };
    for over in STACKS {
        let (findings, cuts) = cut((0.0, over), pinch, 0.0);
        let told = turns(&findings);
        assert_eq!(told.len(), cuts.len(), "{findings:?}");
        assert_eq!(findings.len(), told.len(), "nothing else: {findings:?}");
        assert!(told.iter().all(|t| t.2 == ChangeKind::Pinch), "{told:?}");
    }
}

/// **A cut that misses the fold is refused too, however near it**: the edge
/// that holds the fold has a short folded stretch at its end, through which
/// check 4 reads no class. It is said of the edge, by whichever of check 4's
/// two readings tells it, the stations' or the turn's.
#[test]
fn a_strut_cut_beside_its_fold_is_refused_at_rest() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let mut passed = Vec::new();
    for over in STACKS {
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
                let (findings, cuts) = cut((45.0, over), |_| 15.0 / 22.0, off);
                let said = |finding: &&ValidationError| {
                    matches!(
                        finding,
                        ValidationError::EdgeTurnFolds {
                            kind: ChangeKind::Fold,
                            ..
                        } | ValidationError::MixedDihedral { .. }
                    )
                };
                if findings.iter().filter(said).count() < cuts.len() {
                    passed.push((over, off));
                }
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
    for over in STACKS {
        let (findings, cuts) = cut((45.0, over), |_| 15.0 / 22.0 + 3e-2, 0.0);
        for (_, edges) in cuts {
            // The first piece keeps the strut's key, and starts at the first
            // section.
            let holds = edges[usize::from(over)];
            let told = |finding: &ValidationError| {
                matches!(finding, ValidationError::EdgeTurnFolds { edge, kind: ChangeKind::Fold }
                    if *edge == holds)
            };
            assert!(findings.iter().any(told), "{over} {holds:?}: {findings:?}");
        }
    }
}
