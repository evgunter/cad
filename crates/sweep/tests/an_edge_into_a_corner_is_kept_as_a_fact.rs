//! **Tier 3 keeps an edge into a corner as a fact** (`docs/DESIGN.md`
//! `[topology.tiers]`, Ev's ruling in PR 9070), read here through the
//! finished bundle (`topo::geometric(..).facts().into_corners(v)`), on
//! bodies the doors build, and read by the embedding question at the
//! vertex.
//!
//! `A` is the square `[−1, 1]²` whose `(+, +)` corner runs a convex arc
//! `r = 0.2` about `(0.8, 0.8)` into `(0.8, 1)` and a concave arc about
//! `(0.8, 1.2)` on to `(0.6, 1.2)`, extruded over `z ∈ [0, 1]`: the two
//! arcs' walls meet tangent along the inflection ruling `x = 0.8, y = 1`.
//! The box `[0.5, 1.5] × [0.5, 1] × [0.25, 0.75]` cut from it leaves a
//! pocket whose ceiling `y = 1` touches the concave wall along that
//! ruling, and whose floor and roof each meet the concave wall at the
//! ruling's ends alone. At each end the line edge of the ceiling and the
//! floor (or roof) leaves the vertex along `−x`, tangent to the concave
//! wall and inside its corner there, and bends into its material: the
//! wall is a hollow, and a line runs straight where the hollow curves
//! away from its outward normal.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_8;

use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Sign, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

use crate::common::differential::every_op_both_orders;
use crate::common::poses::torax_pose;

fn tol() -> Tol {
    Tol::witness()
}

/// The arcs' radius.
const R: f64 = 0.2;

/// `body` moved by `pose`, finished.
fn posed(what: &str, body: Body<f64>, pose: &Affine3<f64>) -> AtRestBody<f64> {
    let body = topo::transform_rigid(&body, &geom_core::test_support::rigid(pose, tol())).unwrap();
    finished(what, body, tol())
}

/// The inflected prism `A`, moved by `pose`: `4 + 1.6 R`.
fn inflected(pose: &Affine3<f64>) -> AtRestBody<f64> {
    let t = FRAC_PI_8.tan();
    let chain = vec![
        (Point2::new(-1.0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), 0.0),
        (Point2::new(1.0, 1.0 - R), t),
        (Point2::new(1.0 - R, 1.0), -t),
        (Point2::new(1.0 - 2.0 * R, 1.0 + R), 0.0),
        (Point2::new(-1.0, 1.0 + R), 0.0),
    ];
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::straight(1.0, ExtrudeSide::Along);
    posed(
        "the inflected prism",
        extrude(&profile, depth, tol()).unwrap().body.into_body(),
        pose,
    )
}

/// `A ∖ B`, the box over `z ∈ [0.25, 0.75]`, at rest.
fn pocket() -> AtRestBody<f64> {
    let at_rest = Affine3::translation(Vec3::zero());
    let a = inflected(&at_rest);
    let b = posed(
        "the box",
        brick((0.5, 1.5), (0.5, 1.0), (0.25, 0.75), tol()),
        &at_rest,
    );
    match topo::subtract(&a, &b, tol()) {
        Ok(BooleanResult::Body(b)) => finished("A ∖ B", b.body, tol()),
        other => panic!("A ∖ B: want a body, got {other:?}"),
    }
}

/// Where a pose takes a point.
type Pose = Box<dyn Fn(Point3<f64>) -> Point3<f64>>;

/// The poses every row of the fact asks: as built, a generic turn, a
/// hundred units out off the grid, and a mirror across a generic plane.
fn every_pose(what: &str, body: &AtRestBody<f64>) -> Vec<(String, Body<f64>, Pose)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    let out = Affine3::translation(Vec3::new(100.3, -99.7, 100.1));
    let moved = |m: &Affine3<f64>| {
        let rigid = geom_core::test_support::rigid(m, tol());
        finished("moved", topo::transform_rigid(body, &rigid).unwrap(), tol()).into_body()
    };
    let (at, normal) = (Point3::new(0.1, -0.2, 0.4), Vec3::new(1.0, 2.0, 3.0));
    let reflection = topo::Reflection::across(at, normal, tol()).unwrap();
    let mirrored = finished(
        "the mirror image",
        topo::mirror_body(body, &reflection, tol()).unwrap(),
        tol(),
    )
    .into_body();
    let nn = normal.normalize();
    vec![
        (
            format!("{what}, as built"),
            body.clone().into_body(),
            Box::new(|p| p),
        ),
        (
            format!("{what}, turned"),
            moved(&turn),
            Box::new(move |p| turn.transform_point(p)),
        ),
        (
            format!("{what}, a hundred units out"),
            moved(&out),
            Box::new(move |p| out.transform_point(p)),
        ),
        (
            format!("{what}, mirrored"),
            mirrored,
            Box::new(move |p: Point3<f64>| p - nn * (2.0 * (p - at).dot(nn))),
        ),
    ]
}

/// Every edge into a corner tier 3 keeps on `body`: its vertex's point,
/// the corner's face, the edge, and the side it bends to.
fn kept(what: &str, body: &Body<f64>) -> Vec<(Point3<f64>, FaceKey, topo::EdgeKey, Sign)> {
    let geometric = topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3 {e:?}"));
    let mut out = Vec::new();
    for (vertex, v) in body.vertices() {
        let p = *body.get_point(v.point).unwrap();
        for fact in geometric.facts().into_corners(vertex) {
            out.push((p, fact.face(), fact.edge(), fact.side()));
        }
    }
    out
}

/// **A pocket beside an inflection ruling keeps its edges into the
/// concave wall's corner.** At each of the ruling's ends in the pocket,
/// `(0.8, 1, 0.25)` and `(0.8, 1, 0.75)`, tier 3 keeps one fact: the
/// pocket's line edge along `y = 1`, into the corner of the concave wall
/// (a cylinder of radius `R`), bending into its material (`Negative`);
/// and none elsewhere. In every pose. Red if the producer is not wired
/// into tier 3, its side is read about the wrong normal, or the fact is
/// lost under a motion or a mirror.
#[test]
fn a_pocket_beside_an_inflection_ruling_keeps_its_edges_into_the_corner() {
    for (label, body, pose) in every_pose("A ∖ B", &pocket()) {
        let got = kept(&label, &body);
        assert_eq!(got.len(), 2, "{label}: one at each end: {got:?}");
        for z in [0.25, 0.75] {
            let at = pose(Point3::new(1.0 - R, 1.0, z));
            let here: Vec<_> = got
                .iter()
                .filter(|(p, ..)| (*p - at).norm() < 1e-9)
                .collect();
            assert_eq!(here.len(), 1, "{label}: one at {at:?}: {got:?}");
            let &(_, face, edge, side) = here[0];
            assert!(
                matches!(body.face_surface(face), Ok(Surface::Cylinder { radius, .. }) if (radius.get() - R).abs() < 1e-12),
                "{label}: the concave wall's corner, {face:?}"
            );
            let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let (p, q) = body.edge_vertices(edge).unwrap();
            let (p, q) = (point(p), point(q));
            let far = if (p - at).norm() < 1e-9 { q } else { p };
            assert!(
                (far - pose(Point3::new(0.5, 1.0, z))).norm() < 1e-9,
                "{label}: the line along y = 1, to {far:?}"
            );
            assert_eq!(side, Sign::Negative, "{label}: into the hollow's material");
        }
    }
}

/// The embedding question asked of `faces` of `body` alone.
fn embedded_of(label: &str, body: &Body<f64>, faces: Vec<FaceKey>) -> Embedding {
    let geometric =
        topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{label}: tier 3 {e:?}"));
    let band = geom_core::Band::linear(tol()).unwrap();
    topo::clearance::embedded(
        &geometric,
        faces,
        band,
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 1 << 16,
        },
    )
    .verdict
}

/// Whether faces `a` and `b` of `body` share an edge.
fn share_an_edge(body: &Body<f64>, a: FaceKey, b: FaceKey) -> bool {
    let edges = |k| -> Vec<topo::EdgeKey> {
        body.half_edges()
            .filter(|&(h, _)| body.face_of_half_edge(h) == Some(k))
            .map(|(_, he)| he.edge)
            .collect()
    };
    let (ea, eb) = (edges(a), edges(b));
    ea.iter().any(|e| eb.contains(e))
}

/// Each pair a kept fact on `body` names: the corner's face and a plane
/// face of the fact's edge that meets it at the vertex alone.
fn named_pairs(label: &str, body: &Body<f64>) -> Vec<[FaceKey; 2]> {
    let geometric =
        topo::geometric(body, tol()).unwrap_or_else(|e| panic!("{label}: tier 3 {e:?}"));
    let mut pairs = Vec::new();
    for (vertex, _) in body.vertices() {
        for fact in geometric.facts().into_corners(vertex) {
            let e = body.get_edge(fact.edge()).unwrap();
            for he in [e.he_plus, e.he_minus] {
                let Some(g) = body.face_of_half_edge(he) else {
                    continue;
                };
                let plane = matches!(body.face_surface(g), Ok(Surface::Plane { .. }));
                if plane && !share_an_edge(body, fact.face(), g) {
                    pairs.push([fact.face(), g]);
                }
            }
        }
    }
    pairs
}

/// **Every pair an inflection ruling's edge into a corner names is
/// embedded at its vertex.** The box `[0.5, 1.5] × [0.5, 1]` over each of
/// the junction suite's `z` spans, against `A`, at rest and turned, every
/// op in both orders: on each result that builds, every pair a kept fact
/// names (the concave wall, and a plane face of the edge that meets it at
/// the vertex alone), asked alone, is `Embedded`, read at the vertex by
/// the corner face's carrier one order down. These are the pairs the
/// census door asks at the ruling's ends, where the departure walked to
/// its floor (`Uncertified`, `Departure`) before the fact was read. The
/// count, twelve pairs over the results that build, is pinned so that a
/// fact lost, or a pair no longer named, shows. Red if the reader or the producer is unwired, or the
/// reader stands down at such a pair.
#[test]
fn every_pair_an_inflection_rulings_fact_names_is_embedded() {
    let mut asked = 0;
    for (at, pose) in [
        ("at rest", Affine3::translation(Vec3::zero())),
        ("turned", torax_pose()),
    ] {
        let a = inflected(&pose);
        for z in [
            (0.0, 1.0),
            (0.0, 0.5),
            (-0.5, 1.0),
            (-0.5, 1.5),
            (0.25, 0.75),
            (0.0, 1.5),
            (0.5, 1.5),
            (0.5, 1.0),
            (-0.5, 0.5),
        ] {
            let b = posed("the box", brick((0.5, 1.5), (0.5, 1.0), z, tol()), &pose);
            for (op, r, _) in every_op_both_orders(&a, &b, (0.0, 0.0, 0.0), tol()) {
                let Ok(BooleanResult::Body(built)) = r else {
                    continue;
                };
                let label = format!("{at}, z ∈ {z:?}: {op}");
                let body = finished(&label, built.body, tol()).into_body();
                for pair in named_pairs(&label, &body) {
                    let got = embedded_of(&label, &body, pair.to_vec());
                    assert!(
                        matches!(got, Embedding::Embedded),
                        "{label}: {pair:?} alone: {got:?}"
                    );
                    asked += 1;
                }
            }
        }
    }
    assert_eq!(asked, 12, "the pairs the facts name, at rest and turned");
}

/// **An arc's fact certifies where its corner is presented by a line.** `A` is the
/// square `[−1, 1]²` with its `(+, +)` corner rounded by `r = 0.2`, and `C` stands
/// on its flat `y = 1`: `C`'s bottom is that line up to the fillet's end at
/// `x = 0.8`, and rises from there by an arc of radius 0.4. At the end of the
/// ruling `C`'s side runs straight into its arc, which leaves tangent into the
/// fillet's corner, so tier 3's one fact there is the arc's; the side's corner is
/// presented by its line. `A ∪ C` in both orders, over two heights: every pair a
/// fact names, asked alone, is `Embedded`. Red if a curved edge's fact is not read.
#[test]
fn an_arcs_fact_certifies_where_a_line_runs_into_the_arc() {
    let at_rest = Affine3::translation(Vec3::zero());
    let t = FRAC_PI_8.tan();
    let prism = |chain: Vec<(Point2<f64>, f64)>, (from, to): (f64, f64)| {
        let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)])
            .validate(tol())
            .unwrap();
        let depth = Extrusion::straight(to - from, ExtrudeSide::Along);
        posed(
            "a prism",
            extrude(&profile, depth, tol()).unwrap().body.into_body(),
            &Affine3::translation(Vec3::new(0.0, 0.0, from)),
        )
    };
    let a = prism(
        vec![
            (Point2::new(-1.0, -1.0), 0.0),
            (Point2::new(1.0, -1.0), 0.0),
            (Point2::new(1.0, 1.0 - R), t),
            (Point2::new(1.0 - R, 1.0), 0.0),
            (Point2::new(-1.0, 1.0), 0.0),
        ],
        (0.0, 1.0),
    );
    let mut asked = 0;
    for z in [(0.25, 0.75), (0.0, 0.5)] {
        let c = prism(
            vec![
                (Point2::new(0.5, 1.0), 0.0),
                (Point2::new(0.8, 1.0), t),
                (Point2::new(1.2, 1.4), 0.0),
                (Point2::new(1.2, 1.8), 0.0),
                (Point2::new(0.5, 1.8), 0.0),
            ],
            z,
        );
        for (order, x, y) in [("A ∪ C", &a, &c), ("C ∪ A", &c, &a)] {
            let label = format!("{order}, z {z:?}");
            let built = match topo::union(x, y, tol()) {
                Ok(BooleanResult::Body(b)) => b.body.into_body(),
                other => panic!("{label}: {:?}", other.map(|_| ())),
            };
            for pair in named_pairs(&label, &built) {
                asked += 1;
                let got = embedded_of(&label, &built, pair.to_vec());
                assert!(
                    matches!(got, Embedding::Embedded),
                    "{label}, {pair:?}: {got:?}"
                );
            }
        }
    }
    assert_eq!(asked, 6, "the pairs the facts name");
}
