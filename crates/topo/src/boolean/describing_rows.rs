//! Rows on a pass that describes edges ([`crate::wedge_reach::Describing`],
//! through [`describe_edges`]): what it walks, what it logs, and that what
//! it holds is the body as it stands.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Recorded, detached};
use geom_core::{Band, Point3, Tol};

use crate::Body;
use crate::cover::holds_asked::{self, Asked};
use crate::describe::describe_edges;
use crate::entity::{EdgeKey, FaceKey};
use crate::test_support_fixtures::prism;
use crate::wedge_reach::{Describing, FacePoints, POINTS_WALKED};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The unit-high prism over `profile`, no edge of it described yet: each is
/// the chord it was drawn as. With its walls, one for each side.
fn undescribed(profile: &[(f64, f64)]) -> (Body<f64>, Vec<FaceKey>) {
    let mut body = Body::new();
    let made = crate::test_support_fixtures::prism_ops(
        &mut body,
        profile,
        (0.0, 1.0),
        crate::test_support_fixtures::identity_map,
        crate::test_support_fixtures::FaceGeometry::Certified,
        Tol::witness(),
    );
    (body, made.sides.iter().map(|side| side.face).collect())
}

/// A prism over a regular `n`-gon.
fn ngon(n: u32) -> Body<f64> {
    let corner = |k| {
        let (s, c) = (core::f64::consts::TAU * f64::from(k) / f64::from(n)).sin_cos();
        (c, s)
    };
    let profile: Vec<_> = (0..n).map(corner).collect();
    undescribed(&profile).0
}

/// A box whose front wall is three faces of one plane: the middle one
/// meets its neighbours along two smooth edges. It is turned inside out, so
/// it is not read to run on past either, and the edges are asked how their
/// faces meet.
fn split_wall() -> Body<f64> {
    let front = (0..4).map(|x| (f64::from(x), 0.0));
    let profile: Vec<_> = front.chain([(3.0, 1.0), (0.0, 1.0)]).collect();
    let (mut body, sides) = undescribed(&profile);
    body.get_face_mut(sides[1]).unwrap().sense = geom_brep::FaceSense::AGAINST;
    body
}

fn edges(body: &Body<f64>) -> Vec<EdgeKey> {
    body.edges().map(|(e, _)| e).collect()
}

fn describe(body: &mut Body<f64>, edges: &[EdgeKey]) {
    describe_edges(body, edges.iter().copied(), &[], band(), Tol::witness()).unwrap();
}

/// **A pass walks each face's boundary once**: describing every edge
/// of a prism over an `n`-gon visits its two caps' `n` vertices and
/// its `n` walls' four, once each. Walked for each edge, the caps
/// alone are `4n²`.
#[test]
fn a_pass_walks_each_boundary_once() {
    for n in [12, 24] {
        let mut body = ngon(n);
        let edges = edges(&body);
        let before = POINTS_WALKED.get();
        describe(&mut body, &edges);
        let walked = POINTS_WALKED.get() - before;
        assert_eq!(walked, 6 * n as usize, "a prism over {n} corners");
    }
}

/// **A split walks its edge's two faces once**: a tangent edge's two
/// children are each asked the must-carry rule and certified, all four
/// over one walk.
#[test]
fn a_split_tangent_edge_walks_its_faces_once() {
    let mut body = crate::tier3_tests::cusp_prism(Tol::witness()).body;
    let tangent = body
        .edge_views()
        .find(|e| {
            let described = e.certified().map(geom_brep::EdgeCurve::description);
            matches!(
                described,
                Some(geom_brep::EdgeDescription::TangentIntersection { .. })
            )
        })
        .unwrap()
        .key();
    let points = FacePoints::of(&body);
    let faces = crate::edge_faces(&body, tangent);
    let due: usize = faces.iter().map(|&f| points.points(f).len()).sum();
    let (t0, t1) = body.proven_edge(tangent).certified().unwrap().params();
    let before = POINTS_WALKED.get();
    body.split_edge(tangent, 0.5 * (t0 + t1), Tol::witness())
        .unwrap();
    assert_eq!(POINTS_WALKED.get() - before, due);
}

/// **What a pass logs does not say that its edges share their walks**:
/// describing every edge in one pass and in a pass for each logs the
/// same decisions in the same order, and leaves the same curves. Two
/// edges of the split wall's middle face each read its cover, so a
/// cover held for the pass would be asked of its points once. The cusp's tangent
/// edge is restated as its walls' tangency.
#[test]
fn a_pass_logs_what_a_pass_for_each_edge_logs() {
    let cusp = crate::tier3_tests::cusp_prism(Tol::witness()).body;
    for (name, body, covered) in [("split wall", split_wall(), true), ("cusp", cusp, false)] {
        let edges = edges(&body);
        let logged = |work: &dyn Fn(&mut Body<f64>)| -> ((Recorded, String), Asked) {
            let mut body = body.clone();
            let (((), log), asked) = holds_asked::during(|| detached(|| work(&mut body)));
            let curves: Vec<_> = edges
                .iter()
                .map(|&e| body.proven_edge(e).certified().cloned())
                .collect();
            ((log.recorded().clone(), format!("{curves:?}")), asked)
        };
        let (together, covers) = logged(&|body| describe(body, &edges));
        let (apart, covers_apart) = logged(&|body| {
            for &edge in &edges {
                describe(body, &[edge]);
            }
        });
        assert_eq!(
            covers_apart.held > 0,
            covered,
            "{name}: whether an edge reads a cover"
        );
        let tangent = apart.1.contains("TangentIntersection");
        assert_eq!(tangent, !covered, "{name}: whether an edge is tangent");
        assert_eq!(covers, covers_apart, "{name}: covers");
        assert!(together == apart, "{name}: the logs or the curves differ");
    }
}

/// **An undecided edge is described only where its faces run on**: a wall
/// of a box laid back a hair off its neighbour's plane, over the far side
/// of the edge between them, is stated as the line's row in both; laid over
/// the neighbour itself, a blade, it is refused.
#[test]
fn an_undecided_edge_is_a_row_only_where_its_faces_run_on() {
    let tol = Tol::witness();
    let lean = 3.0 * band().zero();
    for (over, described) in [(-1.0, true), (1.0, false)] {
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let made = prism::<f64>(&square, 1.0, tol);
        let mut body = made.body;
        let walls = [made.side_faces[0], made.side_faces[1]];
        let edge = edges(&body)
            .into_iter()
            .find(|&e| {
                walls
                    .iter()
                    .all(|f| crate::edge_faces(&body, e).contains(f))
            })
            .unwrap();
        let normal = geom_core::Vec3::new(lean.sin(), over * lean.cos(), 0.0);
        let laid = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(1.0, 0.0, 0.0),
                normal,
                geom_core::Vec3::unit_z(),
            ),
        };
        let key = body.get_face(walls[1]).unwrap().surface;
        assert!(body.describe_slot_for_tests(key, laid));
        // The chord alone, as an edge new between the two: a stated row of
        // the pair is not asked again.
        let (v0, v1) = crate::query::edge_ends(&body, edge);
        let [p0, p1] = [v0, v1].map(|v| body.resolve_vertex_point(v, crate::live::Proven));
        let chord = geom_brep::EdgeCurveSpec::line_between(p0, p1);
        body.set_edge_curve(edge, chord, tol).unwrap();
        let got = describe_edges(&mut body, [edge], &[], band(), tol);
        assert_eq!(got.is_ok(), described, "laid {over}: {got:?}");
        let stored = body.proven_edge(edge).certified().unwrap().description();
        assert_eq!(stored.shared_row().is_some(), described, "laid {over}");
    }
}

fn bits(p: &Point3<f64>) -> [u64; 3] {
    [p.x, p.y, p.z].map(f64::to_bits)
}

/// Every face's points as `points` reads them.
fn read(points: &FacePoints<'_, f64>) -> Vec<(FaceKey, Vec<[u64; 3]>)> {
    let faces = points.body().faces();
    faces
        .map(|(f, _)| (f, points.points(f).iter().map(bits).collect()))
        .collect()
}

/// **A pass's writes leave every walk it holds true**: with every
/// face walked before the first write, what the pass holds after each
/// edge is what a fresh walk of the body reads. And a boundary changed
/// between two passes is read as it is: an edge split halfway through
/// the list puts its new vertex on both its faces, and the pass that
/// describes the rest reads it there.
#[test]
fn a_boundary_is_read_as_it_stands() {
    let tol = Tol::witness();
    for mut body in [split_wall(), crate::tier3_tests::cusp_prism(tol).body] {
        let edges = edges(&body);
        let mut pass = Describing::of(&mut body);
        let _ = read(&pass.points());
        for edge in edges {
            let stored = pass.proven_edge(edge).certified().unwrap();
            let description = stored.restated_description();
            let site = crate::policy_lane::KernelSite::AtRest;
            pass.restate_edge(site, edge, description, tol).unwrap();
            assert_eq!(
                read(&pass.points()),
                read(&FacePoints::of(&pass)),
                "{edge:?}"
            );
        }
    }

    let mut body = split_wall();
    let edges = edges(&body);
    let (first, second) = edges.split_at(edges.len() / 2);
    describe(&mut body, first);
    let cut = second[0];
    let faces = crate::edge_faces(&body, cut);
    let (t0, t1) = body.proven_edge(cut).certified().unwrap().params();
    let made = body.split_edge(cut, 0.5 * (t0 + t1), tol).unwrap();
    let at = bits(&body.resolve_vertex_point(made.vertex, crate::live::Proven));
    let pass = Describing::of(&mut body);
    for face in faces {
        assert!(
            pass.points().points(face).iter().any(|p| bits(p) == at),
            "{face:?}"
        );
    }
    let before = POINTS_WALKED.get();
    let rest: Vec<_> = second.iter().copied().chain([made.new_edge]).collect();
    describe(&mut body, &rest);
    let walked = POINTS_WALKED.get() - before;
    // Each face beside an edge still to describe, once.
    let beside: std::collections::BTreeSet<_> = rest
        .iter()
        .flat_map(|&e| crate::edge_faces(&body, e))
        .collect();
    let points = FacePoints::of(&body);
    let due: usize = beside.iter().map(|&f| points.points(f).len()).sum();
    assert_eq!(walked, due);
}
