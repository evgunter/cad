//! **A face whose chorded loops do not bound it refuses**
//! `ChordedLoopsDoNotBoundFace`, on each lane that fills by even-odd:
//! a ring smaller than the sag of a chord beside it lands outside the
//! polygon it is nested in, and the fill would mesh its inside as face
//! (`region::classify_faces`). A finer δ chords the curves closer, and
//! the same body meshes.
//!
//! * **planar** — a disc plate with a hole in the lens of a rim chord,
//!   and one with a hole in the lens of a crescent hole's concave arc;
//! * **chart** — a cone less a small pocket in the lens of a rim chord,
//!   in the cone's development.
//!
//! The same holes placed clear of every lens mesh at every δ.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use mesh::TessellateError;
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use topo::Body;

/// The coarse δs at which the rim of a unit circle takes 8 chords.
const COARSE: [f64; 3] = [1e9, 1.0, 0.1];

/// `loops` in the xy sketch plane, extruded 0.1.
fn plate(loops: Vec<ProfileLoop<f64>>) -> Body<f64> {
    let vp = Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .expect("the plate validates");
    let extrusion = sweep::Extrusion::Distance {
        depth: 0.1,
        side: sweep::ExtrudeSide::Along,
    };
    sweep::extrude(&vp, extrusion, Tol::witness())
        .expect("the plate extrudes")
        .body
        .into_body()
}

/// The unit circle, as two half-turn arcs.
fn disc() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(1.0, 0.0), 1.0),
        (Point2::new(-1.0, 0.0), 1.0),
    ])
}

/// A circle of radius `r` about `(cx, cy)`, wound as a hole.
fn hole(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx + r, cy), -1.0),
        (Point2::new(cx - r, cy), -1.0),
    ])
}

/// The unit disc with a hole of radius 0.01 centred `at` from the axis
/// at azimuth 22.5°, the middle of the rim's first chord at [`COARSE`]
/// (whose octagon passes 0.924 from the axis there).
fn disc_with_hole_at(at: f64) -> Body<f64> {
    let a = 22.5f64.to_radians();
    plate(vec![disc(), hole(at * a.cos(), at * a.sin(), 0.01)])
}

fn refusing_face(body: &Body<f64>, delta: f64) -> topo::FaceKey {
    match mesh::tessellate(body, delta, Tol::witness()) {
        Err(TessellateError::ChordedLoopsDoNotBoundFace { face }) => face,
        other => panic!("δ {delta}: wanted ChordedLoopsDoNotBoundFace, got {other:?}"),
    }
}

fn meshes_closed(body: &Body<f64>, delta: f64, what: &str) {
    let mesh = mesh::tessellate(body, delta, Tol::witness())
        .unwrap_or_else(|e| panic!("{what} at δ {delta}: tessellate refused {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what} at δ {delta}: the mesh is not closed and wound"
    );
}

/// **The hole 0.97 from the axis lies wholly outside the rim's octagon**
/// at [`COARSE`], and refuses on a planar face; at δ 0.01 the rim takes
/// 24 chords that clear it and the plate meshes closed. Without the
/// refusal the answer is `Ok` with the hole filled and its wall meshed,
/// which `check_mesh` reads `MismatchedWinding`.
#[test]
fn a_hole_in_a_rim_chords_lens_refuses_until_delta_rounds_the_rim() {
    let body = disc_with_hole_at(0.97);
    for delta in COARSE {
        let face = refusing_face(&body, delta);
        assert!(
            matches!(body.face_surface(face), Ok(Surface::Plane { .. })),
            "δ {delta}: the refusing face {face:?} is not one of the plate's planar faces"
        );
    }
    meshes_closed(&body, 0.01, "the hole in the lens");
}

/// **The same hole inside the octagon meshes at every δ**: centred 0.90
/// from the axis its polygon nests in the rim's, so every side has the
/// fill on the face's hand.
#[test]
fn a_hole_inside_the_rims_polygon_meshes() {
    let body = disc_with_hole_at(0.90);
    for delta in [1e9, 1.0, 0.1, 0.01] {
        meshes_closed(&body, delta, "the hole inside the octagon");
    }
}

/// **A hole inside another hole's chords refuses.** A crescent hole
/// between two arcs from (−0.3, 0) to (0.3, 0), sagging 0.3 and 0.15:
/// at δ 1e9 the shallow (concave) arc takes 3 chords, the middle one at
/// y −0.1322 where the arc is at −0.15. A hole of radius 0.004 centred
/// at (0, −0.141) is material's hole between the two, inside the
/// crescent's polygon: the fill marks the crescent's inside out and the
/// small hole's back in. The refusal needs no outer loop to misplace
/// the ring, which is the case a nesting check against the outer loop
/// alone would miss. Without the small hole the crescent plate meshes
/// closed at that δ; at δ 0.001 the concave arc is chorded clear of the
/// small hole and both mesh.
#[test]
fn a_hole_in_a_concave_arcs_lens_refuses() {
    let crescent = || {
        bulge_loop(vec![
            (Point2::new(-0.3, 0.0), 1.0),
            (Point2::new(0.3, 0.0), -0.5),
        ])
    };
    let alone = plate(vec![disc(), crescent()]);
    meshes_closed(&alone, 1e9, "the crescent alone");
    let body = plate(vec![disc(), crescent(), hole(0.0, -0.141, 0.004)]);
    let face = refusing_face(&body, 1e9);
    assert!(
        matches!(body.face_surface(face), Ok(Surface::Plane { .. })),
        "the refusing face {face:?} is not one of the plate's planar faces"
    );
    meshes_closed(&body, 0.001, "the hole in the crescent's lens");
}

/// The cone of base radius 0.5 and height 1.5 (half-angle 18.4°), its
/// axis along (1, 1, 1)/√3, so that every face of an axis-aligned brick
/// cuts it in an ellipse (each makes 35.3° with the axis). Returns the
/// body, its apex and the unit axis.
fn tilted_cone() -> (Body<f64>, Point3<f64>, Vec3<f64>) {
    let k = 1.0 / 3f64.sqrt();
    let axis = Vec3::new(k, k, k);
    let u = Vec3::new(
        core::f64::consts::FRAC_1_SQRT_2,
        -core::f64::consts::FRAC_1_SQRT_2,
        0.0,
    );
    let frame = RigidMotion::squared(Point3::origin(), u.cross(axis), u);
    let triangle = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(0.5, 0.0),
        Point2::new(0.0, 1.5),
    ]);
    let vp = Profile::new(SketchPlane::from_frame(frame), vec![triangle])
        .validate(Tol::witness())
        .expect("the cone's profile validates");
    let about = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let body = sweep::revolve(&vp, about, sweep::Revolution::Full, Tol::witness())
        .expect("the cone revolves")
        .body
        .into_body();
    (body, Point3::new(1.5 * k, 1.5 * k, 1.5 * k), axis)
}

/// [`tilted_cone`] less a cube of side 0.004 centred on the cone `t` up
/// the slant from the rim, at the azimuth of the middle of the rim's
/// first chord at δ 1e9 (read off that mesh, 8 chords).
fn pocketed_cone(t: f64) -> Body<f64> {
    let (cone, apex, axis) = tilted_cone();
    let mesh = mesh::tessellate(&cone, 1e9, Tol::witness()).expect("the cone meshes");
    let height = |p: &Point3<f64>| p.x * axis.x + p.y * axis.y + p.z * axis.z;
    let rim: Vec<Point3<f64>> = mesh
        .boundaries
        .iter()
        .map(|b| {
            b.points
                .iter()
                .map(|&i| mesh.positions[i as usize])
                .collect::<Vec<_>>()
        })
        .find(|pts| pts.len() > 2 && pts.iter().all(|p| height(p).abs() < 1e-9))
        .expect("the cone's rim");
    assert_eq!(rim.len(), 9, "the rim's chord points at δ 1e9");
    let mid = (rim[0] - Point3::origin() + (rim[1] - Point3::origin())) * 0.5;
    let on_rim = Point3::origin() + mid * (0.5 / mid.norm());
    let slant = (0.5f64 * 0.5 + 1.5 * 1.5).sqrt();
    let c = on_rim + (apex - on_rim) * (t / slant);
    let h = 0.002;
    let cube = sweep::test_support::brick::<f64>(
        (c.x - h, c.x + h),
        (c.y - h, c.y + h),
        (c.z - h, c.z + h),
        Tol::witness(),
    );
    let fin = |what, b| topo::test_support::finished(what, b, Tol::witness());
    topo::boolean_op_with(
        topo::BooleanOp::Subtract,
        &fin("the cone", cone),
        &fin("the cube", cube),
        topo::SweepStrategy::Realized,
        Tol::witness(),
    )
    .expect("the pocket subtracts")
    .body()
    .expect("the pocketed cone is not empty")
    .body
    .clone()
    .into_body()
}

/// **A pocket in the lens of a cone's rim chord refuses on the chart
/// lane.** In the cone's development the rim is an arc of radius 1.58,
/// whose 8 chords sag 0.012; a pocket 0.005 up the slant at a chord's
/// middle lies wholly in that lens, outside the cone face's chorded
/// outer loop. At δ 0.01 the rim is chorded clear of it and the body
/// meshes closed.
#[test]
fn a_pocket_in_a_cone_rim_chords_lens_refuses_until_delta_rounds_the_rim() {
    let body = pocketed_cone(0.005);
    for delta in COARSE {
        let face = refusing_face(&body, delta);
        assert!(
            matches!(body.face_surface(face), Ok(Surface::Cone { .. })),
            "δ {delta}: the refusing face {face:?} is not the cone"
        );
    }
    meshes_closed(&body, 0.01, "the pocket in the lens");
}

/// **The same pocket 0.3 up the slant meshes at δ 1e9**: it lies inside
/// the cone face's chorded outer loop in the development.
#[test]
fn a_pocket_clear_of_the_cone_rim_chords_lens_meshes() {
    meshes_closed(&pocketed_cone(0.3), 1e9, "the pocket clear of the lens");
}
