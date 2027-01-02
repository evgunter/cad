//! **The plane × cone join lane**, run on whole poses: the germ-pair
//! dispatch's plane × cone arms and the planar side's chord, behind the
//! plane × cone germ frame.
//!
//! These rows reach the join through
//! `topo::test_support::boolean_through_the_join`, which runs the
//! production pipeline and stops after the join, and the whole op through
//! the front doors (`topo::union`, `intersect`, `subtract`).
//! The interior-loop guard certifies every pose's cone pair by its
//! section certificate's cone rows, so the op goes on to build. The
//! join's output is pinned by the chords it minted in both operands:
//! every new conic edge is the closed-form section, carried by the
//! cutting plane and by the cone (the operand's own face on its side,
//! an equal aux copy on the planar side); the built body by its
//! closed-form volume, its tiers and named points.
//!
//! The poses are the cone sector spec's: B4, the slab `y ∈ [0.3, 0.6]`
//! across the widening frustum; C1, a half-space brick whose face is
//! tilted 10° off axis-normal; T1, TANG's box turned −50° against the
//! π/6 cone, whose two ellipses bound a ring on the cone face. C2, C2
//! far, B1 and C3 cut the widening frustum in hyperbolas or a parabola,
//! whose exact arcs the section value lists over the op's region.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use crate::common::differential::{measured_within, outcome_of};
use crate::common::oracles::simpson;
use crate::revolve_common::{axis_y, validated};
use geom::{Curve3, Surface};
use geom_brep::EdgeDescription;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{brick, finished};
use sweep::{Revolution, revolve};
use topo::test_support::JoinedOperands;
use topo::{AtRestBody, Body, BooleanError, BooleanOp, SolidContainment};

/// The widening frustum: radius `0.5 → 1` over `y ∈ [0, 1]`, so apex
/// `(0, −1, 0)`, axis `+y`, `tan α = 1/2`.
fn widening() -> AtRestBody<f64> {
    let lp = ProfileLoop::polygon(
        [(0.0, 0.0), (0.5, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)),
    );
    let body = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    finished("the frustum", body, Tol::witness())
}

fn posed(what: &str, raw: Body<f64>, pose: Affine3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        what,
        topo::transform_rigid(&raw, &geom_core::test_support::rigid(&pose, tol)).unwrap(),
        tol,
    )
}

/// C1's cutting plane: through `(0, 0.5, 0)`, its normal `+y` turned
/// 10° about `z`.
fn c1_plane() -> (Point3<f64>, Vec3<f64>) {
    let t = 10f64.to_radians();
    (
        Point3::new(0.0, 0.5, 0.0),
        Vec3::new(-t.sin(), t.cos(), 0.0),
    )
}

/// C1's brick: 6 m below [`c1_plane`], its top face on it.
fn c1_brick() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let raw = brick((-3.0, 3.0), (-6.0, 0.0), (-3.0, 3.0), tol);
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        10f64.to_radians(),
    );
    posed(
        "C1's brick",
        raw,
        Affine3::translation(c1_plane().0 - Point3::origin()) * turn,
    )
}

/// Every op in both member orders: `(op, cone first)`.
const OPS: [(BooleanOp, bool); 6] = [
    (BooleanOp::Union, true),
    (BooleanOp::Union, false),
    (BooleanOp::Intersect, true),
    (BooleanOp::Intersect, false),
    (BooleanOp::Subtract, true),
    (BooleanOp::Subtract, false),
];

/// The pose joined under `op`: the cone's operand and the other's as the
/// join leaves them, after holding the interior-loop guard's verdict to
/// the certificate's: the cone pair certified, so the op goes on to
/// build.
fn joined(
    label: &str,
    cone: &Body<f64>,
    other: &Body<f64>,
    (op, cone_first): (BooleanOp, bool),
) -> (Body<f64>, Body<f64>) {
    let (a, b) = if cone_first {
        (cone, other)
    } else {
        (other, cone)
    };
    let JoinedOperands {
        a,
        b,
        interior_loops,
    } = topo::test_support::boolean_through_the_join(op, a, b, Tol::witness())
        .unwrap_or_else(|e| panic!("{label}: the join refused {e:?}"))
        .unwrap_or_else(|| panic!("{label}: answered without a join"));
    assert!(
        interior_loops.is_ok(),
        "{label}: the interior-loop guard certifies the cone pair by the certificate's cone \
         rows, got {interior_loops:?}"
    );
    if cone_first { (a, b) } else { (b, a) }
}

/// The cone carrier of `body`'s one cone face.
fn cone_of(body: &Body<f64>) -> Surface<f64> {
    body.faces()
        .filter_map(|(fk, _)| body.face_surface(fk).ok())
        .find(|s| matches!(s, Surface::Cone(_)))
        .expect("a cone face")
        .clone()
}

fn same_cone(s: &Surface<f64>, cone: &Surface<f64>) -> bool {
    match (s, cone) {
        (Surface::Cone(one), Surface::Cone(two)) => {
            let (apex, axis) = (one.apex(), one.axis());
            let (a2, x2) = (two.apex(), two.axis());
            (apex - a2).norm() < 1e-12
                && (axis - x2).norm() < 1e-12
                && (one.slope().get() - two.slope().get()).abs() < 1e-12
        }
        _ => false,
    }
}

/// A conic chord: its carrier and the two surfaces its description
/// names.
struct Chord {
    carrier: Curve3<f64>,
    surfaces: [Surface<f64>; 2],
}

/// Every circle or ellipse edge of `body` described as the intersection
/// of two of its surfaces.
fn conic_chords(body: &Body<f64>) -> Vec<Chord> {
    body.edges()
        .filter_map(|(_, e)| {
            let c = body.get_curve_geom(e.curve)?.certified()?;
            if !matches!(c.carrier(), Curve3::Circle(..) | Curve3::Ellipse(..)) {
                return None;
            }
            let EdgeDescription::Intersection { pair, .. } = c.description() else {
                return None;
            };
            Some(Chord {
                carrier: c.carrier().clone(),
                surfaces: pair
                    .keys()
                    .map(|s| body.get_surface(s).expect("a surface").clone()),
            })
        })
        .collect()
}

/// The chord's cutting plane, where one of its surfaces is a plane and
/// the other is `cone`.
fn cut_by(chord: &Chord, cone: &Surface<f64>) -> Option<(Point3<f64>, Vec3<f64>)> {
    match &chord.surfaces {
        [Surface::Plane { frame, .. }, other] | [other, Surface::Plane { frame, .. }]
            if same_cone(other, cone) =>
        {
            let (origin, normal) = (frame.origin(), frame.axis());
            Some((origin, normal))
        }
        _ => None,
    }
}

/// The closed-form section of `cone` by the plane `(q, n)` off its apex
/// (the Dandelin construction): centre, normal, semi-major, semi-minor.
fn section(
    cone: &Surface<f64>,
    q: Point3<f64>,
    n: Vec3<f64>,
) -> (Point3<f64>, Vec3<f64>, f64, f64) {
    let &Surface::Cone(cone) = cone else {
        panic!("a cone")
    };
    let (apex, axis) = (cone.apex(), cone.axis());
    let n = n.normalize();
    let (s, c_a) = cone.slope().sin_cos();
    let c = axis.dot(n);
    let delta = (apex - q).dot(n);
    let k = c * c - s * s;
    let centre = apex - (axis * c - n * (s * s)) * (delta / k);
    (
        centre,
        n,
        delta.abs() * s * c_a / k,
        delta.abs() * s / k.sqrt(),
    )
}

/// `chord`'s carrier is the conic `(centre, normal, a, b)`.
fn is_conic(chord: &Chord, (centre, normal, a, b): (Point3<f64>, Vec3<f64>, f64, f64)) -> bool {
    let (c, axis, ra, rb) = match chord.carrier {
        Curve3::Circle(circle) => {
            let (center, axis) = (circle.frame().origin(), circle.frame().axis());
            let radius = circle.radius();
            (center, axis, radius, radius)
        }
        ref e @ Curve3::Ellipse(the_ellipse @ geom::Ellipse { .. }) => {
            let carrier_frame = the_ellipse.frame();
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            let frame = e.major_frame().unwrap();
            (center, axis, frame.major, frame.minor)
        }
        _ => return false,
    };
    (c - centre).norm() < 1e-12
        && axis.normalize().cross(normal).norm() < 1e-12
        && (ra - a).abs() < 1e-12
        && (rb - b).abs() < 1e-12
}

/// The chords on `side` cut from `cone` by the plane `(q, n)`: at least
/// one, and every one of them the closed-form section, carried by that
/// plane and the cone.
fn assert_section_chords(
    label: &str,
    side: &Body<f64>,
    cone: &Surface<f64>,
    q: Point3<f64>,
    n: Vec3<f64>,
) {
    let n = n.normalize();
    let want = section(cone, q, n);
    let chords = conic_chords(side);
    let on_plane: Vec<&Chord> = chords
        .iter()
        .filter(|ch| {
            cut_by(ch, cone).is_some_and(|(o, m)| {
                m.normalize().cross(n).norm() < 1e-12 && (o - q).dot(n).abs() < 1e-12
            })
        })
        .collect();
    assert!(
        !on_plane.is_empty(),
        "{label}: no chord of the cone cut by the plane through {q:?} normal {n:?}"
    );
    for ch in on_plane {
        assert!(
            is_conic(ch, want),
            "{label}: the chord {:?} is the closed-form section {want:?}",
            ch.carrier
        );
    }
}

/// **B4's slab: both sides' chords are the circles `y = 0.3` and
/// `y = 0.6`.** In every op and member order the join connects, and on
/// the frustum's operand and the slab's alike, every chord the cone and
/// a slab face carry is that face's circle about the axis, of radius
/// `0.5 + 0.5·y`. On the slab's side the cone is an aux copy equal to the
/// frustum's carrier.
#[test]
fn the_slabs_chords_are_its_faces_circles_on_both_sides() {
    let tol = Tol::witness();
    let frustum = widening();
    let slab = finished(
        "B4's slab",
        brick::<f64>((-2.0, 2.0), (0.3, 0.6), (-2.0, 2.0), tol),
        tol,
    );
    let cone = cone_of(&frustum);
    for op in OPS {
        let label = format!("B4, {op:?}");
        let (cone_side, slab_side) = joined(&label, &frustum, &slab, op);
        for (side, body) in [
            ("the frustum's side", &cone_side),
            ("the slab's side", &slab_side),
        ] {
            for y in [0.3, 0.6] {
                assert_section_chords(
                    &format!("{label}, {side}, y = {y}"),
                    body,
                    &cone,
                    Point3::new(0.0, y, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                );
            }
        }
    }
}

/// **C1's tilted plane: both sides' chords are the ellipse the matched
/// germs name.** In every op and both member orders, every chord the
/// cone and the brick's tilted face carry is the Dandelin ellipse of
/// that plane, on the frustum's operand and on the brick's.
#[test]
fn the_tilted_planes_chords_are_its_ellipse_in_both_member_orders() {
    let frustum = widening();
    let c1 = c1_brick();
    let cone = cone_of(&frustum);
    let (q, n) = c1_plane();
    for op in OPS {
        let label = format!("C1, {op:?}");
        let (cone_side, brick_side) = joined(&label, &frustum, &c1, op);
        assert_section_chords(
            &format!("{label}, the frustum's side"),
            &cone_side,
            &cone,
            q,
            n,
        );
        assert_section_chords(
            &format!("{label}, the brick's side"),
            &brick_side,
            &cone,
            q,
            n,
        );
    }
}

/// T1's two cutting planes, closed form: the box's faces at its edge
/// through `s·(0.5, 1.5)` from the apex (`s = 0.6`), the faces `x = 0`
/// and `y = 0` of the brick turned −50° about `z`.
fn t1_planes() -> [(Point3<f64>, Vec3<f64>); 2] {
    let h = 1.2 / std::f64::consts::FRAC_PI_6.tan();
    let edge = Point3::new(0.5 * 0.6, h - 1.5 * 0.6, 0.0);
    let t = 50f64.to_radians();
    [
        (edge, Vec3::new(t.cos(), -t.sin(), 0.0)),
        (edge, Vec3::new(t.sin(), t.cos(), 0.0)),
    ]
}

/// Whether `chord` is cut from `cone` by the plane `(q, n)`.
fn cut_by_plane(chord: &Chord, cone: &Surface<f64>, (q, n): (Point3<f64>, Vec3<f64>)) -> bool {
    cut_by(chord, cone)
        .is_some_and(|(o, m)| m.normalize().cross(n).norm() < 1e-12 && (o - q).dot(n).abs() < 1e-12)
}

/// The point of an ellipse carrier at its angle parameter `t`, and the
/// parameter of a point on it.
fn ellipse_at(e: &Curve3<f64>, t: f64) -> Point3<f64> {
    let Curve3::Ellipse(conic_k) = e else {
        panic!("an ellipse")
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.frame().axis(),
        conic_k.frame().u_ref(),
    );
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    center + u_ref * (semi_u * t.cos()) + axis.cross(u_ref) * (semi_v * t.sin())
}

fn ellipse_param(e: &Curve3<f64>, p: Point3<f64>) -> f64 {
    let Curve3::Ellipse(conic_k) = e else {
        panic!("an ellipse")
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.frame().axis(),
        conic_k.frame().u_ref(),
    );
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    let w = p - center;
    (w.dot(axis.cross(u_ref)) / semi_v).atan2(w.dot(u_ref) / semi_u)
}

/// `cone`'s outward normal at (the foot on it of) `p`, for a solid on
/// the axis side of the wall: off the axis and against it by the
/// half-angle.
fn cone_outward(cone: &Surface<f64>, p: Point3<f64>) -> Vec3<f64> {
    let &Surface::Cone(cone) = cone else {
        panic!("a cone")
    };
    let slope = cone.slope();
    let (apex, axis) = (cone.apex(), cone.axis());
    let d = p - apex;
    let radial = (d - axis * d.dot(axis)).normalize();
    radial * slope.cos() - axis * slope.sin()
}

/// Where a lune loop stands on its face ([`lune_loops`]).
#[derive(Debug, PartialEq)]
enum LuneRole {
    /// The face's only loop.
    Island,
    /// A ring of a face whose outer loop is not a lune.
    Ring,
    /// A loop of a face every loop of which is a lune: the join's
    /// scaffolding between two copies of the lune.
    Scaffolding,
}

/// Every loop of a face on `cone` in `body` whose edges are all ellipse
/// chords cut by one of `planes`: where it stands on its face, and how
/// it winds about the cone's outward normal (the signed area of its
/// vertices and arc midpoints, in loop order, along the normal at their
/// centroid: positive is counter-clockwise).
fn lune_loops(
    body: &Body<f64>,
    cone: &Surface<f64>,
    planes: &[(Point3<f64>, Vec3<f64>)],
) -> Vec<(LuneRole, f64)> {
    let points: std::collections::HashMap<_, _> = body.vertex_points().collect();
    let mut found = Vec::new();
    for (fk, face) in body.faces() {
        if !body.face_surface(fk).is_ok_and(|s| same_cone(s, cone)) {
            continue;
        }
        let mut on_face = Vec::new();
        for (lp, _, _) in body.face(fk).expect("a live face").loops() {
            let topo::LoopBoundary::Cycle { first } = body.get_loop(lp).unwrap().boundary else {
                on_face.push((lp, None));
                continue;
            };
            let mut polygon = Vec::new();
            let mut all_lune = true;
            for he in body.loop_cycle(first).unwrap() {
                let half = body.get_half_edge(he).unwrap();
                let edge = body.get_edge(half.edge).unwrap();
                let geom = body.get_curve_geom(edge.curve).and_then(|c| c.certified());
                let Some(c) = geom else {
                    all_lune = false;
                    break;
                };
                let carrier = c.carrier();
                let EdgeDescription::Intersection { pair, .. } = c.description() else {
                    all_lune = false;
                    break;
                };
                let chord = Chord {
                    carrier: carrier.clone(),
                    surfaces: pair.keys().map(|s| body.get_surface(s).unwrap().clone()),
                };
                if !matches!(carrier, Curve3::Ellipse(..))
                    || !planes.iter().any(|&pl| cut_by_plane(&chord, cone, pl))
                {
                    all_lune = false;
                    break;
                }
                let (a, b) = body.edge_vertices(half.edge).unwrap();
                let (t0, t1) = (
                    ellipse_param(carrier, points[&a]),
                    ellipse_param(carrier, points[&b]),
                );
                let sweep = (t1 - t0).rem_euclid(std::f64::consts::TAU);
                polygon.push(points[&half.start]);
                polygon.push(ellipse_at(carrier, t0 + sweep / 2.0));
            }
            if !all_lune {
                on_face.push((lp, None));
                continue;
            }
            let n = polygon.len() as f64;
            let centroid = polygon
                .iter()
                .fold(Point3::origin(), |acc, p| acc + (*p - Point3::origin()) / n);
            let area = (0..polygon.len()).fold(Vec3::new(0.0, 0.0, 0.0), |acc, i| {
                let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
                acc + (a - centroid).cross(b - centroid)
            });
            on_face.push((lp, Some(area.dot(cone_outward(cone, centroid)))));
        }
        let every = on_face.iter().all(|(_, w)| w.is_some());
        for (lp, winding) in on_face {
            let Some(winding) = winding else { continue };
            let role = if every && face.rings.is_empty() {
                LuneRole::Island
            } else if every {
                LuneRole::Scaffolding
            } else {
                assert_ne!(
                    lp, face.outer,
                    "a lune outer loop on a face with other loops"
                );
                LuneRole::Ring
            };
            found.push((role, winding));
        }
    }
    found
}

/// **T1's ring: the cone face's island winds by the segment's curve.**
/// TANG's box edge pierces the π/6 cone's wall twice, and the box's two
/// faces at it ([`t1_planes`], closed form) cut the cone in two ellipses
/// whose arcs bound a lune: a ring on the cone face, which the join's
/// ring lane closes by the section's own curve (`RingClosure::Wall` on a
/// cone). In every op and member order the join connects, every chord
/// the cone and either face carry is that face's Dandelin ellipse, on
/// both sides, and each face carries one. On the cone's side the lune is
/// two loops: the island face's only loop, counter-clockwise about the
/// cone's outward normal, and the ring the remainder holds, clockwise.
#[test]
fn the_rings_island_on_the_cone_face_winds_by_the_sections_curve() {
    let c = crate::a_ring_on_a_cone_face::cone(Affine3::identity());
    let x = crate::a_ring_on_a_cone_face::wedge(0.6, Affine3::identity());
    let cone = cone_of(&c);
    let planes = t1_planes();
    for op in OPS {
        let label = format!("T1, {op:?}");
        let (cone_side, box_side) = joined(&label, &c, &x, op);
        for (side, body) in [
            ("the cone's side", &cone_side),
            ("the box's side", &box_side),
        ] {
            for (i, &(q, n)) in planes.iter().enumerate() {
                let label = format!("{label}, {side}, face {i}");
                assert_section_chords(&label, body, &cone, q, n);
                for ch in conic_chords(body)
                    .iter()
                    .filter(|ch| cut_by_plane(ch, &cone, (q, n)))
                {
                    assert!(
                        matches!(ch.carrier, Curve3::Ellipse(..)),
                        "{label}: the chord is an ellipse, got {:?}",
                        ch.carrier
                    );
                }
            }
        }
        let lune = lune_loops(&cone_side, &cone, &planes);
        let winding = |role| {
            let of: Vec<f64> = lune.iter().filter(|l| l.0 == role).map(|l| l.1).collect();
            assert_eq!(of.len(), 1, "{label}: one {role:?} lune loop, got {lune:?}");
            of[0]
        };
        assert!(
            winding(LuneRole::Island) > 0.0 && winding(LuneRole::Ring) < 0.0,
            "{label}: the island's only loop winds counter-clockwise about the cone's outward \
             normal and the ring its remainder holds clockwise, got {lune:?}"
        );
    }
}

/// One pose for the whole op: the cone's operand and the other's, their
/// volumes and their overlap's, closed form, and named points by which
/// operands hold them `(cone, other)`.
struct Pose {
    name: &'static str,
    cone: AtRestBody<f64>,
    other: AtRestBody<f64>,
    volumes: (f64, f64, f64),
    points: Vec<(&'static str, Point3<f64>, (bool, bool))>,
}

/// A turn about an axis askew to all three and a step off the origin.
fn askew() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.7, -0.4, 1.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.48, 0.6, 0.64), 0.83)
}

impl Pose {
    /// The pose with both operands and its points moved by `by`.
    fn moved(&self, by: Affine3<f64>) -> Self {
        let place = |body: &AtRestBody<f64>| posed("a moved operand", (**body).clone(), by);
        Self {
            name: self.name,
            cone: place(&self.cone),
            other: place(&self.other),
            volumes: self.volumes,
            points: (self.points.iter())
                .map(|&(what, p, holds)| (what, by.transform_point(p), holds))
                .collect(),
        }
    }
}

fn poses() -> [Pose; 3] {
    use std::f64::consts::{FRAC_PI_6, PI};
    let tol = Tol::witness();
    let frustum_v = 7.0 * PI / 12.0;
    let (q, n) = c1_plane();
    let (_, _, major, minor) = section(&cone_of(&widening()), q, n);
    let height = 1.2 / FRAC_PI_6.tan();
    [
        Pose {
            name: "B4",
            cone: widening(),
            other: finished(
                "B4's slab",
                brick::<f64>((-2.0, 2.0), (0.3, 0.6), (-2.0, 2.0), tol),
                tol,
            ),
            volumes: (
                frustum_v,
                4.8,
                PI / 12.0 * (1.6f64.powi(3) - 1.3f64.powi(3)),
            ),
            points: vec![
                (
                    "on the axis in the slab",
                    Point3::new(0.0, 0.45, 0.0),
                    (true, true),
                ),
                (
                    "on the axis above the slab",
                    Point3::new(0.0, 0.8, 0.0),
                    (true, false),
                ),
                (
                    "in the slab off the wall",
                    Point3::new(1.5, 0.45, 0.0),
                    (false, true),
                ),
                (
                    "above the slab off the wall",
                    Point3::new(1.5, 0.8, 0.0),
                    (false, false),
                ),
            ],
        },
        Pose {
            name: "C1",
            cone: widening(),
            other: c1_brick(),
            // Below the plane the frustum is the elliptic cone from the
            // apex to the section, `π·a·b·h/3` with `h = 1.5·cos 10°`
            // the apex's distance to the plane, less the cone's tip
            // under `y = 0`.
            volumes: (
                frustum_v,
                216.0,
                PI * major * minor * (1.5 * n.normalize().y) / 3.0 - PI / 12.0,
            ),
            points: vec![
                (
                    "on the axis under the plane",
                    Point3::new(0.0, 0.2, 0.0),
                    (true, true),
                ),
                (
                    "on the axis over the plane",
                    Point3::new(0.0, 0.8, 0.0),
                    (true, false),
                ),
                (
                    "under the frustum",
                    Point3::new(0.0, -0.5, 0.0),
                    (false, true),
                ),
                (
                    "over the plane off the wall",
                    Point3::new(2.0, 0.95, 0.0),
                    (false, false),
                ),
            ],
        },
        Pose {
            name: "T1",
            cone: crate::a_ring_on_a_cone_face::cone(Affine3::identity()),
            other: crate::a_ring_on_a_cone_face::wedge(0.6, Affine3::identity()),
            volumes: (
                PI * 1.2 * 1.2 * height / 3.0,
                216.0,
                crate::a_ring_on_a_cone_face::overlap(0.6),
            ),
            points: vec![
                ("in the lune", Point3::new(0.42, 1.178, 0.0), (true, true)),
                (
                    "on the axis off the box",
                    Point3::new(0.0, 1.178, 0.0),
                    (true, false),
                ),
                (
                    "in the box off the wall",
                    Point3::new(1.5, 1.178, 0.0),
                    (false, true),
                ),
                ("off both", Point3::new(-1.5, 2.5, 0.0), (false, false)),
            ],
        },
    ]
}

/// `op` through its public front door.
fn front_door(
    op: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    tol: Tol,
) -> Result<topo::BooleanResult<f64>, BooleanError> {
    match op {
        BooleanOp::Union => topo::union(a, b, tol),
        BooleanOp::Intersect => topo::intersect(a, b, tol),
        BooleanOp::Subtract => topo::subtract(a, b, tol),
    }
}

/// **Each pose's op builds its closed form.** The whole op through
/// its front door ([`front_door`]), in every op and member order: the
/// body passes tiers 2 and 3′, the at-rest certificate and the
/// legal-operand check, measures its closed-form volume
/// (`differential::outcome_of`), holds each named point by the op's set
/// algebra, and either meshes into a mesh `check_mesh` passes or refuses
/// the conic trim the chart lanes have no arm for. T1's ∪ and
/// cone ∖ box keep the lune as a ring on the cone face, which the mesh
/// refuses typed.
#[test]
fn each_poses_body_is_its_closed_form_in_every_op() {
    for pose in poses() {
        builds_its_closed_form(&pose, Meshes::OrRefusesTheTrim);
    }
}

/// What a pose's bodies owe the mesher.
#[derive(Clone, Copy, PartialEq)]
enum Meshes {
    /// A mesh `check_mesh` passes.
    Yes,
    /// That, or the refusal of a conic trim.
    OrRefusesTheTrim,
    /// Not asked: the mesher chords the arc at its fastest span's step
    /// throughout, thousands of times over what it needs, and refuses or
    /// runs for minutes
    /// (`work/tesslane/a-spline-edge-is-chorded-at-its-fastest-spans-step.md`).
    NotAsked,
}

/// `pose` under every op in both member orders, each body held to
/// [`each_poses_body_is_its_closed_form_in_every_op`]'s claims.
fn builds_its_closed_form(pose: &Pose, meshes: Meshes) {
    let tol = Tol::witness();
    let (vc, vo, vab) = pose.volumes;
    for (op, cone_first) in OPS {
        let label = format!("{}, {op:?}, cone first: {cone_first}", pose.name);
        let (a, b) = if cone_first {
            (&pose.cone, &pose.other)
        } else {
            (&pose.other, &pose.cone)
        };
        let (va, vb) = if cone_first { (vc, vo) } else { (vo, vc) };
        let (want, holds): (f64, fn(bool, bool) -> bool) = match op {
            BooleanOp::Union => (va + vb - vab, |x, y| x || y),
            BooleanOp::Intersect => (vab, |x, y| x && y),
            BooleanOp::Subtract => (va - vab, |x, y| x && !y),
        };
        let got = front_door(op, a, b, tol);
        let body = match &got {
            Ok(r) => r.body().map(|bb| bb.body.clone()),
            Err(e) => panic!("{label}: the op refused {e:?}"),
        };
        let body = body.unwrap_or_else(|| panic!("{label}: an empty result"));
        let mesh = (meshes != Meshes::NotAsked).then(|| mesh::tessellate(&body, 5e-3, tol));
        match mesh {
            None => {}
            Some(Ok(m)) => mesh::validate::check_mesh(&m)
                .unwrap_or_else(|e| panic!("{label}: the mesh: {e:?}")),
            Some(Err(e)) => assert!(
                meshes == Meshes::OrRefusesTheTrim
                    && matches!(e, mesh::TessellateError::UnsupportedCurve { .. }),
                "{label}: the mesh refuses only the conic trim, got {e:?}"
            ),
        }
        // The body it built, moved: at rest there, and meshed.
        let moved = posed("the built body, moved", (*body).clone(), askew());
        if meshes == Meshes::Yes {
            let mesh = mesh::tessellate(&moved, 5e-3, tol)
                .unwrap_or_else(|e| panic!("{label}, moved: {e:?}"));
            mesh::validate::check_mesh(&mesh)
                .unwrap_or_else(|e| panic!("{label}, moved: the mesh: {e:?}"));
        }
        for (what, p, (in_cone, in_other)) in &pose.points {
            let (in_a, in_b) = if cone_first {
                (*in_cone, *in_other)
            } else {
                (*in_other, *in_cone)
            };
            let want_in = holds(in_a, in_b);
            let at = topo::point_in_solid(&body, *p, band(), tol)
                .unwrap_or_else(|e| panic!("{label}: {what}: {e:?}"));
            assert_eq!(
                at,
                if want_in {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                },
                "{label}: {what} {p:?}"
            );
        }
        let line = outcome_of(got, want, tol, (a, b));
        assert!(line.starts_with("OK SOUND"), "{label}: {line}");
    }
}

/// The area of the disc of radius `r` past the chord `d` from its
/// centre.
fn past_chord(r: f64, d: f64) -> f64 {
    if d >= r {
        return 0.0;
    }
    r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
}

/// The widening frustum's radius at height `y`.
fn wall_radius(y: f64) -> f64 {
    0.5 + 0.5 * y
}

/// The widening frustum against `other`, their overlap `vab` integrated
/// over the frustum's own discs with no section formula.
fn against_the_frustum(
    name: &'static str,
    (other, vo): (AtRestBody<f64>, f64),
    vab: f64,
    points: Vec<(&'static str, Point3<f64>, (bool, bool))>,
) -> Pose {
    Pose {
        name,
        cone: widening(),
        other,
        volumes: (7.0 * std::f64::consts::PI / 12.0, vo, vab),
        points,
    }
}

fn brick_at(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished("the brick", brick::<f64>(x, y, z, tol), tol)
}

/// **C2: a plane parallel to the axis cuts the wall between both its
/// rims.** The half-space brick whose face `x = 0.3` runs along the
/// axis: a hyperbola's arc from rim to rim, clear of its vertex.
#[test]
fn a_cut_along_the_axis_builds_across_the_whole_wall() {
    builds_its_closed_form(&c2(), Meshes::Yes);
}

/// [`a_cut_along_the_axis_builds_across_the_whole_wall`]'s pose.
fn c2() -> Pose {
    against_the_frustum(
        "C2",
        (brick_at((0.3, 6.3), (-3.0, 3.0), (-3.0, 3.0)), 216.0),
        simpson(&|y| past_chord(wall_radius(y), 0.3), 0.0, 1.0),
        vec![
            ("past the cut", Point3::new(0.4, 0.5, 0.0), (true, true)),
            ("before the cut", Point3::new(0.2, 0.5, 0.0), (true, false)),
            ("off the wall", Point3::new(0.8, 0.5, 0.0), (false, true)),
            ("off both", Point3::new(-0.8, 0.5, 0.0), (false, false)),
        ],
    )
}

/// **C2 far: the cut bites the wide rim alone**, so the arc runs over
/// the hyperbola's vertex, where the frustum's own seam crosses it.
#[test]
fn a_cut_along_the_axis_builds_over_the_hyperbolas_vertex() {
    builds_its_closed_form(&c2_far(), Meshes::Yes);
}

/// [`a_cut_along_the_axis_builds_over_the_hyperbolas_vertex`]'s pose.
fn c2_far() -> Pose {
    against_the_frustum(
        "C2 far",
        (brick_at((0.7, 6.7), (-3.0, 3.0), (-3.0, 3.0)), 216.0),
        simpson(&|y| past_chord(wall_radius(y), 0.7), 0.4, 1.0),
        vec![
            ("past the cut", Point3::new(0.75, 0.9, 0.0), (true, true)),
            (
                "under the vertex",
                Point3::new(0.75, 0.3, 0.0),
                (false, true),
            ),
            ("before the cut", Point3::new(0.6, 0.9, 0.0), (true, false)),
        ],
    )
}

/// **B1: a brick through the wall**, its faces `x = 0.6` and `z = ±0.2`
/// along the axis and `y = 0.3`, `y = 0.8` square to it: hyperbolas and
/// circles bound one ring on the cone.
#[test]
fn a_brick_through_the_wall_builds_on_hyperbolas_and_circles() {
    let depth = |y: f64, z: f64| (wall_radius(y).powi(2) - z * z).sqrt() - 0.6;
    builds_its_closed_form(
        &against_the_frustum(
            "B1",
            (brick_at((0.6, 2.0), (0.3, 0.8), (-0.2, 0.2)), 0.28),
            simpson(&|y| simpson(&|z| depth(y, z), -0.2, 0.2), 0.3, 0.8),
            vec![
                ("in the bite", Point3::new(0.65, 0.7, 0.0), (true, true)),
                ("inside the wall", Point3::new(0.5, 0.7, 0.0), (true, false)),
                ("off the wall", Point3::new(1.5, 0.5, 0.0), (false, true)),
                (
                    "beside the brick",
                    Point3::new(0.65, 0.7, 0.3),
                    (true, false),
                ),
            ],
        ),
        Meshes::Yes,
    );
}

/// **C3: a plane parallel to a generator cuts a parabola**, through
/// `(0.5, 0.5, 0)`.
#[test]
fn a_cut_parallel_to_a_generator_builds_on_its_parabola() {
    builds_its_closed_form(&c3(), Meshes::Yes);
}

/// [`a_cut_parallel_to_a_generator_builds_on_its_parabola`]'s pose.
fn c3() -> Pose {
    let turn =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), -0.5_f64.atan());
    let other = posed(
        "C3's brick",
        brick((0.0, 6.0), (-3.0, 3.0), (-3.0, 3.0), Tol::witness()),
        Affine3::translation(Vec3::new(0.5, 0.5, 0.0)) * turn,
    );
    against_the_frustum(
        "C3",
        (other, 216.0),
        simpson(&|y| past_chord(wall_radius(y), 0.25 + 0.5 * y), 0.0, 1.0),
        vec![
            ("past the cut", Point3::new(0.6, 0.5, 0.0), (true, true)),
            ("before the cut", Point3::new(0.4, 0.5, 0.0), (true, false)),
            ("off the wall", Point3::new(0.9, 0.5, 0.0), (false, true)),
        ],
    )
}

/// **A hex nut's operands**: the blank of radius `1.35` over `y ∈ [0, 1]`
/// under a 45° chamfer cone (radius `0.95` at `y = 1`, `1.35` at
/// `y = 0.6`), and the hexagonal prism of apothem 1 past both its ends.
fn nut_operands() -> (AtRestBody<f64>, AtRestBody<f64>) {
    nut_operands_of(6, 0.0)
}

/// [`nut_operands`] with a prism of `sides` flats, its first corner `turned`
/// radians from the blank's seam. At zero they meet, and the nut has no
/// vertex between two corners of a flat. Turned, the seam ends inside a
/// flat's hyperbola, at a corner of the chamfer and that one flat.
fn nut_operands_of(sides: u32, turned: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let half = std::f64::consts::PI / f64::from(sides);
    let tol = Tol::witness();
    // Past the prism's corners.
    let wide = f64::max(1.35, 1.0 / half.cos() + 0.03);
    let blank = {
        let lp = ProfileLoop::polygon(
            [
                (0.0, 0.0),
                (wide, 0.0),
                (wide, 1.95 - wide),
                (0.95, 1.0),
                (0.0, 1.0),
            ]
            .map(|(x, y)| Point2::new(x, y)),
        );
        let body = revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol)
            .unwrap()
            .body;
        finished("the chamfered blank", body, tol)
    };
    let hex = {
        // Extruded along `z`, then turned onto `y` over `[−1, 2]`.
        let corner = 1.0 / half.cos();
        let lp = ProfileLoop::polygon((0..sides).map(|k| {
            let (s, c) = (2.0 * half * f64::from(k) + turned).sin_cos();
            Point2::new(corner * c, corner * s)
        }));
        let raw = sweep::test_support::extruded(profile::SketchPlane::xy(), vec![lp], 3.0, tol);
        posed(
            "the hexagonal prism",
            raw,
            Affine3::translation(Vec3::new(0.0, -1.0, 0.0))
                * Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(1.0, 0.0, 0.0),
                    -std::f64::consts::FRAC_PI_2,
                ),
        )
    };
    (blank, hex)
}

/// The volume of a chamfered nut of apothem `a` and height `h`, whose 45°
/// chamfer meets its top at radius `top`: the hexagon's prism less, over
/// each of the hexagon's points past `top`, the cone's drop `r − top`.
fn nut_volume(a: f64, h: f64, top: f64) -> f64 {
    nut_volume_of(6, a, h, top)
}

/// [`nut_volume`] of a nut with `sides` flats.
fn nut_volume_of(sides: u32, a: f64, h: f64, top: f64) -> f64 {
    let half = std::f64::consts::PI / f64::from(sides);
    let polygon = f64::from(sides) * a * a * half.tan();
    let past = |t: f64| {
        let f = |r: f64| r.powi(3) / 3.0 - top * r * r / 2.0;
        f(a / t.cos()) - f(top)
    };
    polygon * h - 2.0 * f64::from(sides) * simpson(&past, 0.0, half)
}

/// **A hex nut's chamfer.** [`nut_operands`]' intersection:
/// each flat, a plane parallel to the axis, takes a hyperbola's arc
/// between two corners, and the six arcs ring the cone face. The blank
/// is the hexagon less, over each of its points past `r = 0.95`, the
/// cone's drop `r − 0.95` there.
#[test]
fn a_hex_nuts_chamfer_builds_on_six_hyperbolas() {
    use std::f64::consts::FRAC_PI_6;
    let (blank, hex) = nut_operands();
    let hexagon = 6.0 * FRAC_PI_6.tan();
    // The blank: a cylinder of radius 1.35 under the chamfer's frustum.
    let vc = std::f64::consts::PI
        * (0.6 * 1.35 * 1.35 + 0.4 / 3.0 * (1.35 * 1.35 + 1.35 * 0.95 + 0.95 * 0.95));
    let (s, c) = FRAC_PI_6.sin_cos();
    let nut = Pose {
        name: "the hex nut",
        cone: blank,
        other: hex,
        volumes: (vc, 3.0 * hexagon, nut_volume(1.0, 1.0, 0.95)),
        points: vec![
            ("on the axis", Point3::new(0.0, 0.5, 0.0), (true, true)),
            (
                "at a corner over the chamfer",
                Point3::new(1.12, 0.9, 0.0),
                (false, true),
            ),
            (
                "at a corner under the chamfer",
                Point3::new(1.12, 0.5, 0.0),
                (true, true),
            ),
            (
                "past a flat",
                Point3::new(1.1 * c, 0.5, 1.1 * s),
                (true, false),
            ),
        ],
    };
    builds_its_closed_form(&nut, Meshes::Yes);
}

/// The cone of radius and height 1 on the plane `y = 0`, its apex at
/// `(0, 1, 0)`.
fn unit_cone() -> AtRestBody<f64> {
    cone_of_height(1.0)
}

/// [`unit_cone`], `size` times as large.
fn cone_of_height(size: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let corners = [(0.0, 0.0), (size, 0.0), (0.0, size)];
    let lp = ProfileLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)));
    let body = revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    finished("the cone", body, tol)
}

/// [`near_axis_of`] the metre cone.
fn near_axis(d: f64) -> Pose {
    near_axis_of(1.0, d)
}

/// [`cone_of_height`] `size` against the half-space brick whose face stands
/// `off` its axis: past it, at `size` 1 and `d = off`, the integral of the
/// section `√(1 − t²) − t²·acosh(1/t)` over `t ∈ [d, 1]`.
fn near_axis_of(size: f64, off: f64) -> Pose {
    let d = off / size;
    let whole = std::f64::consts::FRAC_PI_3;
    let chord = d * (1.0 - d * d).sqrt();
    let past = whole / 2.0 - (chord + d.asin()) / 2.0
        + d.powi(3) / 3.0 * (1.0 / d).acosh()
        + (d.asin() - chord) / 6.0;
    let cube = size.powi(3);
    let at = |x: f64, y: f64| Point3::new(x * size, y * size, 0.0);
    Pose {
        name: "near the axis",
        cone: cone_of_height(size),
        other: brick_at(
            (off, 2.0 * size),
            (-0.5 * size, 1.5 * size),
            (-2.0 * size, 2.0 * size),
        ),
        volumes: (whole * cube, (2.0 - d) * 8.0 * cube, past * cube),
        points: vec![
            ("past the cut", at(0.3, 0.3), (true, true)),
            ("before the cut", at(-0.3, 0.3), (true, false)),
            ("off the wall", at(0.9, 0.5), (false, true)),
        ],
    }
}

/// [`unit_cone`] cut by the plane parallel to its generator toward `−x`,
/// `w` inside it at every height: a parabola whose vertex stands `w/2`
/// under the apex. The overlap is integrated over the cone's own discs,
/// the disc of radius `r` past the chord `w − r` from its centre, in the
/// root of the depth under the vertex, where the integrand is smooth.
fn near_apex_parabola(w: f64) -> Pose {
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        -std::f64::consts::FRAC_PI_4,
    );
    let past = simpson(
        &|u| 2.0 * u * past_chord(w / 2.0 + u * u, w / 2.0 - u * u),
        0.0,
        (1.0 - w / 2.0).sqrt(),
    );
    Pose {
        name: "a parabola near the apex",
        cone: unit_cone(),
        other: posed(
            "the brick along a generator",
            brick((0.0, 6.0), (-3.0, 3.0), (-3.0, 3.0), Tol::witness()),
            Affine3::translation(Vec3::new(w - 1.0, 0.0, 0.0)) * turn,
        ),
        volumes: (std::f64::consts::FRAC_PI_3, 216.0, past),
        points: vec![
            ("past the cut", Point3::new(0.0, 0.5, 0.0), (true, true)),
            (
                "between the cut and the generator",
                Point3::new(w / 2.0 - 0.5, 0.5, 0.0),
                (true, false),
            ),
            ("off the wall", Point3::new(0.6, 0.5, 0.0), (false, true)),
        ],
    }
}

/// **A cut near a cone's axis builds as one at a distance does**
/// ([`near_axis`]), down to a tenth of a millimetre: the hyperbola turns
/// within `d` of the apex and runs a metre down either side, its speed
/// ranging over eight orders, and stays one smooth edge that every tier
/// reads, at rest and moved. The nearest cut is not asked at the least ε,
/// where the moved body's pcurve is not read
/// (`work/pcert/a-moved-arc-beside-a-cones-axis-escalates-its-pcurve-at-a-fine-epsilon.md`);
/// [`a_metre_cone_cut_beside_its_axis_is_read`] asks a nearer one there, of
/// tier 3′ alone. Red where the meeting walk reads a piece of the arc at the
/// whole carrier's bounds.
#[test]
fn a_cut_near_a_cones_axis_builds_as_one_far_from_it_does() {
    builds_its_closed_form(&near_axis(3e-2), Meshes::Yes);
    builds_its_closed_form(&near_axis(1e-2), Meshes::NotAsked);
    match test_utils::eps_row(Tol::witness().eps()).as_str() {
        "1e-6" | "1e-9" => builds_its_closed_form(&near_axis(1e-4), Meshes::NotAsked),
        "least" => test_utils::vacuity::clause_not_asked(
            "a_cut_near_a_cones_axis_builds_as_one_far_from_it_does",
            "the cut 1e-4 off",
            "once moved, its pcurve is not read at the least ε",
        ),
        other => panic!("no cut is tabled at ε {other}"),
    }
}

/// Every op of `pose` in both orders builds a body that tier 3′ reads, its
/// volume within `2ε` times its area of its closed form, pad and all.
/// [`builds_its_closed_form`]'s budget is a metre body's, which a body a
/// tenth of a millimetre long passes whatever its shape.
fn reads_in_every_op(name: &str, pose: &Pose) {
    let tol = Tol::witness();
    let (vc, vo, vab) = pose.volumes;
    for (op, cone_first) in OPS {
        let label = format!("{name}, {op:?}, cone first: {cone_first}");
        let (a, b, va, vb) = if cone_first {
            (&pose.cone, &pose.other, vc, vo)
        } else {
            (&pose.other, &pose.cone, vo, vc)
        };
        let want = match op {
            BooleanOp::Union => va + vb - vab,
            BooleanOp::Intersect => vab,
            BooleanOp::Subtract => va - vab,
        };
        let built =
            front_door(op, a, b, tol).unwrap_or_else(|e| panic!("{label}: the op refused {e:?}"));
        let out = (built.body()).unwrap_or_else(|| panic!("{label}: an empty result"));
        assert_eq!(
            topo::validate_pseudomanifold(&out.body, out.contacts(), tol),
            Ok(()),
            "{label}"
        );
        // Measured to the width that the claim asks.
        let most =
            tol.eps() * topo::test_support::pinned_volume(&label, &out.body, tol).surface_area;
        let read = measured_within(&out.body, tol, most)
            .unwrap_or_else(|e| panic!("{label}: {e:?}"))
            .enclosure;
        let off = (read.volume - want).abs() + read.volume_pad;
        assert!(
            off <= 2.0 * most,
            "{label}: volume {:e}, as far as {off:e} from its closed form, past {most:e} twice",
            read.volume
        );
    }
}

/// How far off its axis a metre cone is cut, by the run's ε, down to the
/// nearest that is known to read both as built and turned and moved. An ε of
/// no row here fails.
fn metre_cone_cuts() -> &'static [f64] {
    match test_utils::eps_row(Tol::witness().eps()).as_str() {
        "1e-6" => &[1e-3, 1e-4],
        "1e-9" => &[1e-6],
        "least" => &[1e-5],
        other => panic!("no cut is tabled at ε {other}"),
    }
}

/// **A metre cone cut close beside its axis is read by tier 3′**
/// ([`near_axis`], [`metre_cone_cuts`]). Red where the meeting walk spends
/// its piece budget on the edges of the arc, which turns within `d` of the
/// apex.
#[test]
fn a_metre_cone_cut_beside_its_axis_is_read() {
    for &d in metre_cone_cuts() {
        reads_in_every_op(&format!("a metre cone cut {d:e} off"), &near_axis(d));
    }
}

/// [`a_metre_cone_cut_beside_its_axis_is_read`], turned and moved.
#[test]
fn a_moved_metre_cone_cut_beside_its_axis_is_read() {
    for &d in metre_cone_cuts() {
        let pose = near_axis(d).moved(askew());
        reads_in_every_op(&format!("a moved metre cone cut {d:e} off"), &pose);
    }
}

/// The cone a tenth of a millimetre high, cut a micron off its axis.
fn small_cone_cut() -> Pose {
    near_axis_of(1e-4, 1e-6)
}

/// At ε 1e-6 the cut's micron is the band's zero, and nothing is asked of it.
fn the_microns_are_the_band(row: &str) -> bool {
    let down = Tol::witness().eps() >= 1e-6;
    if down {
        test_utils::vacuity::stood_down(row, "the small cone: its cut is within ε of its axis");
    }
    down
}

/// **A cone a tenth of a millimetre high, cut a micron off its axis, is read
/// by tier 3′**, as [`a_metre_cone_cut_beside_its_axis_is_read`].
#[test]
fn a_small_cone_cut_beside_its_axis_is_read() {
    if !the_microns_are_the_band("a_small_cone_cut_beside_its_axis_is_read") {
        reads_in_every_op("the small cone", &small_cone_cut());
    }
}

/// [`a_small_cone_cut_beside_its_axis_is_read`], turned and moved.
#[test]
fn a_moved_small_cone_cut_beside_its_axis_is_read() {
    if !the_microns_are_the_band("a_moved_small_cone_cut_beside_its_axis_is_read") {
        reads_in_every_op("the moved small cone", &small_cone_cut().moved(askew()));
    }
}

/// **A parabola turning close under the apex builds**
/// ([`near_apex_parabola`]), its vertex from 25 mm to 1 mm under it on a
/// cone a metre high. Red where one span turns through more than a right
/// angle: its middle control then reaches the apex's height. The nearer
/// two are red where an image's envelope is read in even parts alone: one
/// of them holds the cone's axis in its box. A plane within ten thousand
/// times the run's ε of the generator is not asked: its section owes a
/// tube that cannot pass
/// (`work/pcert/a-section-turning-micrometres-from-an-apex-owes-a-tube-that-cannot-pass.md`).
#[test]
fn a_parabola_near_the_apex_builds() {
    for w in [0.05, 0.01, 0.002] {
        if w < 1e4 * Tol::witness().eps() {
            println!("SKIPPED w {w}: its section owes the tube");
            continue;
        }
        builds_its_closed_form(&near_apex_parabola(w), Meshes::Yes);
    }
}

/// **An open conic's cut builds wherever it stands**: each pose with both
/// operands turned about an axis askew to all three and moved off the
/// origin. Red where a certificate reads the arc's pieces in boxes along
/// the axes without cutting them to the carrier.
#[test]
fn an_open_conics_cut_builds_moved_and_turned() {
    for pose in [
        c2(),
        c2_far(),
        c3(),
        near_axis(3e-2),
        near_apex_parabola(0.05),
    ] {
        builds_its_closed_form(&pose.moved(askew()), Meshes::Yes);
    }
}

/// **A chamfered hex nut moved in on every chart is a nut again.** The
/// general offset door moves the flats, the chamfer and both ends in
/// together by `t`, and each edge between a flat and the chamfer, a
/// hyperbola's arc, to another's. What stands is the nut of apothem
/// `1 − t` and height `1 − 2t`, its chamfer meeting its top at
/// `0.95 + t − t·√2`.
#[test]
fn a_chamfered_hex_nut_moves_in_to_a_smaller_nut() {
    let tol = Tol::witness();
    let (blank, hex) = nut_operands();
    let mut nut = topo::intersect(&blank, &hex, tol)
        .unwrap_or_else(|e| panic!("the nut builds: {e}"))
        .body()
        .expect("the nut is a body")
        .body
        .clone()
        .into_body();
    let t = 0.05;
    let mut charts: Vec<(topo::SurfaceKey, topo::ChartMove<f64>)> = Vec::new();
    for (key, face) in nut.faces() {
        match charts.iter_mut().find(|(s, _)| *s == face.surface) {
            Some((_, chart)) => chart.faces.push(key),
            None => charts.push((
                face.surface,
                topo::ChartMove {
                    faces: vec![key],
                    distance: face.sense.signed(-t),
                },
            )),
        }
    }
    let moves: Vec<_> = charts.into_iter().map(|(_, chart)| chart).collect();
    let band = geom_core::Band::linear(tol).unwrap();
    topo::offset_surfaces_together(&mut nut, &moves, band, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| {
            panic!(
                "the nut's charts move in together: {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        });
    let want = nut_volume(
        1.0 - t,
        1.0 - 2.0 * t,
        0.95 + t - t * std::f64::consts::SQRT_2,
    );
    crate::common::oracles::weighs(
        "the smaller nut",
        &finished("the smaller nut", nut, tol),
        want,
    );
}

/// **A chamfered hex nut shells**, a wall `t` thick inside every face: the nut less the nut [`a_chamfered_hex_nut_moves_in_to_a_smaller_nut`]
/// builds. A shell of faces square to, along or about one axis moves them
/// through the axial door, whose corner between two flats and the chamfer
/// is where the flats' own line meets the cone. Here a corner of the hexagon
/// stands on the blank's seam; [`a_chamfered_nut_shells_however_it_is_turned`]
/// has the seam end on a flat.
#[test]
fn a_chamfered_hex_nut_shells() {
    let tol = Tol::witness();
    let (blank, hex) = nut_operands();
    let nut = topo::intersect(&blank, &hex, tol)
        .unwrap_or_else(|e| panic!("the nut builds: {e}"))
        .body()
        .expect("the nut is a body")
        .body
        .clone();
    for t in [0.02, 0.05, 0.08] {
        let hollow = topo::shell(&nut, t, tol, geom_core::WorkAllowance::ONE).unwrap_or_else(|e| {
            panic!(
                "{t}: the nut shells: {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let inside = nut_volume(
            1.0 - t,
            1.0 - 2.0 * t,
            0.95 + t - t * std::f64::consts::SQRT_2,
        );
        let want = nut_volume(1.0, 1.0, 0.95) - inside;
        crate::common::oracles::weighs(&format!("the hollow nut, {t}"), &hollow.body, want);
    }
    // The cavity's top rim, of radius `0.95 + t − t·√2`, passes its flats
    // at `t = 0.05/(2 − √2)`, and its chamfer is six pieces from there on.
    let thick = topo::shell(&nut, 0.1, tol, geom_core::WorkAllowance::ONE).map(|_| ());
    let refusal = match thick {
        Err(topo::ShellError::Face { error, .. }) => *error,
        other => panic!("past the flats: got {other:?}"),
    };
    assert!(
        matches!(refusal, topo::ReplaceFaceError::MovedEdgesMeet { .. }),
        "past the flats: got {refusal:?}"
    );
}

/// **A chamfered nut shells however its flats stand against the blank's
/// seam**: hexagons turned from it by a hair, by 5° and to the middle of a
/// flat, and nuts of 4, 5 and 8 sides. Each has a corner of the chamfer and
/// one flat, where the seam ends, which keeps its azimuth.
#[test]
fn a_chamfered_nut_shells_however_it_is_turned() {
    let tol = Tol::witness();
    let t = 0.05;
    let top = 0.95 + t - t * std::f64::consts::SQRT_2;
    for (sides, turned) in [(6, 0.1), (6, 5.0), (6, 30.0), (4, 20.0), (5, 5.0), (8, 5.0)] {
        let what = format!("{sides} sides turned {turned} degrees");
        let (blank, prism) = nut_operands_of(sides, f64::to_radians(turned));
        let nut = topo::intersect(&blank, &prism, tol)
            .unwrap_or_else(|e| panic!("{what}: {e}"))
            .body()
            .expect("the nut is a body")
            .body
            .clone();
        let hollow = topo::shell(&nut, t, tol, geom_core::WorkAllowance::ONE).unwrap_or_else(|e| {
            panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build))
        });
        let want = nut_volume_of(sides, 1.0, 1.0, 0.95)
            - nut_volume_of(sides, 1.0 - t, 1.0 - 2.0 * t, top);
        crate::common::oracles::weighs(&what, &hollow.body, want);
    }
}

/// **A countersunk hole cut by a flat shells**: a bore of radius 0.3 under a
/// 45° countersink that opens to 0.7 at the block's top, in a block whose
/// side `x = 0.5` crosses the countersink and clears the bore. The
/// countersink's seam ends at the hyperbola's vertex, straight across the
/// flat.
#[test]
fn a_countersunk_hole_cut_by_a_flat_shells() {
    let tol = Tol::witness();
    let block = sweep::test_support::brick::<f64>((-1.0, 0.5), (0.0, 1.0), (-1.0, 1.0), tol);
    let block = finished("the block", block, tol);
    let lp = ProfileLoop::polygon(
        [(0.0, -0.5), (0.3, -0.5), (0.3, 0.6), (1.2, 1.5), (0.0, 1.5)]
            .map(|(x, y)| Point2::new(x, y)),
    );
    let tool = revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let tool = finished("the countersink's tool", tool, tol);
    let part = topo::subtract(&block, &tool, tol)
        .unwrap_or_else(|e| panic!("the hole builds: {e}"))
        .body()
        .expect("the part is a body")
        .body
        .clone();
    // The block of `x ∈ (−1 + t, 0.5 − t)` over `(t, 1 − t)`, less the hole
    // grown by `t`, slice by slice.
    let volume = |t: f64| {
        let side = 0.5 - t;
        let hole = |r: f64| {
            let disc = std::f64::consts::PI * r * r;
            if r <= side {
                return disc;
            }
            disc - r * r * (side / r).acos() + side * (r * r - side * side).sqrt()
        };
        // The countersink's radius is `y + sink`: it leaves the bore, and
        // reaches the flat, at these heights.
        let sink = t * std::f64::consts::SQRT_2 - 0.3;
        let (leaves, reaches) = (0.3 + t - sink, side - sink);
        (1.5 - 2.0 * t) * (2.0 - 2.0 * t) * (1.0 - 2.0 * t)
            - hole(0.3 + t) * (leaves - t)
            - simpson(&|y| hole(y + sink), leaves, reaches)
            - simpson(&|y| hole(y + sink), reaches, 1.0 - t)
    };
    crate::common::oracles::weighs("the part", &part, volume(0.0));
    for t in [0.02, 0.05] {
        let hollow = topo::shell(&part, t, tol, geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{t}: {}", e.render(geom_brep::recourse::Reading::Build)));
        let what = format!("the part shelled {t}");
        crate::common::oracles::weighs(&what, &hollow.body, volume(0.0) - volume(t));
    }
}
