//! Rows for the split's whole-face parallelism door
//! ([`super::parallel_face`]).

use geom_brep::NormalAlignment;
use geom_core::{Band, Point3, Tol, Vec3};

use super::parallel_face::{COPLANAR, FaceAlignment, FaceReach, face_alignment};
use super::{SplitPlane, SplitReduceError, neighborhood};
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::sector_shape::SlitTips;
use crate::star::{Star, StarFace};

/// How far the slab's side is bent in at its middle vertex.
const BEND: f64 = 0.01;

/// A slab whose top face (`z = 1`, outward `+z`) is 2 wide and 100 deep,
/// with a vertex in the middle of its side `y = 0`, the two edges of that
/// side each 1 long. The side is bent in by [`BEND`] there, so that the
/// two walls under it are two faces and the slab a finished body: the
/// top face's corner at the vertex is wider than a half-turn, and cut at
/// a divider. The body, that vertex and the face.
fn deep_slab(tol: Tol) -> (Body<f64>, VertexKey, FaceKey) {
    let profile = [(0.0, 0.0), (1.0, BEND), (2.0, 0.0), (2.0, 100.0), (0.0, 100.0)];
    let fx = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol);
    (fx.body, fx.top[1], fx.top_face)
}

/// The plane through the slab's middle vertex along its side, tilted off
/// the top face by `theta` per unit of depth: `z = 1 + theta·(y − BEND)`.
fn hinged_plane(theta: f64, tol: Tol) -> SplitPlane<f64> {
    crate::test_support_fixtures::split_plane(
        Point3::new(1.0, BEND, 1.0),
        Vec3::new(0.0, -theta, 1.0),
        tol,
    )
}

/// **A face a hundred deep is not in a plane that its mid-side corner
/// reads flat.** The slab's top face against a plane along its side
/// through the middle vertex, tilted `0.5ε` per unit, either way:
///
/// - at the corner's arm (the side's two edges, each 1 long) the tilt
///   reads `0.5ε`, a Zero: nothing parts from the plane near the vertex;
/// - over the face it stands `50ε` off the plane at depth 100, and the
///   door reads it oblique, at its reach from below as from above;
/// - the split's reading of the vertex does not take the face as a wall
///   in the plane: every bound of its corner is On and none is
///   reclassified, which the split refuses.
///
/// Red where the door levers the verdict at the corner's arm: the face
/// then reads parallel, and the vertex classifies with the face's bounds
/// sent to its material's side.
#[test]
fn a_face_a_hundred_deep_is_not_in_a_plane_its_mid_side_corner_reads_flat() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, vertex, top) = deep_slab(tol);
    let operand = crate::test_support::finished("the slab", body.clone(), tol);
    let tips = SlitTips::of(&body);
    for k in [0.5, -0.5] {
        let label = format!("tilt {k}·ε per unit");
        let plane = hinged_plane(k * band.zero(), tol);
        let star = Star::walk(&body, vertex, &tips, band).unwrap();
        let sector = star
            .sectors
            .iter()
            .find(|s| s.face == top)
            .expect("the vertex's star holds the top face");
        let StarFace::Tangent(n_top) = sector.at else {
            panic!("a plane face has a tangent plane")
        };
        assert!(
            star.bounds.iter().any(|b| !b.real),
            "{label}: the wide corner is cut at a divider"
        );
        let near =
            geom_brep::normal_alignment(COPLANAR, plane.normal.get(), n_top, sector.arm, band);
        assert!(
            matches!(near, Ok(NormalAlignment::Parallel(_))),
            "{label}: at the corner's arm the tilt is a Zero: {near:?}"
        );
        let (sides, _) = crate::vertex_sides(&operand, &plane, tol).unwrap();
        let hood = neighborhood::classify(&body, &plane, &sides, vertex, &tips, band);
        assert!(
            matches!(
                hood,
                Err(SplitReduceError::ConsecutiveOnSectors { vertex: v }) if v == vertex
            ),
            "{label}: the split does not take the face as a wall in the plane: {:?}",
            hood.map(|h| h.classes)
        );
        let reach = FaceReach::from_vertex(&body, vertex, top, band).unwrap();
        let over = face_alignment(&reach, plane.normal, n_top, band);
        assert!(
            matches!(over, Ok(FaceAlignment::Oblique(_))),
            "{label}: over the face it stands 50ε off the plane: {over:?}"
        );
    }
}
