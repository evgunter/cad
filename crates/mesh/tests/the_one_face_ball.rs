//! **The one-face ball meshes as its wrap edge's two sides** (DESIGN
//! `[topology]`, the seam clause and tiers 2/3): a sphere face whose loop
//! walks one wrap meridian pole to pole and back. Its chart image is
//! empty and both ends of the edge are tips, so the lift places the
//! edge's two traversals a period apart, the chart's whole width, rather
//! than on one meridian with no width, and the chart lane meshes that
//! domain.
//!
//! A full revolve mints the tips: its curved wall reaches each pole or
//! apex by one wrap edge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use core::f64::consts::PI;
use geom_core::{Point2, Point3, Tol};
use mesh::validate::check_mesh;
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::{Body, HalfEdgeKey, VertexKey};

const DELTA: f64 = 0.05;
const NORTH: Point3<f64> = Point3::new(0.0, 1.0, 0.0);
const SOUTH: Point3<f64> = Point3::new(0.0, -1.0, 0.0);
/// The unit ball's volume and area.
const BALL: (f64, f64) = (4.0 * PI / 3.0, 4.0 * PI);

fn tol() -> Tol {
    Tol::witness()
}

fn point(body: &Body<f64>, v: VertexKey) -> Point3<f64> {
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

fn vertex_at(body: &Body<f64>, at: Point3<f64>) -> VertexKey {
    body.vertices()
        .find(|&(v, _)| (point(body, v) - at).norm() < 1e-12)
        .map(|(v, _)| v)
        .expect("a vertex there")
}

fn leaving(body: &Body<f64>, v: VertexKey) -> Vec<HalfEdgeKey> {
    body.half_edges()
        .filter(|(_, h)| h.start == v)
        .map(|(he, _)| he)
        .collect()
}

/// A full revolve reaches `pole` by one wrap edge: the body as built.
fn one_wrap_edge(body: Body<f64>, pole: Point3<f64>) -> Body<f64> {
    let out = leaving(&body, vertex_at(&body, pole));
    assert_eq!(out.len(), 1, "one wrap edge leaves the pole");
    body
}

/// The unit ball, one face across its one meridian.
fn ball() -> Body<f64> {
    revolved_about_y(
        vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
        Revolution::Full,
        tol(),
    )
}

/// **The one-face ball meshes as the ball, whichever pole its loop
/// leaves from.** Killing the meridian at the north pole leaves the
/// loop's first side running south, and at the south pole running north.
/// Each ball is tier-3 valid, with one face and one edge, and passes the
/// acceptance battery with the unit ball's volume and area.
#[test]
fn the_one_face_ball_meshes_as_the_ball_from_either_pole() {
    let (volume, area) = BALL;
    for (name, pole) in [("north", NORTH), ("south", SOUTH)] {
        let ball = one_wrap_edge(ball(), pole);
        assert_eq!(
            (ball.faces().count(), ball.edges().count()),
            (1, 1),
            "{name}: one face, one edge"
        );
        assert_eq!(
            topo::validate_geometric(&ball, tol()),
            Ok(()),
            "{name}: the one-face ball is tier-3 valid"
        );
        common::check_mesh_acceptance(
            &topo::test_support::finished("the one-face ball", ball, tol()),
            DELTA,
            Some((volume, area)),
        );
    }
}

/// **The one-face spindle meshes as its revolve.** A lemon, a spindle
/// torus's outer sheet whose two apexes are the singular points, revolved
/// fully into one face with one wrap edge from either apex: the loop's
/// turn round each apex is the lift's, on a chart whose singular points
/// are sheet apexes, not a sphere's poles, and the lattice's pole rows
/// read it there (`trimmed::on_their_rows`). It meshes watertight with its
/// revolve's volume at three bulges.
#[test]
fn the_one_face_spindle_meshes_as_its_revolve() {
    for bulge in [0.3, 0.6, 0.9] {
        for (name, pole) in [("north", NORTH), ("south", SOUTH)] {
            let lemon = || {
                revolved_about_y(
                    vec![
                        (Point2::new(0.0, -1.0), bulge),
                        (Point2::new(0.0, 1.0), 0.0),
                    ],
                    Revolution::Full,
                    tol(),
                )
            };
            let two_bands = mesh::validate::signed_volume(
                &mesh::tessellate(
                    &topo::test_support::finished("the body", lemon(), geom_core::Tol::witness()),
                    DELTA,
                    tol(),
                )
                .expect("the lemon meshes"),
            );
            let one = one_wrap_edge(lemon(), pole);
            let mesh = mesh::tessellate(
                &topo::test_support::finished("the body", one.clone(), geom_core::Tol::witness()),
                DELTA,
                tol(),
            )
            .unwrap_or_else(|e| panic!("bulge {bulge} {name}: the one-face lemon: {e:?}"));
            assert_eq!(
                check_mesh(&mesh),
                Ok(()),
                "bulge {bulge} {name}: the one-face lemon is watertight"
            );
            let volume = mesh::validate::signed_volume(&mesh);
            assert!(
                (volume - two_bands).abs() < 0.05 * two_bands,
                "bulge {bulge} {name}: volume {volume} against the revolve's {two_bands}"
            );
        }
    }
}

/// The unit hemisphere `y ≥ 0` on its base disk.
fn hemisphere() -> Body<f64> {
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), (PI / 8.0).tan()),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// The cone of radius and height 1 on its base disk, apex at `NORTH`.
fn cone() -> Body<f64> {
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// The valid seamed cap: the hemisphere's curved face, its pole reached
/// from its rim by one wrap edge ([`a_wrap_tip_cap_meshes_off_its_rim`]
/// holds it tier-3 valid). `loops_the_meridian_guard_admits` meshes it
/// beside the scaffolding strut that only looks like it.
pub(crate) fn wrap_tip_hemisphere() -> Body<f64> {
    one_wrap_edge(hemisphere(), NORTH)
}

/// FNV-1a over [`common::dump`]: every position's bits, every patch's
/// triangles and every boundary polyline.
fn digest(mesh: &mesh::Mesh) -> u64 {
    common::dump(mesh)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
}

/// **A wrap-tip cap meshes off its rim**: the hemisphere's and the cone's
/// curved face, its pole or apex reached by one wrap edge from its rim,
/// carries a rim. Each cap is tier-3 valid and passes the acceptance
/// battery, and its mesh is pinned. A moved digest is a changed mesh:
/// re-pin it with its cause, or fix the change. Re-pinned when every
/// non-planar face moved to the chart lane (the hemisphere on the
/// lattice, the cone walked), and when a direction came to be stored
/// corrected: the hemisphere's flat disc has its corners on one circle, so
/// a last place picks between its diagonals, and no vertex moved.
#[test]
fn a_wrap_tip_cap_meshes_off_its_rim() {
    for (name, body, exact, pinned) in [
        (
            "hemisphere",
            one_wrap_edge(hemisphere(), NORTH),
            (2.0 * PI / 3.0, 3.0 * PI),
            0xeafa_4aac_a981_9d9a_u64,
        ),
        (
            "cone",
            one_wrap_edge(cone(), NORTH),
            (PI / 3.0, PI * (1.0 + 2.0f64.sqrt())),
            0xd080_9d14_121d_fcc8,
        ),
    ] {
        assert_eq!(
            topo::validate_geometric(&body, tol()),
            Ok(()),
            "the {name} cap is tier-3 valid"
        );
        let m = common::check_mesh_acceptance(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            DELTA,
            Some(exact),
        );
        assert_eq!(
            digest(&m),
            pinned,
            "the {name} cap's mesh bytes: {:#x}",
            digest(&m)
        );
    }
}
