//! **The gate confirms a recorded line edge lying in a face along the
//! edge, its sides included** (`census::confirm_edge_face`, C3's curve
//! touch and D1's one check at every contact). Each pose is two solids
//! grafted side by side with the records of the touch written by hand:
//! one's edge along `z` lying in the other's face, a cylinder or a plane,
//! and its two ends in that face.
//!
//! - Material on the face's far side: the gate finishes the body.
//! - Material overlapping the face's: `TouchInterference`.
//! - A wall in the band of the face over its whole run:
//!   `FaceThroughEdgeWedgeUndecided`.
//! - An end no record bounds, on a curved face:
//!   `UnrecordedContact(EdgeFaceOverlap)`.
//! - The edge outside the face: a stale record.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::line_contact_support::{circle, rect, tol};

use geom_core::{Band, Point3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::test_support::{corners, extruded};
use topo::{Body, Built, Cell, CensusContact, EdgeKey, FaceKey, ValidationError, VertexKey};

/// `loops` extruded over `z ∈ [z0, z0 + h]`.
fn over(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> Body<f64> {
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    extruded(plane, loops, h, tol())
}

/// A piece over the middle of its host: `[0.2, 0.8]` of `[0, 1]`.
fn piece(section: ProfileLoop<f64>) -> Body<f64> {
    over(vec![section], 0.2, 0.6)
}

/// `host` and `piece` grafted, the piece's edge along `z` at `(x, 0)`,
/// its ends, and the face of the host that holds the line.
struct Pose {
    body: Body<f64>,
    edge: EdgeKey,
    ends: [VertexKey; 2],
    face: FaceKey,
}

fn posed(host: &Body<f64>, piece: &Body<f64>, x: f64) -> Pose {
    let mut body = host.clone();
    topo::graft_disjoint(&mut body, piece).unwrap();
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on = |p: Point3<f64>| (p.x - x).abs() < 1e-6 && p.y.abs() < 1e-6;
    let pieces: Vec<_> = body
        .edges()
        .filter_map(|(e, _)| Some((e, body.edge_vertices(e)?)))
        .filter(|&(_, (a, b))| {
            let (p, q) = (at(a), at(b));
            on(p) && on(q) && (p.z - q.z).abs() > 0.5 && (p.z - q.z).abs() < 0.7
        })
        .collect();
    let [(edge, (a, b))] = pieces[..] else {
        panic!("one edge of the piece on the line: {pieces:?}");
    };
    // The host is grafted into, so its faces keep their keys: the one the
    // line runs inside.
    let mid = Point3::new(x, 0.0, 0.5);
    let faces: Vec<FaceKey> = host
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let held = topo::test_support::face_holds(host, f, mid, Band::linear(tol()).unwrap());
            matches!(held, Ok(Some(topo::FaceContainment::In)))
        })
        .collect();
    let [face] = faces[..] else {
        panic!("one face of the host holds the line: {faces:?}");
    };
    Pose {
        body,
        edge,
        ends: [a, b],
        face,
    }
}

/// What the gate finds of `pose`, handed the line's record and `ends` of
/// its two end records.
fn gate(pose: &Pose, ends: usize) -> Vec<ValidationError> {
    let line = (Cell::Edge(pose.edge), Cell::Face(pose.face));
    let rests = pose
        .ends
        .iter()
        .take(ends)
        .map(|&v| (Cell::Vertex(v), Cell::Face(pose.face)));
    let records = topo::test_support::records(&pose.body, core::iter::once(line).chain(rests));
    match topo::finish(Built::of(pose.body.clone()).recording(records), tol()) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.as_slice().to_vec(),
    }
}

/// The unit rod, its seams at `±y`.
fn rod() -> Body<f64> {
    over(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0)
}

/// The plate below `y = 0`.
fn plate() -> Body<f64> {
    over(vec![rect(-2.0, -1.0, 2.0, 0.0)], 0.0, 1.0)
}

/// The block with a bore of radius `r` about the origin, its seams at
/// `±y`.
fn bore(r: f64) -> Body<f64> {
    let block = rect(-2.0, -2.0, 2.0, 2.0);
    over(vec![block, circle((0.0, 0.0), r, PI / 2.0)], 0.0, 1.0)
}

fn prism(section: &[(f64, f64)]) -> Body<f64> {
    piece(bulge_loop(corners(section)))
}

/// One pose of a touch: its name, the host, the piece, and the `x` its
/// edge lies at.
type Row = (&'static str, Body<f64>, Body<f64>, f64);

/// The gate finishes each pose: the piece's material lies clear of the
/// host's.
fn rests(rows: impl IntoIterator<Item = Row>) {
    for (what, host, piece, x) in rows {
        let found = gate(&posed(&host, &piece, x), 2);
        assert!(found.is_empty(), "{what}: {found:?}");
    }
}

#[test]
fn material_clear_of_a_rod_finishes() {
    rests([
        (
            "a rod's seam on a rod",
            rod(),
            piece(circle((1.5, 0.0), 0.5, 0.0)),
            1.0,
        ),
        (
            "a prism's edge on a rod",
            rod(),
            prism(&[(1.0, 0.0), (1.5, -0.3), (1.5, 0.3)]),
            1.0,
        ),
        (
            "a box's face tangent to a rod",
            rod(),
            prism(&[(1.0, 0.0), (1.5, 0.0), (1.5, 0.5), (1.0, 0.5)]),
            1.0,
        ),
    ]);
}

#[test]
fn material_clear_of_a_bore_finishes() {
    rests([(
        "a rod's seam on a bore",
        bore(1.0),
        piece(circle((0.5, 0.0), 0.5, 0.0)),
        1.0,
    )]);
}

#[test]
fn material_clear_of_a_plate_finishes() {
    rests([
        (
            "a rod's seam on a plate",
            plate(),
            piece(circle((0.0, 0.5), 0.5, PI / 2.0)),
            0.0,
        ),
        (
            "a prism's edge on a plate",
            plate(),
            prism(&[(0.0, 0.0), (0.5, 0.5), (-0.5, 0.5)]),
            0.0,
        ),
    ]);
}

/// The gate refuses each pose on its line alone: the piece's material
/// overlaps the host's beside it.
fn overlaps(rows: impl IntoIterator<Item = Row>) {
    for (what, host, piece, x) in rows {
        let pose = posed(&host, &piece, x);
        let found = gate(&pose, 2);
        assert!(
            matches!(
                found[..],
                [ValidationError::TouchInterference { a: Cell::Edge(edge), b: Cell::Face(face), .. }]
                    if (edge, face) == (pose.edge, pose.face)
            ),
            "{what}: {found:?}"
        );
    }
}

#[test]
fn material_overlapping_a_rod_refuses() {
    overlaps([
        (
            "a rod inside a rod",
            rod(),
            piece(circle((0.5, 0.0), 0.5, 0.0)),
            1.0,
        ),
        (
            "a prism inside a rod",
            rod(),
            prism(&[(1.0, 0.0), (0.5, 0.3), (0.5, -0.3)]),
            1.0,
        ),
        (
            "a prism astride a rod's wall",
            rod(),
            prism(&[(1.0, 0.0), (1.5, 0.2), (0.7, 0.4)]),
            1.0,
        ),
    ]);
}

#[test]
fn material_overlapping_a_bore_refuses() {
    overlaps([
        (
            "a rod wider than its bore",
            bore(1.0),
            piece(circle((-0.1, 0.0), 1.1, 0.0)),
            1.0,
        ),
        (
            "a rod in a bore's wall",
            bore(1.0),
            piece(circle((1.3, 0.0), 0.3, 0.0)),
            1.0,
        ),
    ]);
}

#[test]
fn material_overlapping_a_plate_refuses() {
    overlaps([
        (
            "a rod under a plate's face",
            plate(),
            piece(circle((0.0, -0.25), 0.25, PI / 2.0)),
            0.0,
        ),
        (
            "a prism dipping under a plate's face",
            plate(),
            prism(&[(0.0, 0.0), (0.5, -0.2), (0.5, 0.5)]),
            0.0,
        ),
    ]);
}

/// A rod a few bands narrower than its bore hugs it all the way round,
/// and a prism's face leaning a few bands off the plate runs along it: in
/// neither is the side the material lies on decided.
#[test]
fn a_wall_grazing_the_face_in_band_refuses_undecided() {
    let band = Band::linear(tol()).unwrap();
    let graze = (band.zero() * band.escalate()).sqrt();
    for (what, host, piece, x) in [
        (
            "a rod in a bore of its own radius",
            bore(1.0 + graze),
            piece(circle((graze, 0.0), 1.0, 0.0)),
            1.0 + graze,
        ),
        (
            "a prism's face along a plate",
            plate(),
            prism(&[(0.0, 0.0), (1.0, graze), (0.5, 0.5)]),
            0.0,
        ),
    ] {
        let pose = posed(&host, &piece, x);
        let found = gate(&pose, 2);
        assert!(
            matches!(
                found[..],
                [ValidationError::FaceThroughEdgeWedgeUndecided { edge, face, .. }]
                    if (edge, face) == (pose.edge, pose.face)
            ),
            "{what}: {found:?}"
        );
    }
}

#[test]
fn an_end_no_record_bounds_refuses_the_overlap_unrecorded() {
    let pose = posed(&rod(), &piece(circle((1.5, 0.0), 0.5, 0.0)), 1.0);
    for ends in [0, 1] {
        let found = gate(&pose, ends);
        assert!(
            matches!(
                found[..],
                [ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeFaceOverlap { edge, face },
                    ..
                }] if (edge, face) == (pose.edge, pose.face)
            ),
            "{ends} of the ends recorded: {found:?}"
        );
    }
}

/// The rod's other wall piece lies on the same carrier and holds no part
/// of the line; the record naming it is stale.
#[test]
fn a_line_outside_the_face_is_stale() {
    let mut pose = posed(&rod(), &piece(circle((1.5, 0.0), 0.5, 0.0)), 1.0);
    let holds = pose.face;
    pose.face = rod()
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            f != holds
                && matches!(
                    pose.body.face_surface(f),
                    Ok(geom::Surface::Cylinder { .. })
                )
        })
        .expect("the rod's wall is two faces");
    let found = gate(&pose, 0);
    assert!(
        matches!(found[..], [ValidationError::StaleContactDeclaration { .. }]),
        "{found:?}"
    );
}
