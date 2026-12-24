//! **How an edge runs beside a spline face, as the seam's describer hands it
//! over** ([`super::seam_face`], `geom_brep::SeamWalk`): the side a face is
//! read on where its edge lies on a line its normal may break across.

use geom_brep::{ChartAxis, SeamFace};
use geom_core::{Band, Tol, Vec3};

use crate::test_support::{barrel_solid_split_on_the_seam, straight_barrel};

/// **The loop's side is the face's own**: at each edge of each of the wall's
/// faces, the way in from the edge (the face's normal crossed with its loop's
/// direction there) points to the face's middle. The wall is cut on its seam,
/// so two edges are the seam itself, and closed in `u` along its normal and in
/// `v` against it, so each of the loop's direction and the face's sense turns
/// at some edge alone.
///
/// *Breaks if* the walk reads the loop's direction of the other half, or drops
/// the face's sense.
#[test]
fn an_edges_loop_side_is_the_faces_own() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for axis in [ChartAxis::U, ChartAxis::V] {
        let body = barrel_solid_split_on_the_seam(&straight_barrel(), axis, (0.3, 0.7), tol);
        let mut read = 0;
        for (face, record) in body.faces() {
            let surface = body.get_surface(record.surface).unwrap();
            if surface.spline_chart().is_none() {
                continue;
            }
            let edges = body.proven_face(face).edges();
            let curve = |edge| body.proven_edge(edge).certified().unwrap();
            let origin = geom_core::Point3::origin();
            let sum = edges.iter().fold(Vec3::zero(), |sum, e| {
                sum + (curve(e.edge).mid_point() - origin)
            });
            let middle = origin + sum * (1.0 / edges.len() as f64);
            for e in &edges {
                let side = super::seam_face(&body, e.half, surface, Some(curve(e.edge)), band);
                let side = side.expect("the edge's middle is placed");
                let SeamFace::Spline {
                    chart,
                    uv,
                    walk: Some(walk),
                    ..
                } = side.face()
                else {
                    panic!("a spline face with its edge's walk: {side:?}");
                };
                let jet = chart.ders(uv.0, uv.1);
                let normal = walk.sense.signed(jet.du.cross(jet.dv));
                let along = walk.station.tangent() * if walk.with_tangent { 1.0 } else { -1.0 };
                let inward = normal.cross(along).dot(middle - walk.station.point());
                assert!(inward > 0.01, "{axis:?} {face:?} {:?}: {inward}", e.edge);
                read += 1;
            }
        }
        assert!(read >= 8, "{axis:?}: {read} edges of the wall's faces");
    }
}
