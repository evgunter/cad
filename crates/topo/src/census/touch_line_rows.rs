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

/// `part` put in `body`'s one solid, with nothing joined.
fn put_in(body: &mut Body<f64>, part: &Body<f64>) {
    let keep = body.solids.keys().next().unwrap();
    let gone = crate::instance::graft_disjoint(body, part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
}

/// The post and the cube, one solid; the cube's near face runs from `from`
/// to `from + 1` along the tangent. With the post's wall, the cube's near
/// face, and at each height the wall's arc and that face's edge. **It is no
/// valid body**, since its solid has two outer shells: a fixture for
/// [`self_ties`] and the question, which read no shell's role.
fn stand(from: f64) -> (Body<f64>, [FaceKey; 2], [[EdgeKey; 2]; 2]) {
    stand_at(from, 0.0)
}

/// [`stand`], the cube raised by `up`.
fn stand_at(from: f64, up: f64) -> (Body<f64>, [FaceKey; 2], [[EdgeKey; 2]; 2]) {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(R, 1.0, (0.0, 0.0, 0.0), false, tol);
    let post: BTreeSet<FaceKey> = body.faces.keys().collect();
    let n = Vec3::new(THETA.cos(), THETA.sin(), 0.0);
    let t = Vec3::unit_z().cross(n);
    let corner = Point3::origin() + n * R + t * from + Vec3::unit_z() * up;
    let part = mapped_cube::<f64>(
        move |u, v, w| corner + n * u + t * v + Vec3::unit_z() * w,
        tol,
    );
    put_in(&mut body, &part);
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
        let on = |v: VertexKey| (body.points[body.vertices[v].point].z - z).abs() < 0.1;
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

/// `body` turned off every axis.
fn turned(body: &Body<f64>) -> Body<f64> {
    use geom_core::test_support::{askew, rigid};
    crate::transform_rigid(body, &rigid(&askew(1.1), Tol::witness())).unwrap()
}

/// The ties `body` reads of a record of `faces` and one of each of `edges`.
fn read(body: &Body<f64>, faces: [FaceKey; 2], edges: &[[EdgeKey; 2]]) -> SelfTies<f64> {
    let ends: Vec<_> = (edges.iter())
        .map(|&[x, y]| (crate::Cell::Edge(x), crate::Cell::Edge(y)))
        .collect();
    self_ties(body, &records(body, faces, &ends), false, band())
}

/// A record of `faces` and one of each of `ends`, all decided.
fn records(
    body: &Body<f64>,
    [a, b]: [FaceKey; 2],
    ends: &[(crate::Cell, crate::Cell)],
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
) -> crate::boolean::ContactRecords {
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::boolean::Contact;
    use crate::coincidence::{Backing, Cited, Cites};
    [(crate::Cell::Face(a), crate::Cell::Face(b))]
        .into_iter()
        .chain(ends.iter().copied())
        .map(|(x, y)| {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            let record = Contact::new(body, x, y).unwrap();
            Cited::new(record, Cites::one(Backing::Decided(0)))
        })
        .collect()
}

/// The half-edge of `e` on `f`.
fn half_of(body: &Body<f64>, e: EdgeKey, f: FaceKey) -> crate::HalfEdgeKey {
    let edge = body.get_edge(e).unwrap();
    [edge.he_plus, edge.he_minus]
        .into_iter()
        .find(|&he| body.face_of_half_edge(he) == Some(f))
        .unwrap()
}

/// The shell `f` is on.
fn shell_of(body: &Body<f64>, f: FaceKey) -> crate::ShellKey {
    body.faces[f].shell
}

/// The post's caps and the cube's given one stored surface at each height,
/// as an operation leaves the faces that it knows to lie on one plane.
fn on_shared_caps(body: &mut Body<f64>, wall: FaceKey) {
    let up =
        |b: &Body<f64>, f| crate::face_normal::face_outward_normal(b, f).map_or(0.0, |m| m.vec().z);
    let post = shell_of(body, wall);
    for z in [-1.0, 1.0] {
        let caps: Vec<FaceKey> = (body.faces.keys())
            .filter(|&f| up(body, f) * z > 0.5)
            .collect();
        let one = |mine: bool| {
            (caps.iter().copied())
                .find(|&f| (shell_of(body, f) == post) == mine)
                .unwrap()
        };
        let (own, other) = (one(true), one(false));
        let old = body.faces[other].surface;
        body.faces[other].surface = body.faces[own].surface;
        body.faces[other].sense = body.faces[own].sense;
        body.surfaces.remove(old);
    }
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

/// **A touch line ends at a vertex a record ties inside the other face's
/// edge, and the link there is cut along it**: the cube's near face with a
/// vertex of its lower edge on the ruling. The tie names that vertex and the
/// upper edges' meeting, and the sides at both read as a rest. Red where a
/// ray that ends at a vertex is not handed to the link there.
#[test]
fn a_touch_line_ends_at_a_tied_vertex() {
    let (mut body, faces, [[arc, low], [high_arc, high]]) = stand(-0.5);
    let (t0, t1) = body.edge(low).unwrap().certified().unwrap().params();
    let tol = Tol::witness();
    let split = body.split_edge(low, 0.5 * (t0 + t1), tol).unwrap();
    on_shared_caps(&mut body, faces[0]);
    let ends = [
        (crate::Cell::Vertex(split.vertex), crate::Cell::Edge(arc)),
        (crate::Cell::Edge(high_arc), crate::Cell::Edge(high)),
    ];
    for body in [&body, &turned(&body)] {
        let got = self_ties(body, &records(body, faces, &ends), false, band());
        let [tie] = &got.ties.touches[..] else {
            panic!("one touch line: {got:?}");
        };
        let mut named = tie.ends;
        named.sort();
        assert_eq!(
            named,
            [TiePoint::Vertex(split.vertex), TiePoint::Meeting(0)]
        );
        assert!(got.unread.is_empty() && got.sides.is_empty(), "{got:?}");
    }
}

/// **A line in two stretches is no one touch**: the cube's near face with a
/// window in it across the ruling. Red where one stretch is taken for the
/// line, whose ends are both on record.
#[test]
fn a_line_across_a_window_is_no_one_touch() {
    let (mut body, faces, ends) = stand(-0.5);
    let n = Vec3::new(THETA.cos(), THETA.sin(), 0.0);
    let t = Vec3::unit_z().cross(n);
    let at = |s: f64, z: f64| Point3::origin() + n * R + t * s + Vec3::unit_z() * z;
    let rim = [at(-0.2, 0.4), at(-0.2, 0.6), at(0.2, 0.6), at(0.2, 0.4)];
    let side = half_of(&body, ends[0][1], faces[1]);
    crate::test_support_fixtures::plant_ring_face(&mut body, side, &rim, Tol::witness());
    let got = read(&body, faces, &ends);
    assert!(
        matches!(got.unread[..], [(_, _, UnreadTie::FaceFaceNotOneTouch)]),
        "{got:?}"
    );
}

/// **A corner of both faces names itself**: two faces of the cube that share
/// an edge hold its two vertices, with no record of either. It is one vertex
/// already, so no tie makes one point of two there, and no link is owed.
#[test]
fn a_vertex_two_faces_share_is_named_with_no_record() {
    let (body, [_, near], [[_, low], _]) = stand(-0.5);
    let other = (crate::edge_faces(&body, low).into_iter())
        .find(|&f| f != near)
        .unwrap();
    let got = super::ties::points_on_both(
        &body,
        [near, other],
        &[],
        &crate::rest_facts::RecordTies::default(),
    );
    let names: BTreeSet<_> = got.iter().map(|&(name, _)| name).collect();
    let (a, b) = body.edge_vertices(low).unwrap();
    assert_eq!(names, [a, b].map(TiePoint::Vertex).into());
}

/// **A line whose reading is in band is undecided, and is not said to be no
/// one stretch**: the near face's side 3 ε off the ruling, either way, and the
/// cube raised by 3 ε, so that what is left of the wall past it is in band.
/// Red where an escalation is dropped or takes a decided name.
#[test]
fn a_line_read_in_band_is_undecided() {
    let eps = Tol::witness().eps();
    for (from, up) in [(3.0 * eps, 0.0), (-3.0 * eps, 0.0), (-0.5, 3.0 * eps)] {
        let (body, faces, ends) = stand_at(from, up);
        let got = read(&body, faces, &ends);
        assert!(got.ties.touches.is_empty(), "{from:e}, {up:e}: {got:?}");
        let named = |kind| {
            matches!(
                kind,
                UnreadTie::FaceFaceNotOneTouch | UnreadTie::FaceFaceEndUnrecorded
            )
        };
        assert!(
            !got.unread.iter().any(|&(_, _, kind)| named(kind)),
            "{from:e}, {up:e}: {got:?}"
        );
        let escalated = |f: &ValidationError| matches!(f, ValidationError::CensusEscalated { .. });
        assert!(got.sides.iter().any(escalated), "{from:e}, {up:e}: {got:?}");
    }
}

/// **Each pair that touches along no straight line refuses by what it is**
/// ([`crate::boolean::touch_line_at_rest`]): a ball on a cube's top and two
/// rods crossed, at a point; a ball seated in a cone, and one in a sleeve of its
/// own radius, along a curve; and the
/// cube a tenth off the post, which is no touch. Red where one takes
/// another's name.
#[test]
fn each_other_touch_refuses_by_its_own_name() {
    use crate::test_support_fixtures::{cone_cap, sphere_cap};
    let tol = Tol::witness();
    let of = |body: &Body<f64>, kind: geom::SurfaceKind| {
        (body.faces.keys())
            .find(|&f| body.face_surface(f).unwrap().kind() == kind)
            .unwrap()
    };
    let moved = |body: &Body<f64>, by: Vec3<f64>| {
        let map = geom_core::Affine3::translation(by);
        crate::transform_rigid(body, &geom_core::test_support::rigid(&map, tol)).unwrap()
    };
    let names = |body: &Body<f64>, faces| {
        let got = read(body, faces, &[]);
        assert!(got.ties.touches.is_empty(), "{got:?}");
        got.unread.iter().map(|u| u.2).collect::<Vec<_>>()
    };
    // The ball's south pole on the cube's top.
    let ball = sphere_cap(0.5, tol).0;
    let mut on_top = mapped_cube::<f64>(|u, v, w| Point3::new(u - 0.5, v - 0.5, w - 2.0), tol);
    let top = (on_top.faces.keys())
        .find(|&f| {
            crate::face_normal::face_outward_normal(&on_top, f).is_some_and(|m| m.vec().z > 0.5)
        })
        .unwrap();
    put_in(&mut on_top, &ball);
    let sphere = of(&on_top, geom::SurfaceKind::Sphere);
    assert_eq!(names(&on_top, [sphere, top]), [UnreadTie::FaceFacePoint]);
    // The ball in a cone of half-angle 0.6, its centre `1 / sin 0.6` up.
    let mut seat = cone_cap(0.6, 3.0, tol).0;
    put_in(
        &mut seat,
        &moved(&ball, Vec3::unit_z() * (1.0 / 0.6_f64.sin())),
    );
    let faces = [geom::SurfaceKind::Cone, geom::SurfaceKind::Sphere].map(|k| of(&seat, k));
    assert_eq!(names(&seat, faces), [UnreadTie::FaceFaceCurvedLocus]);
    // The ball in a post of its own radius, touching it round its equator.
    let mut sleeve = crate::tier3_tests::half_disc(1.0, 3.0, (0.0, 0.0, -1.5), false, tol);
    put_in(&mut sleeve, &ball);
    let faces = [geom::SurfaceKind::Cylinder, geom::SurfaceKind::Sphere].map(|k| of(&sleeve, k));
    assert_eq!(names(&sleeve, faces), [UnreadTie::FaceFaceCurvedLocus]);
    // Two half discs' walls on skew axes, tangent at a point.
    let mut crossed = crate::tier3_tests::half_disc(R, 1.0, (0.0, 0.0, -0.5), false, tol);
    let own = of(&crossed, geom::SurfaceKind::Cylinder);
    let turn = geom_core::Affine3::rotation_about_axis;
    let half = core::f64::consts::PI;
    let map = turn(Point3::origin(), Vec3::unit_y(), 1.2)
        * turn(Point3::new(0.0, R, 0.0), Vec3::unit_x(), half);
    let other =
        crate::transform_rigid(&crossed, &geom_core::test_support::rigid(&map, tol)).unwrap();
    put_in(&mut crossed, &other);
    let theirs = (crossed.faces.keys())
        .find(|&f| {
            f != own && crossed.face_surface(f).unwrap().kind() == geom::SurfaceKind::Cylinder
        })
        .unwrap();
    assert_eq!(names(&crossed, [own, theirs]), [UnreadTie::FaceFacePoint]);
    // The cube a tenth off along its normal.
    let mut off = crate::tier3_tests::half_disc(R, 1.0, (0.0, 0.0, 0.0), false, tol);
    let wall = of(&off, geom::SurfaceKind::Cylinder);
    put_in(
        &mut off,
        &mapped_cube::<f64>(|u, v, w| Point3::new(v - 0.5, R + 0.1 + u, w), tol),
    );
    let near = (off.faces.keys())
        .find(|&f| {
            crate::face_normal::face_outward_normal(&off, f).is_some_and(|m| m.vec().y < -0.5)
                && shell_of(&off, f) != shell_of(&off, wall)
        })
        .unwrap();
    assert_eq!(names(&off, [wall, near]), [UnreadTie::FaceFaceUnread]);
}

/// **Only two carriers that meet nowhere but along the line are tied by it**
/// ([`crate::rest_facts::meet_along_one_line`]). Red where a cone is, which can
/// cross a cylinder it is tangent to along a ruling further round.
#[test]
fn a_touch_line_ties_a_cylinder_to_a_plane_or_a_cylinder_alone() {
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let tol = Tol::witness();
    let radius = geom::Radius::fixture(1.0, tol);
    let plane = geom::Surface::Plane { frame };
    let rod = geom::Surface::Cylinder { frame, radius };
    let ball = geom::Surface::Sphere { frame, radius };
    let (cone, face) = crate::test_support_fixtures::cone_cap(0.6, 3.0, tol);
    let cone = cone.face_surface(face).unwrap().clone();
    let all = [&plane, &rod, &ball, &cone];
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate() {
            let want = matches!((i, j), (1, 0 | 1) | (0, 1));
            let got = crate::rest_facts::meet_along_one_line(a, b);
            assert_eq!(got, want, "{:?} and {:?}", a.kind(), b.kind());
        }
    }
}

/// **The question asks the search nothing of the two faces a touch line
/// ties**: the post's wall and the cube's near face alone, inside a budget
/// that holds the pairs the reading beside the line takes and few more. Red
/// where the pair is offered to the search for a crossing, which the line
/// itself answers as a coincidence.
#[test]
fn a_touch_lines_two_faces_are_read_within_a_small_budget() {
    use crate::clearance::{Budgets, Embedding, GATE_BUDGETS, embedded};
    let (mut body, faces, ends) = stand(-0.5);
    on_shared_caps(&mut body, faces[0]);
    for body in [&body, &turned(&body)] {
        let ties = read(body, faces, &ends).ties;
        let mut facts = crate::Geometric::fixture(body).facts().clone();
        facts.keep_record_ties(body, ties, band());
        let of = crate::Geometric::new(body, std::sync::Arc::new(facts));
        let budgets = Budgets {
            max_cell_pairs: 2048,
            ..GATE_BUDGETS
        };
        let got = embedded(&of, faces.to_vec(), band(), budgets);
        assert!(matches!(got.verdict, Embedding::Embedded), "{got:?}");
    }
}

/// **A rod inside a solid rod, their walls touching along a ruling, does not
/// finish**, though the question reads the two walls apart beside the line
/// ([`crate::injective`]'s `touch_clears`), as they are: the smaller's
/// material is inside the larger's. Three refuse it, each asked here by
/// itself: tier 3 for its two outer shells, the record's confirm for material
/// on both sides at the line, and the link at each of the line's ends. Red
/// where one of the three takes the reading beside the line for the
/// material's.
#[test]
fn a_rod_nested_in_a_solid_rod_does_not_finish() {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(R, 1.0, (0.0, 0.0, 0.0), false, tol);
    let post: BTreeSet<FaceKey> = body.faces.keys().collect();
    // Tangent from inside at the azimuth π/2.
    let inner = crate::tier3_tests::half_disc(0.5 * R, 1.0, (0.0, 0.5 * R, 0.0), false, tol);
    put_in(&mut body, &inner);
    let wall = |own: bool| {
        (body.faces.keys())
            .find(|f| {
                post.contains(f) == own
                    && matches!(body.face_surface(*f), Ok(geom::Surface::Cylinder { .. }))
            })
            .unwrap()
    };
    let walls = [wall(true), wall(false)];
    let arc_at = |f: FaceKey, z: f64| {
        let on = |v: VertexKey| (body.points[body.vertices[v].point].z - z).abs() < 1e-9;
        (body.edges.keys())
            .find(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                on(a) && on(b) && super::ties::bounds_face(&body, e, f)
            })
            .unwrap()
    };
    let ends = [0.0, 1.0].map(|z| {
        let [a, b] = walls.map(|f| arc_at(f, z));
        (crate::Cell::Edge(a), crate::Cell::Edge(b))
    });
    let held = records(&body, walls, &ends);
    let mut found = Vec::new();
    super::confirm_face_pair(
        &body,
        &snapshot(&body),
        (walls[0], walls[1]),
        (band(), None),
        Reading::Sides,
        &mut found,
    );
    assert!(
        matches!(found[..], [ValidationError::MaterialOnBothSides { .. }]),
        "the confirm: {found:?}"
    );
    let got = self_ties(&body, &held, false, band());
    let undecided =
        |f: &ValidationError| matches!(f, ValidationError::BoundaryCrossesItselfUndecided { .. });
    assert_eq!(got.sides.len(), 2, "the link at each end: {got:?}");
    assert!(got.sides.iter().all(undecided), "{got:?}");
    let refused = crate::finish(crate::Built::of(body).recording(held), tol).unwrap_err();
    assert!(
        matches!(
            refused.as_slice(),
            [ValidationError::SolidOuterShells { outer: 2, .. }]
        ),
        "the finish: {refused:?}"
    );
}
