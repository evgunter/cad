//! **What makes two faces' record a touch line's tie**
//! ([`super::ties::self_ties`]): a half-disc post and a cube of its own solid
//! standing against its wall, each a metre tall, the cube's face `x' = 0`
//! tangent to the wall along the ruling 0.7 rad round it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::ties::{SelfTies, self_ties};
use super::*;
use crate::rest_facts::TiePoint;
use crate::test_support_fixtures::mapped_cube;
use crate::validate::UnreadTie;
use geom_core::{Tol, Vec3};

/// The post's radius, and the touch's azimuth.
const R: f64 = 0.8;
const THETA: f64 = 0.7;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The post and the cube, one solid; the cube's near face runs from `from`
/// to `from + 1` along the tangent. With the post's wall, the cube's near
/// face, and at each height the wall's arc and that face's edge.
fn stand(from: f64) -> (Body<f64>, [FaceKey; 2], [[EdgeKey; 2]; 2]) {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(R, 1.0, (0.0, 0.0, 0.0), false, tol);
    let post: BTreeSet<FaceKey> = body.faces.keys().collect();
    let n = Vec3::new(THETA.cos(), THETA.sin(), 0.0);
    let t = Vec3::unit_z().cross(n);
    let corner = Point3::origin() + n * R + t * from;
    let part = mapped_cube::<f64>(
        move |u, v, w| corner + n * u + t * v + Vec3::unit_z() * w,
        tol,
    );
    let keep = body.solids.keys().next().unwrap();
    let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    let wall = post
        .iter()
        .copied()
        .find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
        .unwrap();
    let near = body
        .faces
        .keys()
        .filter(|f| !post.contains(f))
        .find(|&f| {
            crate::face_normal::face_outward_normal(&body, f).is_some_and(|m| m.vec().dot(n) < -0.5)
        })
        .unwrap();
    let edge_at = |f: FaceKey, z: f64| {
        let on = |v: VertexKey| (body.points[body.vertices[v].point].z - z).abs() < 1e-12;
        body.edges
            .keys()
            .find(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                on(a) && on(b) && super::ties::bounds_face(&body, e, f)
            })
            .unwrap()
    };
    let ends = [0.0, 1.0].map(|z| [edge_at(wall, z), edge_at(near, z)]);
    (body, [wall, near], ends)
}

/// `body` turned 1.1 rad about an axis off every other.
fn turned(body: &Body<f64>) -> Body<f64> {
    let axis = Vec3::new(0.3, -0.5, 0.8).normalize();
    let turn = geom_core::Affine3::rotation_about_axis(Point3::new(0.4, -0.7, 0.2), axis, 1.1);
    let turn = geom_core::test_support::rigid(&turn, Tol::witness());
    crate::transform_rigid(body, &turn).unwrap()
}

/// The ties `body` reads of a record of `faces` and one of each of `edges`.
fn read(body: &Body<f64>, [a, b]: [FaceKey; 2], edges: &[[EdgeKey; 2]]) -> SelfTies<f64> {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::boolean::{Contact, ContactRecords};
    use crate::coincidence::{Backing, Cited, Cites};
    let mut pairs = vec![(crate::Cell::Face(a), crate::Cell::Face(b))];
    pairs.extend(
        edges
            .iter()
            .map(|&[x, y]| (crate::Cell::Edge(x), crate::Cell::Edge(y))),
    );
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let records: ContactRecords = pairs
        .into_iter()
        .map(|(x, y)| {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            let record = Contact::new(body, x, y).unwrap();
            Cited::new(record, Cites::one(Backing::Decided(0)))
        })
        .collect();
    self_ties(body, &records, false, band())
}

/// **The two faces are tied along the ruling, each end the meeting a record
/// names there.** With either end's record gone, or both, the record is no
/// tie, and says that an end is unrecorded, though the line leaves both
/// faces at the same two points. Red where an end is taken from where the
/// line leaves a face.
#[test]
fn a_touch_line_is_tied_by_the_records_of_both_its_ends() {
    let (body, faces, [low, high]) = stand(-0.5);
    let got = read(&body, faces, &[low, high]);
    assert_eq!(got.ties.touches.len(), 1, "{got:?}");
    let tie = got.ties.touches[0];
    assert_eq!(tie.faces, faces);
    let mut ends = tie.ends;
    ends.sort();
    assert_eq!(ends, [TiePoint::Meeting(0), TiePoint::Meeting(1)]);
    let on = Point3::origin() + Vec3::new(THETA.cos(), THETA.sin(), 0.0) * R;
    assert!((tie.at - on).cross(Vec3::unit_z()).norm() < 1e-12);
    assert!(got.unread.is_empty(), "{got:?}");
    let moved = turned(&body);
    let same = read(&moved, faces, &[low, high]);
    assert_eq!(same.ties.touches.len(), 1, "turned: {same:?}");
    assert_eq!(same.ties.touches[0].ends, tie.ends, "turned: {same:?}");
    assert!(same.unread.is_empty(), "turned: {same:?}");
    let partial = [&[low][..], &[high], &[]];
    for (body, left) in [&body, &moved]
        .into_iter()
        .flat_map(|b| partial.map(|left| (b, left)))
    {
        let got = read(body, faces, left);
        assert!(got.ties.touches.is_empty(), "{left:?}: {got:?}");
        assert!(
            matches!(got.unread[..], [(_, _, UnreadTie::FaceFaceEndUnrecorded)]),
            "{left:?}: {got:?}"
        );
    }
}

/// **A line along a face's own boundary is no touch inside both**: the cube
/// slid until its near face ends on the ruling. Red where a stretch along
/// a boundary is read as one inside.
#[test]
fn a_line_along_a_faces_boundary_is_no_touch_line() {
    let (body, faces, _) = stand(0.0);
    let got = read(&body, faces, &[]);
    assert!(
        matches!(got.unread[..], [(_, _, UnreadTie::FaceFaceNotOneTouch)]),
        "{got:?}"
    );
}

/// **The two undersides on surfaces of their own leave the touch's ends
/// undecided.** The cube's and the post's caps lie on one plane at each
/// height and share no stored surface, so this body refuses though it is
/// valid (`work/embedgate/a-touch-lines-flush-end-between-two-faces-of-one-plane-refuses.md`).
/// Retire with that row.
#[test]
fn flush_ends_on_two_surfaces_are_undecided() {
    let (body, faces, ends) = stand(-0.5);
    let got = read(&body, faces, &ends);
    assert_eq!(got.sides.len(), 2, "{got:?}");
    let undecided =
        |f: &ValidationError| matches!(f, ValidationError::BoundaryCrossesItselfUndecided { .. });
    assert!(got.sides.iter().all(undecided), "{got:?}");
}
