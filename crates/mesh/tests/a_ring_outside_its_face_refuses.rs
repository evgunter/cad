//! **A face whose chorded loops do not bound it refuses**
//! `ChordedLoopsDoNotBoundFace` on a lane that fills by even-odd: a ring
//! smaller than the sag of a chord beside it lands outside the polygon it
//! is nested in, and the fill would mesh its inside as face
//! (`region::require_fill_bounds_face`). A finer δ chords the curves
//! closer, and the same body meshes.
//!
//! On the faces the rim-chord rule reads (`crates/mesh/README.md`
//! `[mesh.sizing]`) the chord pass cuts a chord with a boundary point in
//! its lens, so the bodies that reached the refusal there mesh at every
//! δ, closed and enclosing their volume:
//!
//! * **planar** — a disc plate with a hole in the lens of a rim chord, one
//!   with a hole in the lens of a crescent hole's concave arc, and flat
//!   caps pocketed in the lens of a rim chord beside a sphere face, a torus
//!   face and an oblique cylinder (an elliptic rim);
//! * **chart** — a cone less a small pocket in the lens of a rim chord,
//!   in the cone's development, and a cylinder cut obliquely less one in
//!   the lens of a chord of the cut rim, a sinusoid in its chart. A rim
//!   square to a cylinder's axis is a line of its chart, whose chords
//!   have no lens there.
//!
//! The refusal is held on a sphere face, which the rule does not read: a
//! ball cut obliquely less a pocket in the chart lens of a chord of the
//! cut rim. The same holes placed clear of every lens mesh at every δ the
//! rows run.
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
    let props = topo::test_support::pinned_volume(what, body, Tol::witness());
    assert_eq!(
        mesh::validate::check_volume(&mesh, props.volume, props.surface_area, delta),
        Ok(()),
        "{what} at δ {delta}: the mesh does not enclose the body's volume"
    );
}

/// **The hole 0.97 from the axis lies wholly outside the rim's octagon**
/// at [`COARSE`]; the rim's chord there is cut at the hole's foot and the
/// plate meshes closed, as it does at δ 0.01, where the rim takes 24
/// chords that clear it. Filled, the hole's wall meshed beside it reads
/// `MismatchedWinding`.
#[test]
fn a_hole_in_a_rim_chords_lens_meshes_once_the_chord_is_cut() {
    let body = disc_with_hole_at(0.97);
    for delta in [1e9, 1.0, 0.1, 0.01] {
        meshes_closed(&body, delta, "the hole in the lens");
    }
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

/// **A hole inside another hole's chords meshes once the chord is cut.** A crescent hole
/// between two arcs from (−0.3, 0) to (0.3, 0), sagging 0.3 and 0.15:
/// at δ 1e9 the shallow (concave) arc takes 3 chords, the middle one at
/// y −0.1322 where the arc is at −0.15. A hole of radius 0.004 centred
/// at (0, −0.141) is material's hole between the two, inside the
/// crescent's polygon, where the fill would mark the crescent's inside out
/// and the small hole's back in: a misplaced ring with no outer loop to
/// misplace it. The concave arc's middle chord is cut at the small hole's
/// foot, and the plate meshes closed, as the crescent alone does; at δ
/// 0.001 the concave arc is chorded clear of the small hole.
#[test]
fn a_hole_in_a_concave_arcs_lens_meshes_once_the_chord_is_cut() {
    let crescent = || {
        bulge_loop(vec![
            (Point2::new(-0.3, 0.0), 1.0),
            (Point2::new(0.3, 0.0), -0.5),
        ])
    };
    let alone = plate(vec![disc(), crescent()]);
    meshes_closed(&alone, 1e9, "the crescent alone");
    let body = plate(vec![disc(), crescent(), hole(0.0, -0.141, 0.004)]);
    for delta in [1e9, 0.001] {
        meshes_closed(&body, delta, "the hole in the crescent's lens");
    }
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
    tilted_revolve_loop(ProfileLoop::polygon(
        corners.iter().map(|&(x, y)| Point2::new(x, y)),
    ))
}

/// [`tilted_revolve`] of the profile loop `profile`.
fn tilted_revolve_loop(profile: ProfileLoop<f64>) -> topo::AtRestBody<f64> {
    let frame = RigidMotion::squared(Point3::origin(), across().cross(axis()), across());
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

/// The unit direction square to [`axis`] the tilted sketch plane's `x`
/// is read from.
fn across() -> Vec3<f64> {
    Vec3::new(
        core::f64::consts::FRAC_1_SQRT_2,
        -core::f64::consts::FRAC_1_SQRT_2,
        0.0,
    )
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

/// **A pocket in the lens of a cone's rim chord meshes once the chord is
/// cut.** In the cone's development the rim is an arc of radius 1.58,
/// whose 8 chords sag 0.012; a pocket 0.005 up the slant at a chord's
/// middle lies wholly in that lens, outside the cone face's chorded outer
/// loop until the chord is cut at its points' feet. At δ 0.01 the rim is
/// chorded clear of it.
#[test]
fn a_pocket_in_a_cone_rim_chords_lens_meshes_once_the_chord_is_cut() {
    let body = pocketed_cone(0.005);
    for delta in [1e9, 1.0, 0.1, 0.01] {
        meshes_closed(&body, delta, "the pocket in the lens");
    }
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

/// **A pocket in the lens of a cylinder's oblique rim chord meshes once
/// the chord is cut.** The deepest lens of the cut rim's 8 chords is 0.05
/// along the axis; a pocket halfway up it lies outside the cylinder
/// face's chorded outer loop at δ 1e9 and 1 until the chord is cut, and
/// from δ 0.1 the rim is chorded clear of it.
#[test]
fn a_pocket_in_a_cylinder_oblique_rim_chords_lens_meshes_once_the_chord_is_cut() {
    let (cut, _, under, depth) = obliquely_cut_cylinder();
    assert!(depth > 0.04, "the deepest lens is {depth} along the axis");
    let body = pocketed(cut, under + axis() * (0.5 * depth));
    for delta in [1e9, 1.0, 0.1, 0.01, 0.001] {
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

/// The unit ball about [`axis`] cut by the plane z = 0.3, oblique to its
/// poles: in the sphere's (u, v) chart about [`axis`] the cut rim is a
/// curve, so its chords have lenses there. Less a cube of side 0.004 in
/// the chart lens of the first chord of that rim at δ 1e9 (14 chords)
/// whose chart middle maps below the cut, halfway in latitude from the
/// chord's middle to the rim.
fn pocketed_oblique_ball() -> topo::AtRestBody<f64> {
    let z0 = 0.3;
    let ball = tilted_revolve_loop(bulge_loop(vec![
        (Point2::new(0.0, 1.0), 0.0),
        (Point2::new(0.0, -1.0), 1.0),
    ]));
    let cut = less(ball, (-5.0, 5.0), (-5.0, 5.0), (z0, 5.0));
    let rim = polyline(&cut, |p| (p.z - z0).abs() < 1e-9);
    assert_eq!(rim.len(), 15, "the cut rim's chord points at δ 1e9");
    let (e1, e2) = (across(), axis().cross(across()));
    let chart = |p: Point3<f64>| {
        let v = p - Point3::origin();
        (v.dot(e2).atan2(v.dot(e1)), height(p).asin())
    };
    let at = |u: f64, v: f64| {
        Point3::origin() + (e1 * u.cos() + e2 * u.sin()) * v.cos() + axis() * v.sin()
    };
    let (u, v) = rim
        .windows(2)
        .map(|w| {
            let ((ua, va), (ub, vb)) = (chart(w[0]), chart(w[1]));
            let ub = ua + (ub - ua + core::f64::consts::PI).rem_euclid(core::f64::consts::TAU)
                - core::f64::consts::PI;
            (0.5 * (ua + ub), 0.5 * (va + vb))
        })
        .find(|&(u, v)| at(u, v).z < z0 - 0.01)
        .expect("a chord whose chart middle maps below the cut");
    // The rim's latitude at `u`, on the side of the chord away from the
    // pole `v` is nearer.
    let (mut lo, mut hi) = (v, 1.5 * v.signum());
    for _ in 0..60 {
        let m = 0.5 * (lo + hi);
        if at(u, m).z < z0 {
            lo = m;
        } else {
            hi = m;
        }
    }
    pocketed(cut, at(u, 0.5 * (v + lo)))
}

/// **A pocket in the chart lens of an oblique ball's rim chord refuses on
/// the sphere's chart lane**, which the cut does not read; at δ 0.01 the
/// rim is chorded clear of it and the body meshes closed.
#[test]
fn a_pocket_in_a_sphere_rim_chords_lens_refuses_until_delta_rounds_the_rim() {
    let body = pocketed_oblique_ball();
    for delta in COARSE {
        let face = refusing_face(&body, delta);
        assert!(
            matches!(body.face_surface(face), Ok(Surface::Sphere { .. })),
            "δ {delta}: the refusing face {face:?} is not the sphere"
        );
    }
    meshes_closed(&body, 0.01, "the pocket in the lens");
}

/// The unit ball about [`axis`] cut by the plane z = 0.3.
fn obliquely_cut_ball() -> topo::AtRestBody<f64> {
    let ball = tilted_revolve_loop(bulge_loop(vec![
        (Point2::new(0.0, 1.0), 0.0),
        (Point2::new(0.0, -1.0), 1.0),
    ]));
    less(ball, (-5.0, 5.0), (-5.0, 5.0), (0.3, 5.0))
}

/// **A pocket in the lens of a plane cap's rim chord beside a sphere
/// face meshes once the chord is cut.** The ball cut by z = 0.3 has a flat
/// cap whose rim, a circle, it shares with the sphere; a pocket halfway
/// from the middle of the cap's second-longest rim chord at δ 1e9 to the
/// rim lies in that chord's lens. The cap's chord is cut at the pocket's
/// points' feet, the sphere face reads the same chord, and the body meshes
/// closed, enclosing its volume.
#[test]
fn a_pocket_in_a_caps_rim_chords_lens_beside_a_sphere_meshes() {
    let z0 = 0.3;
    let cut = obliquely_cut_ball();
    let rim = polyline(&cut, |p| (p.z - z0).abs() < 1e-9);
    let centre = Point3::new(0.0, 0.0, z0);
    let radius = (1.0f64 - z0 * z0).sqrt();
    let mut chords: Vec<_> = rim
        .windows(2)
        .map(|w| ((w[1] - w[0]).norm(), w[0] + (w[1] - w[0]) * 0.5))
        .collect();
    chords.sort_by(|a, b| b.0.total_cmp(&a.0));
    let m = chords[1].1;
    let on_rim = centre + (m - centre) * (radius / (m - centre).norm());
    let body = pocketed(cut, m + (on_rim - m) * 0.5);
    for delta in [1e9, 1.0, 0.1, 0.03, 0.01] {
        meshes_closed(&body, delta, "the cap's pocket beside the sphere");
    }
}

/// **A pocket in the lens of a plane cap's elliptic rim chord meshes once
/// the chord is cut.** The cylinder cut obliquely has a flat cap whose rim
/// is an ellipse; a pocket halfway from the middle of the rim's first
/// chord at δ 1e9 to the ellipse lies in that chord's lens on the cap.
#[test]
fn a_pocket_in_an_elliptic_rim_chords_lens_on_its_cap_meshes() {
    let (cut, z0, _, _) = obliquely_cut_cylinder();
    let rim = polyline(&cut, |p| p.z == z0);
    let centre = Point3::origin() + axis() * (z0 / axis().z);
    let m = rim[0] + (rim[1] - rim[0]) * 0.5;
    let on_rim =
        centre + (m - centre) * (0.5 / (m - (Point3::origin() + axis() * height(m))).norm());
    let body = pocketed(cut, m + (on_rim - m) * 0.5);
    for delta in [1e9, 1.0, 0.1, 0.03, 0.01] {
        meshes_closed(&body, delta, "the elliptic cap's pocket");
    }
}

/// **A pocket in the lens of a plane cap's rim chord beside a torus face
/// meshes.** A puck about `y` rounded by two quarter-torus faces: its top,
/// a plane at y 0.4, has a rim of radius 0.9 shared with a torus face; a
/// pocket 0.3 of the way from the middle of the rim's first chord at δ 1e9
/// to the rim lies in that chord's lens.
#[test]
fn a_pocket_in_a_caps_rim_chords_lens_beside_a_torus_meshes() {
    let round = core::f64::consts::FRAC_PI_8.tan();
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(0.9, 0.0), round),
        (Point2::new(1.0, 0.1), 0.0),
        (Point2::new(1.0, 0.3), round),
        (Point2::new(0.9, 0.4), 0.0),
        (Point2::new(0.0, 0.4), 0.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the profile validates");
    let about = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let puck = sweep::revolve(&vp, about, sweep::Revolution::Full, Tol::witness())
        .expect("the profile revolves")
        .body;
    let rim = polyline(&puck, |p| {
        (p.y - 0.4).abs() < 1e-9 && (p.x.hypot(p.z) - 0.9).abs() < 1e-6
    });
    let centre = Point3::new(0.0, 0.4, 0.0);
    let m = rim[0] + (rim[1] - rim[0]) * 0.5;
    let on_rim = centre + (m - centre) * (0.9 / (m - centre).norm());
    let body = pocketed(puck, m + (on_rim - m) * 0.3);
    for delta in [1e9, 1.0, 0.1, 0.03, 0.01] {
        meshes_closed(&body, delta, "the puck's pocket beside the torus");
    }
}
