//! **A face whose chorded loops do not bound it refuses**
//! `ChordedLoopsDoNotBoundFace`, on each lane that fills by even-odd:
//! a ring smaller than the sag of a chord beside it lands outside the
//! polygon it is nested in, and the fill would mesh its inside as face
//! (`region::require_fill_bounds_face`). A finer δ chords the curves closer, and
//! the same body meshes.
//!
//! * **planar** — a disc plate with a hole in the lens of a rim chord,
//!   and one with a hole in the lens of a crescent hole's concave arc;
//! * **chart** — a cone less a small pocket in the lens of a rim chord,
//!   in the cone's development, and a cylinder cut obliquely less one in
//!   the lens of a chord of the cut rim, a sinusoid in its chart. A rim
//!   square to a cylinder's axis is a line of its chart, whose chords
//!   have no lens there.
//!
//! The same holes placed clear of every lens mesh at every δ the rows
//! run.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use geom::Surface;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use mesh::TessellateError;
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};

/// The coarse δs at which the rim of a unit circle takes 8 chords.
const COARSE: [f64; 3] = [1e9, 1.0, 0.1];

/// `loops` in the xy sketch plane, extruded 0.1.
fn plate(loops: Vec<ProfileLoop<f64>>) -> topo::AtRestBody<f64> {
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
fn disc_with_hole_at(at: f64) -> topo::AtRestBody<f64> {
    let a = 22.5f64.to_radians();
    plate(vec![disc(), hole(at * a.cos(), at * a.sin(), 0.01)])
}

fn refusing_face(body: &topo::AtRestBody<f64>, delta: f64) -> topo::FaceKey {
    match mesh::tessellate(body, delta, Tol::witness()) {
        Err(TessellateError::ChordedLoopsDoNotBoundFace { face }) => face,
        other => panic!("δ {delta}: wanted ChordedLoopsDoNotBoundFace, got {other:?}"),
    }
}

fn meshes_closed(body: &topo::AtRestBody<f64>, delta: f64, what: &str) {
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

/// The unit axis (1, 1, 1)/√3: every face of an axis-aligned brick
/// makes 35.3° with it.
fn axis() -> Vec3<f64> {
    let k = 1.0 / 3f64.sqrt();
    Vec3::new(k, k, k)
}

/// The profile `corners` (in a sketch plane whose `v` is [`axis`],
/// through the origin) revolved a full turn about [`axis`].
fn tilted_revolve(corners: &[(f64, f64)]) -> topo::AtRestBody<f64> {
    let u = Vec3::new(
        core::f64::consts::FRAC_1_SQRT_2,
        -core::f64::consts::FRAC_1_SQRT_2,
        0.0,
    );
    let frame = RigidMotion::squared(Point3::origin(), u.cross(axis()), u);
    let profile = ProfileLoop::polygon(corners.iter().map(|&(x, y)| Point2::new(x, y)));
    let vp = Profile::new(SketchPlane::from_frame(frame), vec![profile])
        .validate(Tol::witness())
        .expect("the profile validates");
    let about = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&vp, about, sweep::Revolution::Full, Tol::witness())
        .expect("the profile revolves")
        .body
}

/// `body` less the box `x × y × z`.
fn less(
    body: topo::AtRestBody<f64>,
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
) -> topo::AtRestBody<f64> {
    let cutter = sweep::test_support::brick::<f64>(x, y, z, Tol::witness());
    let fin = |what, b| topo::test_support::finished(what, b, Tol::witness());
    topo::boolean_op_with(
        topo::BooleanOp::Subtract,
        &fin("the body", body),
        &fin(
            "the cutter",
            topo::test_support::finished("the body", cutter, geom_core::Tol::witness()),
        ),
        topo::SweepStrategy::Realized,
        Tol::witness(),
    )
    .expect("the cutter subtracts")
    .body()
    .expect("the difference is not empty")
    .body
    .clone()
}

/// `body` less a cube of side 0.004 centred at `c`.
fn pocketed(body: topo::AtRestBody<f64>, c: Point3<f64>) -> topo::AtRestBody<f64> {
    let h = 0.002;
    less(
        body,
        (c.x - h, c.x + h),
        (c.y - h, c.y + h),
        (c.z - h, c.z + h),
    )
}

/// The chord points of the boundary polyline of `body`'s mesh at δ 1e9
/// whose every point satisfies `on`.
fn polyline(body: &topo::AtRestBody<f64>, on: impl Fn(&Point3<f64>) -> bool) -> Vec<Point3<f64>> {
    let mesh = mesh::tessellate(body, 1e9, Tol::witness()).expect("the body meshes at δ 1e9");
    mesh.boundaries
        .iter()
        .map(|b| {
            b.points
                .iter()
                .map(|&i| mesh.positions[i as usize])
                .collect::<Vec<_>>()
        })
        .find(|pts| pts.len() > 2 && pts.iter().all(&on))
        .expect("the rim's polyline")
}

/// `p`'s height along [`axis`].
fn height(p: Point3<f64>) -> f64 {
    (p - Point3::origin()).dot(axis())
}

/// The point at radius `r` from [`axis`], in the half-plane through `m`
/// at `m`'s height.
fn at_radius(m: Point3<f64>, r: f64) -> Point3<f64> {
    let on_axis = Point3::origin() + axis() * height(m);
    let out = m - on_axis;
    on_axis + out * (r / out.norm())
}

/// **Small holes far from the planar chart's origin mesh.** The square
/// `[−700, 700]²` extruded 1 with a hole of radius 3e-6 down to 3e-8 at
/// (650, 600): the planar lane's chart origin is the outer walk's first
/// point, a corner, so the hole is some 1900 from it, where a shoelace
/// sum about that origin has terms near 1e6 and rounding of 1e-10, and
/// the hole's area is 1e-11 to 1e-15. Each of these read the hole wound
/// with the outer loop and refused `TrimLoopOrientation` with the ring
/// rule read up front and the sum about the origin; read exactly, each
/// meshes closed. Red where the orientation read rounds
/// (`geom_brep::PolygonOrientation::of_polygon`).
///
/// At ε 1e-6 and coarser no witness exists: the smallest hole the
/// profile validates there (radius 2e-5) is above the largest that a sum
/// about the chart origin misreads inside the session box (about 4e-9
/// times the hole's distance from the chart origin, so 1.1e-5 at most),
/// and 600 such plates read right summed about the origin. The row says
/// so and asserts nothing there.
#[test]
fn small_holes_far_from_the_planar_charts_origin_mesh() {
    if common::eps() >= 1e-6 {
        test_utils::vacuity::stood_down(
            &format!("ε = {}", common::eps()),
            "no hole small enough for a sum about the chart origin to misread validates at this ε, \
             so this row asserts NOTHING about the exact read here",
        );
        return;
    }
    let square = || {
        ProfileLoop::polygon([
            Point2::new(-700.0, -700.0),
            Point2::new(700.0, -700.0),
            Point2::new(700.0, 700.0),
            Point2::new(-700.0, 700.0),
        ])
    };
    for r in [3e-6, 1e-6, 3e-7, 3e-8] {
        let vp = Profile::new(SketchPlane::xy(), vec![square(), hole(650.0, 600.0, r)])
            .validate(Tol::witness())
            .expect("the plate validates");
        let extrusion = sweep::Extrusion::Distance {
            depth: 1.0,
            side: sweep::ExtrudeSide::Along,
        };
        let body = sweep::extrude(&vp, extrusion, Tol::witness())
            .expect("the plate extrudes")
            .body;
        meshes_closed(&body, 1e9, &format!("the hole of radius {r:e}"));
    }
}

/// The cone of base radius 0.5 and height 1.5 (half-angle 18.4°) about
/// [`axis`], so that a brick's faces cut it in ellipses, less a cube
/// centred on it `t` up the slant from the rim, at the azimuth of the
/// middle of the rim's first chord at δ 1e9 (read off that mesh, 8
/// chords).
fn pocketed_cone(t: f64) -> topo::AtRestBody<f64> {
    let cone = tilted_revolve(&[(0.0, 0.0), (0.5, 0.0), (0.0, 1.5)]);
    let rim = polyline(&cone, |p| height(*p).abs() < 1e-9);
    assert_eq!(rim.len(), 9, "the rim's chord points at δ 1e9");
    let on_rim = at_radius(rim[0] + (rim[1] - rim[0]) * 0.5, 0.5);
    let apex = Point3::origin() + axis() * 1.5;
    let slant = (0.5f64 * 0.5 + 1.5 * 1.5).sqrt();
    pocketed(cone, on_rim + (apex - on_rim) * (t / slant))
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

/// **The same pocket 0.3 up the slant meshes at every δ**: it lies
/// inside the cone face's chorded outer loop in the development.
#[test]
fn a_pocket_clear_of_the_cone_rim_chords_lens_meshes() {
    let body = pocketed_cone(0.3);
    for delta in [1e9, 1.0, 0.1, 0.01] {
        meshes_closed(&body, delta, "the pocket clear of the lens");
    }
}

/// The cylinder of radius 0.5 about [`axis`], heights 0 to 3, cut by the
/// plane z = z0 = 1.5/√3 oblique to its axis: the cut rim is an ellipse,
/// which in the cylinder's (u, v) chart is a sinusoid, so its chords
/// have lenses there. Returns the body, z0, and, for the chord of that
/// rim at δ 1e9 (8 chords) whose lens is deepest below the cut, the
/// point on the cylinder under the chord's middle and the lens's depth
/// along the axis.
fn obliquely_cut_cylinder() -> (topo::AtRestBody<f64>, f64, Point3<f64>, f64) {
    let z0 = 1.5 / 3f64.sqrt();
    let cylinder = tilted_revolve(&[(0.0, 0.0), (0.5, 0.0), (0.5, 3.0), (0.0, 3.0)]);
    let cut = less(cylinder, (-5.0, 5.0), (-5.0, 5.0), (z0, 5.0));
    let rim = polyline(&cut, |p| p.z == z0);
    assert_eq!(rim.len(), 9, "the cut rim's chord points at δ 1e9");
    let (under, depth) = rim
        .windows(2)
        .map(|w| at_radius(w[0] + (w[1] - w[0]) * 0.5, 0.5))
        .filter(|mc| mc.z < z0)
        .map(|mc| (mc, (z0 - mc.z) / axis().z))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a chord whose middle is below the cut");
    (cut, z0, under, depth)
}

/// **A pocket in the lens of a cylinder's oblique rim chord refuses on
/// the chart lane.** The deepest lens of the cut rim's 8 chords is 0.05
/// along the axis; a pocket halfway up it lies outside the cylinder
/// face's chorded outer loop at δ 1e9 and 1, and from δ 0.1 the rim is
/// chorded clear of it.
#[test]
fn a_pocket_in_a_cylinder_oblique_rim_chords_lens_refuses_until_delta_rounds_the_rim() {
    let (cut, _, under, depth) = obliquely_cut_cylinder();
    assert!(depth > 0.04, "the deepest lens is {depth} along the axis");
    let body = pocketed(cut, under + axis() * (0.5 * depth));
    for delta in [1e9, 1.0] {
        let face = refusing_face(&body, delta);
        assert!(
            matches!(body.face_surface(face), Ok(Surface::Cylinder { .. })),
            "δ {delta}: the refusing face {face:?} is not the cylinder"
        );
    }
    for delta in [0.1, 0.01, 0.001] {
        meshes_closed(&body, delta, "the pocket in the lens");
    }
}

/// **The same pocket below the lens meshes at every δ.**
#[test]
fn a_pocket_clear_of_the_cylinder_oblique_rim_chords_lens_meshes() {
    let (cut, _, under, depth) = obliquely_cut_cylinder();
    let body = pocketed(cut, under - axis() * (3.0 * depth));
    for delta in [1e9, 1.0, 0.1, 0.01, 0.001] {
        meshes_closed(&body, delta, "the pocket clear of the lens");
    }
}
