//! Rows on a pass that describes edges ([`crate::wedge_reach::Describing`],
//! through [`describe_edges`] and [`describe_section_boundary`]): what it walks, what it logs, and that what
//! it holds is the body as it stands.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Recorded, detached};
use geom_core::{Band, Point3, Tol};

use super::describe_edges;
use crate::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::splitting::finish::describe_section_boundary;
use crate::test_support_fixtures::prism;
use crate::wedge_reach::{Describing, FacePoints, POINTS_WALKED};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A prism over a regular `n`-gon.
fn ngon(n: u32) -> Body<f64> {
    let corner = |k| {
        let (s, c) = (core::f64::consts::TAU * f64::from(k) / f64::from(n)).sin_cos();
        (c, s)
    };
    let profile: Vec<_> = (0..n).map(corner).collect();
    prism::<f64>(&profile, 1.0, Tol::witness()).body
}

/// A box whose front wall is three faces of one plane: the middle one
/// meets its neighbours along two smooth edges.
fn split_wall() -> Body<f64> {
    let front = (0..4).map(|x| (f64::from(x), 0.0));
    let profile: Vec<_> = front.chain([(3.0, 1.0), (0.0, 1.0)]).collect();
    prism::<f64>(&profile, 1.0, Tol::witness()).body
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
    for n in [12, 48] {
        let mut body = ngon(n);
        let edges = edges(&body);
        let before = POINTS_WALKED.get();
        describe(&mut body, &edges);
        let walked = POINTS_WALKED.get() - before;
        assert_eq!(walked, 6 * n as usize, "a prism over {n} corners");
    }
}

/// **A section face's boundary is one pass**: describing an `n`-gon
/// cap's `n` edges, as the split does a face it promoted, visits the
/// cap's `n` vertices and its `n` walls' four, once each. A holed plate's
/// cap is the same to it: one face, of many edges.
#[test]
fn a_section_face_is_walked_once() {
    for n in [12, 48] {
        let mut body = ngon(n);
        let cap = body
            .face_views()
            .find(|f| f.edges().len() == n as usize)
            .unwrap()
            .key();
        let before = POINTS_WALKED.get();
        describe_section_boundary(&mut body, cap, band(), Tol::witness()).unwrap();
        let walked = POINTS_WALKED.get() - before;
        assert_eq!(walked, 5 * n as usize, "a cap of {n} edges");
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
/// cover held for the pass would log its decisions once. The cusp's tangent
/// edge is restated as its walls' tangency.
#[test]
fn a_pass_logs_what_a_pass_for_each_edge_logs() {
    let cusp = crate::tier3_tests::cusp_prism(Tol::witness()).body;
    for (name, body, covered) in [("split wall", split_wall(), true), ("cusp", cusp, false)] {
        let edges = edges(&body);
        let logged = |work: &dyn Fn(&mut Body<f64>)| -> (Recorded, String) {
            let mut body = body.clone();
            let ((), log) = detached(|| work(&mut body));
            let curves: Vec<_> = edges
                .iter()
                .map(|&e| body.proven_edge(e).certified().cloned())
                .collect();
            (log.recorded().clone(), format!("{curves:?}"))
        };
        let together = logged(&|body| describe(body, &edges));
        let apart = logged(&|body| {
            for &edge in &edges {
                describe(body, &[edge]);
            }
        });
        let covers = |log: &Recorded| {
            let holds = crate::cover::CoverRead::HoldsPoint.erased();
            let read = log.verdicts.iter().filter(|v| v.predicate == holds);
            read.count()
        };
        assert_eq!(
            covers(&apart.0) > 0,
            covered,
            "{name}: whether an edge reads a cover"
        );
        let tangent = apart.1.contains("TangentIntersection");
        assert_eq!(tangent, !covered, "{name}: whether an edge is tangent");
        assert_eq!(covers(&together.0), covers(&apart.0), "{name}: covers");
        assert!(together == apart, "{name}: the logs or the curves differ");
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
    let cut = first[0];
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
    let walked = POINTS_WALKED.get();
    let rest: Vec<_> = second.iter().copied().chain([cut, made.new_edge]).collect();
    describe(&mut body, &rest);
    // Six corners a cap, four a wall of the six, and the new vertex twice.
    assert_eq!(POINTS_WALKED.get() - walked, 2 * 6 + 6 * 4 + 2);
}
