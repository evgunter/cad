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
use geom_core::{Point2, Point3, Tol, Vec3};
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
            assert!(words.contains("fold back on each other"), "{words}");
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

/// The two parts of a strut of [`rectangles`] where its corner turns.
type Turns = [f64; 2];

/// A 40 by 30 rectangle under one `w` by `h`, turned to face the other way
/// but for `back` radians, built with no edge read for a turn, its struts, and
/// the two parts of each strut where its corner turns. The sides blend as the
/// vectors that they are, `40u + w s e` and `30u + h s e` for a turn `e` and
/// `u = 1 - s`, and a corner turns where the two stand square to each other.
/// At each turn two of the four struts have their walls laid flat, and the
/// two between them have theirs folded.
fn rectangles([w, h]: [f64; 2], back: f64) -> (Body<f64>, Vec<EdgeKey>, Turns) {
    use profile::RawLoop;
    let ring = |w: f64, h: f64, turn: f64| {
        let (sin, cos) = turn.sin_cos();
        let corners = [(-w, -h), (w, -h), (w, h), (-w, h)];
        let corners =
            corners.map(|(x, y)| Point2::new((x * cos - y * sin) / 2.0, (x * sin + y * cos) / 2.0));
        vec![profile::ProfileLoop::polygon(corners)]
    };
    let sections = [
        ring(40.0, 30.0, 0.0),
        ring(w, h, core::f64::consts::PI - back),
    ];
    let built = loft_body_unparted::<f64>(&sections, &stacked_at(&[0.0, 10.0]), 1, Tol::witness());
    let built = built.expect("it builds");
    let struts = built.seam_edges[0].iter().flatten();
    let struts = struts.map(|seam| seam.own().expect("its own edge").first());
    let struts = struts.collect();
    // `1200 u^2 - (40 h + 30 w) cos(back) u s + w h s^2 = 0`, for `u / s`.
    let mean = (40.0 * h + 30.0 * w) * back.cos();
    let apart = (mean * mean - 4800.0 * w * h).sqrt();
    let turns = [1.0, -1.0].map(|side| 1.0 / (1.0 + (mean + side * apart) / 2400.0));
    (built.body, struts, turns)
}

/// `strut` cut at each of `parts` of it, in order, and the vertices.
fn cut_strut(body: &mut Body<f64>, strut: EdgeKey, parts: &[f64]) -> Vec<VertexKey> {
    let (t0, t1) = curve(body, strut).params();
    let mut last = strut;
    let cuts = parts.iter().map(|part| {
        let made = body.split_edge(last, t0 + (t1 - t0) * part, Tol::witness());
        let made = made.expect("it cuts");
        last = made.new_edge;
        made.vertex
    });
    cuts.collect()
}

/// What tier 3 finds of `body`.
fn at_rest(body: &Body<f64>) -> Vec<ValidationError> {
    let read = topo::validate_geometric(body, Tol::witness());
    read.err().unwrap_or_default()
}

/// **On one body, each fold that is cut is refused and each flat turn
/// stands**: two struts of [`rectangles`] fold where the other two lie flat.
#[test]
fn a_fold_is_refused_and_the_flat_turn_beside_it_stands() {
    let (mut body, struts, turns_at) = rectangles([8.0, 20.0], 20_f64.to_radians());
    let cuts: Vec<_> = struts
        .iter()
        .map(|&strut| cut_strut(&mut body, strut, &turns_at))
        .collect();
    let findings = at_rest(&body);
    let told = turns(&findings);
    assert_eq!(told.len(), findings.len(), "{findings:?}");
    assert!(told.iter().all(|t| t.2 == ChangeKind::Fold), "{told:?}");
    let mut named: Vec<_> = told.iter().map(|t| t.0).collect();
    named.sort_unstable();
    let mut folds = [cuts[1].clone(), cuts[3].clone()].concat();
    folds.sort_unstable();
    assert_eq!(named, folds, "{findings:?}");
}

/// **A vertex is asked where nothing else is wrong**: beside a strut that is
/// left whole, whose fold check 4 refuses, a fold that is cut is not told,
/// though it is there to tell. Nor is it told where either of its faces has no
/// normal at the vertex, as at an apex.
#[test]
fn a_cut_fold_is_not_told_beside_another_finding() {
    let (mut body, struts, turns_at) = rectangles([8.0, 20.0], 20_f64.to_radians());
    let cuts = cut_strut(&mut body, struts[1], &turns_at);
    let findings = at_rest(&body);
    let mixed = |f: &ValidationError| matches!(f, ValidationError::MixedDihedral { .. });
    assert!(
        !findings.is_empty() && findings.iter().all(mixed),
        "{findings:?}"
    );
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let alone = |singular: &[_]| topo::test_support::turned_vertices(&body, singular, band).len();
    assert_eq!(alone(&[]), cuts.len());
    let sides = topo::readback::edge_sides(&body, struts[1]).expect("two walls");
    for wall in [sides.plus.face, sides.minus.face] {
        assert_eq!(alone(&[(wall, cuts[0])]), cuts.len() - 1, "{wall:?}");
    }
}

/// **An edge with no class is read at the end that the vertex is on**: a strut
/// that folds twice, cut at one fold and a little past the other, so that the
/// piece between them turns one way beside the one cut and the other way beside
/// the other. Only the vertex at a fold is told. Tier 3 whole refuses that
/// piece for the fold inside it, so the vertices are asked alone. Red if the
/// piece's other end is read: then the vertex at no fold is told.
#[test]
fn a_piece_that_turns_inside_is_read_at_the_vertex_it_is_asked_at() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    for at_first in [true, false] {
        let (mut body, struts, mut parts) = rectangles([8.0, 20.0], 20_f64.to_radians());
        parts.sort_by(f64::total_cmp);
        if at_first {
            parts[1] += 1e-5;
        } else {
            parts[0] -= 1e-5;
        }
        let cuts = cut_strut(&mut body, struts[1], &parts);
        let findings = topo::test_support::turned_vertices(&body, &[], band);
        let told: Vec<_> = turns(&findings).iter().map(|t| (t.0, t.2)).collect();
        let fold = cuts[usize::from(!at_first)];
        assert_eq!(told, [(fold, ChangeKind::Fold)], "{at_first}: {findings:?}");
    }
}

/// **A turn that is not told refuses as undecided**: near enough to a pinch
/// that a wall is some 3 ε wide at the turn, neither a fold nor a flat turn is
/// decided, and nearer yet each is a pinch. The vertices are all that is wrong
/// with the body.
#[test]
fn a_turn_near_a_pinch_is_undecided_at_rest() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for (wide, pinches) in [(3.0, false), (0.1, true)] {
        // The first side is 8 s wide where it is least, 5 / 6 of the way up.
        let back = wide * zero / (8.0 * 5.0 / 6.0);
        let (mut body, struts, turns_at) = rectangles([8.0, 20.0], back);
        for strut in struts {
            cut_strut(&mut body, strut, &turns_at);
        }
        let findings = at_rest(&body);
        assert_eq!(findings.len(), 8, "{findings:?}");
        let as_it_should = |f: &ValidationError| match f {
            ValidationError::TurnUndecidedAtRest { .. } => !pinches,
            ValidationError::TurnFolds { kind, .. } => pinches && *kind == ChangeKind::Pinch,
            _ => false,
        };
        assert!(findings.iter().all(as_it_should), "{findings:?}");
    }
}

/// The findings of [`rectangles`] with every strut cut `by` of itself short of
/// its first turn and past its second, so that the piece between them holds
/// both, each in a stretch by its end that check 4 reads no class through; and
/// the pieces, strut by strut.
fn held_between(top: [f64; 2], back: f64, by: f64) -> (Vec<ValidationError>, Vec<EdgeKey>) {
    let (mut body, struts, mut at) = rectangles(top, back);
    at.sort_by(f64::total_cmp);
    let pieces = struts.iter().map(|&strut| {
        let cuts = cut_strut(&mut body, strut, &[at[0] - by, at[1] + by]);
        let ends = |e: EdgeKey| body.edge_vertices(e).expect("two ends");
        let between = body.edges().map(|(e, _)| e).find(|&e| {
            let (a, b) = ends(e);
            cuts == [a, b] || cuts == [b, a]
        });
        between.expect("the piece between the cuts")
    });
    let pieces = pieces.collect();
    (at_rest(&body), pieces)
}

/// The two pieces of the struts that fold are refused, each once, for a fold
/// inside it, and nothing else is found.
fn folds_inside(top: [f64; 2], back: f64, by: f64) {
    let (findings, pieces) = held_between(top, back, by);
    let mut told: Vec<EdgeKey> = findings
        .iter()
        .map(|finding| match finding {
            ValidationError::EdgeTurnFolds {
                edge,
                kind: ChangeKind::Fold,
            } => *edge,
            _ => panic!("{by:e}: {findings:?}"),
        })
        .collect();
    told.sort_unstable();
    let mut folds = [pieces[1], pieces[3]];
    folds.sort_unstable();
    assert_eq!(told, folds, "{by:e}: {findings:?}");
}

/// **An edge that has no class is refused for a fold inside it and stands
/// with a flat turn there.** Red if the flat turns of the two struts beside
/// the folds are reported.
#[test]
fn a_flat_turn_inside_an_edge_with_no_class_stands() {
    folds_inside([8.0, 20.0], 20_f64.to_radians(), 1e-5);
}

/// **A fold inside an edge is told whatever another turn of the edge leaves
/// undecided.** Of the two turns between these cuts one is within a few ε of
/// a pinch, and the other, whose side is 24 times as wide there, is folded.
/// Red if the undecided one speaks for the edge.
#[test]
fn a_fold_is_told_beside_an_undecided_turn_of_its_edge() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let back = 3.0 * zero / 0.494;
    for by in [zero, 1e-5] {
        folds_inside([0.5, 20.0], back, by);
    }
}

/// **So it is where one of the walls is stored as a cylinder.** The wall over
/// the arc at `(5, 0)` is a cylinder about the axis, and the one beside it
/// leaves the strut there on one side of that cylinder at the bottom and on
/// the other at the top, folded against it halfway. Told alike with the arc's
/// wall on its net, which the loft builds, and moved to the cylinder it is;
/// the body moved so has other findings, so the vertices alone are asked.
#[test]
fn a_fold_cut_beside_a_round_wall_is_refused_as_beside_its_net() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let arc = (core::f64::consts::FRAC_PI_2 / 4.0).tan();
    let section = |rest: [(f64, f64); 6]| {
        let straight = rest.map(|(x, y)| (Point2::new(x, y), 0.0));
        let ring = [vec![(Point2::new(5.0, 0.0), arc)], straight.to_vec()].concat();
        vec![profile::test_support::bulge_loop(ring)]
    };
    let sections = [
        section([
            (0., 5.),
            (0., 4.5),
            (1., 4.2),
            (2., 3.7),
            (3., 3.),
            (4., 1.73),
        ]),
        section([
            (0., 5.),
            (-10., 5.),
            (-10., -10.),
            (15., -10.),
            (15., 5.),
            (6., 1.73),
        ]),
    ];
    let built = loft_body_unparted::<f64>(&sections, &stacked_at(&[0.0, 10.0]), 1, tol);
    let mut body = built.expect("it builds").body;
    let stands = |edge: EdgeKey| {
        let (t0, t1) = curve(&body, edge).params();
        let ends = [t0, t1].map(|t| curve(&body, edge).carrier().eval(t));
        (ends.iter()).all(|p| (p.x - 5.0).abs() < 1e-9 && p.y.abs() < 1e-9)
    };
    let strut = body
        .edges()
        .map(|(edge, _)| edge)
        .find(|&edge| stands(edge));
    let strut = strut.expect("the strut at the arc's start");
    let (t0, t1) = curve(&body, strut).params();
    let made = body
        .split_edge(strut, 0.5 * (t0 + t1), tol)
        .expect("it cuts");
    let sides = topo::readback::edge_sides(&body, strut).unwrap();
    let on_the_arc = |surface| {
        let chart = body.get_surface(surface).unwrap().spline_chart();
        let (along, across) = chart.expect("a net").control_counts();
        along.max(across) == 3
    };
    let wall = [sides.plus.surface, sides.minus.surface]
        .into_iter()
        .find(|&surface| on_the_arc(surface))
        .expect("the arc's wall");
    let round = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(5.0, tol),
    };
    let moved = body.with_surface_moved_for_tests(wall, round).unwrap();
    for (told, body) in [("its net", &body), ("a cylinder", &moved)] {
        let findings = topo::test_support::turned_vertices(body, &[], band);
        each_folds(&findings, &[(made.vertex, [strut, made.new_edge])], told);
    }
}

/// A body turned about y whose two walls meet round the unit circle at
/// `y = 0`, folded over each other or `side_by_side`, its circle cut `off` the
/// two places, a quarter turn from its start and three, where it runs along x;
/// each wall then changed for the cylinder through the circle that leans along
/// x by its own of `leans`, so that they turn there. With the circle's edges
/// and the cuts.
fn two_leaned(
    side_by_side: bool,
    leans: [f64; 2],
    off: f64,
) -> (Body<f64>, Vec<EdgeKey>, Vec<VertexKey>) {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let ring: &[(f64, f64)] = if side_by_side {
        &[(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (0.7, 1.0), (0.0, 1.0)]
    } else {
        &[(0.7, -1.0), (1.0, -1.0), (1.0, 0.0)]
    };
    let ring = ring.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    let whole = sweep::Revolution::Full;
    let mut body = sweep::test_support::revolved_about_y(ring.collect(), whole, tol);
    let on_the_circle = |edge: EdgeKey| {
        let curve = curve(&body, edge);
        let at = curve.carrier().eval(curve.params().0);
        matches!(curve.carrier(), geom::Curve3::Circle(_))
            && at.y.abs() < 1e-9
            && (at.x.hypot(at.z) - 1.0).abs() < 1e-9
    };
    let rim = body
        .edges()
        .map(|(edge, _)| edge)
        .find(|&e| on_the_circle(e));
    let mut rim = vec![rim.expect("the circle")];
    let geom::Curve3::Circle(circle) = *curve(&body, rim[0]).carrier() else {
        unreachable!("it is on the circle")
    };
    let mut cuts = Vec::new();
    for quarters in [0.5, 1.5] {
        let at = quarters * core::f64::consts::PI + off;
        let made = body.split_edge(*rim.last().unwrap(), at, tol).unwrap();
        rim.push(made.new_edge);
        cuts.push(made.vertex);
    }
    let sides = topo::readback::edge_sides(&body, rim[0]).unwrap();
    for surface in [sides.plus.surface, sides.minus.surface] {
        let below = matches!(
            body.get_surface(surface),
            Ok(geom::Surface::Cylinder { .. })
        );
        let along = Vec3::new(leans[usize::from(!below)], 1.0, 0.0).normalize();
        let along = geom::stated_direction(along);
        let role = geom_core::SizeRole::Computed;
        let wall = geom::Surface::swept_from_conic(&circle, along, role, band).unwrap();
        body = body.with_surface_moved_for_tests(surface, wall).unwrap();
    }
    (body, rim, cuts)
}

/// **Two round walls that fold along the edge between them are refused**, cut
/// at their folds, at the vertices, or a little off them, where the edge that
/// holds the fold is: by the turn where it reads no class, and else, where a
/// coarse ε puts the cut farther off, for its two signs. The same walls side
/// by side lie flat there, and nothing says that they fold. The walls are
/// moved, so the bodies have other findings, and the vertices are asked alone.
#[test]
fn two_round_walls_that_fold_along_their_edge_are_refused_at_rest() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let zero = band.zero();
    for leans in [[0.4, 0.0], [0.0, -0.4]] {
        for off in [0.0, 1e3 * zero, -1e4 * zero] {
            for side_by_side in [false, true] {
                let (body, _, cuts) = two_leaned(side_by_side, leans, off);
                let findings = if off == 0.0 {
                    topo::test_support::turned_vertices(&body, &[], band)
                } else {
                    topo::validate_geometric(&body, tol).unwrap_err()
                };
                let folds = |finding: &&ValidationError| match finding {
                    ValidationError::TurnFolds { vertex, kind, .. } => {
                        assert!(cuts.contains(vertex));
                        *kind == ChangeKind::Fold
                    }
                    ValidationError::EdgeTurnFolds { kind, .. } => *kind == ChangeKind::Fold,
                    ValidationError::MixedDihedral { .. } => !side_by_side,
                    ValidationError::TurnUndecidedAtRest { .. } => panic!("{finding:?}"),
                    _ => false,
                };
                let told = findings.iter().filter(folds).count();
                let want = if side_by_side { 0 } else { 2 };
                assert_eq!(told, want, "{leans:?} {off:e}: {findings:?}");
            }
        }
    }
}

/// **An edge between two round walls is parted as one beside a spline wall
/// is** ([`Construct::part_at_changes`]): at each place where they turn and lie
/// flat; refused where they fold; and refused, undecided, where they lean apart
/// by what the band does not tell.
#[test]
fn an_edge_between_two_round_walls_is_parted_where_it_turns() {
    use topo::PartingRefusal;
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let part = |side_by_side: bool, lean: f64| {
        // Each of the first two pieces holds one of the turns.
        let (mut body, rim, _) = two_leaned(side_by_side, [0.0, lean], 0.3);
        let parted = rim[..2].iter().map(|&edge| {
            let run = body.part_at_changes(edge, band, tol);
            run.map(|run| run.turns().count())
                .map_err(|stopped| *stopped.refusal)
        });
        parted.collect::<Result<Vec<_>, _>>()
    };
    assert_eq!(part(true, 0.4), Ok(vec![1, 1]), "flat");
    let fold = part(false, 0.4);
    assert!(
        matches!(
            fold,
            Err(PartingRefusal::NotFlat {
                kind: ChangeKind::Fold,
                ..
            })
        ),
        "{fold:?}"
    );
    let in_the_band = part(true, 4.0 * band.zero());
    assert!(
        matches!(in_the_band, Err(PartingRefusal::Undecided { .. })),
        "{in_the_band:?}"
    );
}
