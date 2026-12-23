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
use crate::mate2_common::boolean_body;

use geom_core::{Band, Point2, Point3, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::Revolution;
use sweep::test_support::{corners, extruded, prism_on, revolved_about_y, sketch_from_axes};
use topo::{
    AtRestBody, Bar, Body, Built, Cell, CensusContact, EdgeKey, FaceKey, NotFinished,
    ValidationError, VertexKey,
};

/// `loops` extruded over `z ∈ [z0, z0 + h]`.
fn over(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> Body<f64> {
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    extruded(plane, loops, h, tol())
}

/// A piece over the middle of its host: `[0.2, 0.8]` of `[0, 1]`.
fn piece(section: ProfileLoop<f64>) -> Body<f64> {
    over(vec![section], 0.2, 0.6)
}

/// `host` and a piece grafted, the piece's edge on the line, its ends,
/// and the face of the host that holds the line.
struct Pose {
    body: Body<f64>,
    edge: EdgeKey,
    ends: [VertexKey; 2],
    face: FaceKey,
}

/// `piece`'s edge along `z` at `(x, 0)` in a face of `host`.
fn posed(host: &Body<f64>, piece: &Body<f64>, x: f64) -> Pose {
    posed_along(host, piece, [0.2, 0.8].map(|z| Point3::new(x, 0.0, z)))
}

/// `piece`'s edge between the points `line` in a face of `host`.
fn posed_along(host: &Body<f64>, piece: &Body<f64>, line: [Point3<f64>; 2]) -> Pose {
    let mut body = host.clone();
    topo::graft_disjoint(&mut body, piece).unwrap();
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on = |a, b| {
        [a, b]
            .into_iter()
            .zip(line)
            .all(|(v, p)| (at(v) - p).norm() < 1e-6)
    };
    let pieces: Vec<_> = body
        .edges()
        .filter_map(|(e, _)| Some((e, body.edge_vertices(e)?)))
        .filter(|&(_, (a, b))| on(a, b) || on(b, a))
        .collect();
    let [(edge, (a, b))] = pieces[..] else {
        panic!("one edge of the piece on the line: {pieces:?}");
    };
    // The host is grafted into, so its faces keep their keys.
    let mid = line[0] + (line[1] - line[0]) * 0.5;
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
    match finished(pose, ends) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.as_slice().to_vec(),
    }
}

/// [`gate`]'s body, where it finishes.
fn finished(pose: &Pose, ends: usize) -> Result<AtRestBody<f64>, NotFinished> {
    let line = (Cell::Edge(pose.edge), Cell::Face(pose.face));
    let rests = pose
        .ends
        .iter()
        .take(ends)
        .map(|&v| (Cell::Vertex(v), Cell::Face(pose.face)));
    let records = topo::test_support::records(&pose.body, core::iter::once(line).chain(rests));
    topo::finish(Built::of(pose.body.clone()).recording(records), tol())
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

/// The frustum about `y` from radius 1 at `y = 0` to `0.5` at `y = 2`,
/// with a prism of `section` whose edge is its ruling at azimuth 0.7
/// between `y = 0.5` and `y = 1.5`: the section's `x` runs round the
/// cone and its `y` into it.
fn on_a_cone(section: &[(f64, f64)]) -> Pose {
    let profile = [(0.0, 0.0), (1.0, 0.0), (0.5, 2.0), (0.0, 2.0)];
    let cone = revolved_about_y(
        profile.map(|(r, y)| (Point2::new(r, y), 0.0)).to_vec(),
        Revolution::Full,
        tol(),
    );
    let (sin, cos) = 0.7_f64.sin_cos();
    let turn = |p: Vec3<f64>| Vec3::new(p.x * cos + p.z * sin, p.y, p.z * cos - p.x * sin);
    let [top, foot] =
        [(0.625, 1.5), (0.875, 0.5)].map(|(r, y)| Point3::origin() + turn(Vec3::new(r, y, 0.0)));
    let inward = turn(Vec3::new(-2.0, -0.5, 0.0)).normalize();
    let round = turn(Vec3::unit_z());
    // The sketch's normal, `round × inward`, runs down the ruling.
    let plane = sketch_from_axes(top, round, inward, tol());
    let prism = prism_on(plane, corners(section), (top - foot).norm(), tol());
    posed_along(&cone, &prism, [top, foot])
}

/// Where neither wall is tangent to the cone each is read by its lean:
/// clear outside it, overlapping inside it. A wall tangent to it is on a
/// pair of carriers no lane reads the side of, so the record is held on
/// its citation and the body stands at tier 3
/// (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`).
#[test]
fn a_line_along_a_cones_ruling_reads_its_walls_lean() {
    let bar = |pose: &Pose| finished(pose, 2).map(|body| body.bar());
    let outside = on_a_cone(&[(0.0, 0.0), (-0.3, -0.3), (0.3, -0.3)]);
    assert_eq!(bar(&outside).ok(), Some(Bar::Tier3Prime), "outside");
    let inside = gate(&on_a_cone(&[(0.0, 0.0), (0.2, 0.2), (-0.2, 0.2)]), 2);
    assert!(
        matches!(inside[..], [ValidationError::TouchInterference { .. }]),
        "inside: {inside:?}"
    );
    let tangent = on_a_cone(&[(0.0, 0.0), (0.0, -0.3), (0.3, -0.3), (0.3, 0.0)]);
    assert_eq!(bar(&tangent).ok(), Some(Bar::Tier3), "a tangent wall");
}

/// **A line record is carried across a cut that divides its face**: a
/// wedge stands on its edge along the whole face, and a tunnel whose ridge
/// reaches the face beside it parts the face in two along the ridge. The
/// wedge's edge is in one of the two, which its record names after.
///
/// `stand` and `ridge` are the two tips, each with the outward normal.
fn a_dividing_cut_carries_the_line(
    what: &str,
    host: Body<f64>,
    [stand, ridge]: [((f64, f64), (f64, f64)); 2],
) {
    let at_rest = |body| topo::test_support::finished("an operand", body, tol());
    // Wedge and tunnel run past the host at both ends. Each is a triangle
    // with its tip on the face and its base `along` the outward normal.
    let triangle = |tip: (f64, f64), normal: (f64, f64), along: f64| {
        let base = |side: f64| {
            (
                tip.0 + along * normal.0 - side * normal.1,
                tip.1 + along * normal.1 + side * normal.0,
            )
        };
        let side = 0.2 * along.signum();
        let section = [tip, base(-side), base(side)];
        at_rest(over(vec![bulge_loop(corners(&section))], -0.5, 2.0))
    };
    let wedge = triangle(stand.0, stand.1, 0.5);
    let both = boolean_body(topo::union(&at_rest(host), &wedge, tol()).unwrap());
    assert_eq!(both.contacts().edge_face().count(), 1, "{what}: standing");
    let tunnel = triangle(ridge.0, ridge.1, -0.5);
    let cut = topo::subtract(&both.body, &tunnel, tol())
        .unwrap_or_else(|e| panic!("{what}: the cut builds: {e:?}"));
    let cut = boolean_body(cut);
    assert_eq!(cut.body.solids().count(), 2, "{what}");
    assert_eq!(cut.contacts().edge_face().count(), 1, "{what}: carried");
}

#[test]
fn a_cut_dividing_a_plates_face_carries_the_line() {
    let up = (0.0, 1.0);
    a_dividing_cut_carries_the_line("a plate", plate(), [((1.0, 0.0), up), ((-1.0, 0.0), up)]);
}

#[test]
fn a_cut_dividing_a_rods_wall_carries_the_line() {
    let turned = |angle: f64| (angle.cos(), angle.sin());
    let tips = [0.6, -0.6].map(|angle| (turned(angle), turned(angle)));
    a_dividing_cut_carries_the_line("a rod", rod(), tips);
}
