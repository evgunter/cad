//! **What a face's cover leaves out, on bodies at the worst their certificate
//! allows** ([`super::face_own_error`]): each vertex ε off its carriers' ends and
//! each surface ε off its carriers. For one face of each kind the rows compare
//! what the pair readings read of a length with the greatest and the least of it
//! over points of the face. The two differ by near 2ε at the worst, and never by
//! more.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom::cover::Around;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::super::depth_gap;
use super::face_own_error;
use crate::body::Body;
use crate::boxes::tests::torus_wall;
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::test_support_fixtures::{CylFrame, cone_cap, cyl_wall_sheet, prism_z, sphere_cap};

/// The torus patch's window.
const TORUS_U: (f64, f64) = (0.2, 1.5);
const TORUS_V: (f64, f64) = (-0.4, 0.9);

type Built = (Body<f64>, FaceKey);

/// How near ε each error is put.
const NEAR: f64 = 0.99;

fn faces() -> Vec<(&'static str, Built)> {
    let tol = Tol::witness();
    let plane = prism_z::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (1.2, 0.8), (0.0, 1.0)],
        0.0,
        1.0,
        tol,
    );
    let mut wall = Body::new();
    let on_wall = cyl_wall_sheet(
        &mut wall,
        CylFrame::canonical(0.7),
        (0.2, 1.7),
        (0.0, 0.9),
        tol,
    );
    let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
    vec![
        ("plane", (plane.body, plane.top_face)),
        ("cylinder", (wall, on_wall)),
        ("sphere", sphere_cap(0.3, tol)),
        (
            "torus",
            torus_wall(Point3::origin(), z, x, 1.0, 0.3, TORUS_U, TORUS_V),
        ),
    ]
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v / v.norm()
}

fn aim(v: Vec3<f64>) -> UnitVec3<f64> {
    UnitVec3::stated(unit(v)).unwrap()
}

/// The point of `surface`'s spine under `p` and how far `surface` stands from
/// it; for a plane, a point as far below as the plane is.
fn spine(surface: &Surface<f64>, p: Point3<f64>) -> (Point3<f64>, f64) {
    let along = |o: Point3<f64>, a: Vec3<f64>| o + a * (p - o).dot(a);
    match surface {
        Surface::Plane { frame, .. } => {
            let n = unit(frame.axis());
            (p - n * ((p - frame.origin()).dot(n) + 1.0), 1.0)
        }
        Surface::Cylinder { frame, radius } => {
            (along(frame.origin(), unit(frame.axis())), radius.get())
        }
        Surface::Sphere { frame, radius } => (frame.origin(), radius.get()),
        Surface::Torus { frame, ring } => {
            let (o, a) = (frame.origin(), unit(frame.axis()));
            let core = o + unit(p - along(o, a)) * ring.major_radius();
            (core, ring.minor_radius())
        }
        other => panic!("no spine read of {:?}", other.kind()),
    }
}

/// The surface's outward normal at `p`, and `p`'s foot on it.
fn normal_and_foot(surface: &Surface<f64>, p: Point3<f64>) -> (Vec3<f64>, Point3<f64>) {
    let (s, r) = spine(surface, p);
    let n = unit(p - s);
    (n, s + n * r)
}

/// `surface` moved out by `by` along its normal.
fn offset(surface: &Surface<f64>, by: f64) -> Surface<f64> {
    let tol = Tol::witness();
    match *surface {
        Surface::Plane { frame, .. } => Surface::Plane {
            frame: geom::Frame::new(
                frame.origin() + unit(frame.axis()) * by,
                frame.axis(),
                frame.u_ref(),
            ),
        },
        Surface::Cylinder { frame, radius } => Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(radius.get() + by, tol),
        },
        Surface::Sphere { frame, radius } => Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(radius.get() + by, tol),
        },
        Surface::Torus { frame, ring } => Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(ring.major_radius(), ring.minor_radius() + by, tol),
        },
        ref other => panic!("no offset of {:?}", other.kind()),
    }
}

/// Unit directions spread over the sphere.
fn directions(n: u32) -> impl Iterator<Item = Vec3<f64>> {
    (0..n).map(move |k| {
        let z = 1.0 - (2.0 * f64::from(k) + 1.0) / f64::from(n);
        let (r, u) = ((1.0 - z * z).sqrt(), 2.399_963 * f64::from(k));
        Vec3::new(r * geom_core::Real::cos(u), r * geom_core::Real::sin(u), z)
    })
}

/// The face's stored surface moved by `sink` along its normal, and its `k`th
/// vertex by `shift(k, normal)`.
fn displaced(
    (body, face): &Built,
    sink: f64,
    shift: impl Fn(usize, Vec3<f64>) -> Vec3<f64>,
) -> Built {
    let mut body = body.clone();
    let key = body.faces[*face].surface;
    let surface = body.proven_face(*face).surface().unwrap().clone();
    let corners: Vec<_> = body
        .proven_face(*face)
        .boundary()
        .map(|m| body.vertices[m.vertex()].point)
        .collect();
    for (k, corner) in corners.into_iter().enumerate() {
        let p = body.points[corner];
        body.points[corner] = p + shift(k, normal_and_foot(&surface, p).0);
    }
    assert!(body.describe_slot_for_tests(key, offset(&surface, sink)));
    (body, *face)
}

/// Points of the face's surface inside `feet`, the feet of its boundary: on a
/// plane and a wall between each two, on the cap below its rim down to the pole,
/// and over the torus patch's window.
fn inside(surface: &Surface<f64>, feet: &[Point3<f64>]) -> Vec<Point3<f64>> {
    let on = |p| normal_and_foot(surface, p).1;
    let ways = [0.25, 0.5, 0.75, 1.0];
    match surface {
        Surface::Sphere { frame, radius } => {
            let pole = frame.origin() - unit(frame.axis()) * radius.get();
            let down = |&f: &Point3<f64>| ways.map(|s| on(f + (pole - f) * s));
            feet.iter().flat_map(down).collect()
        }
        Surface::Torus { frame, ring } => {
            let (a, x) = (unit(frame.axis()), unit(frame.u_ref()));
            let y = a.cross(x);
            let grid = (0..=12).flat_map(|i| (0..=12).map(move |j| (i, j)));
            let at = |(i, j): (u32, u32)| {
                let (u, v) = (
                    TORUS_U.0 + (TORUS_U.1 - TORUS_U.0) * f64::from(i) / 12.0,
                    TORUS_V.0 + (TORUS_V.1 - TORUS_V.0) * f64::from(j) / 12.0,
                );
                let (cos, sin) = (geom_core::Real::cos, geom_core::Real::sin);
                let out: Vec3<f64> = x * cos(u) + y * sin(u);
                let r = ring.minor_radius();
                frame.origin() + out * (ring.major_radius() + r * cos(v)) + a * (r * sin(v))
            };
            grid.map(at).collect()
        }
        _ => {
            let feet: Vec<_> = feet.iter().step_by(5).copied().collect();
            let between = |&f: &Point3<f64>| {
                let to = |&g: &Point3<f64>| ways.map(|s| on(f + (g - f) * s));
                feet.iter().flat_map(to).collect::<Vec<_>>()
            };
            feet.iter().flat_map(between).collect()
        }
    }
}

/// Points of the face: of its surface inside the feet of its boundary
/// ([`inside`]) and of its strip, along each edge's carrier and from each end of
/// it to its vertex, each with its foot and the middle between.
fn points_of((body, face): &Built) -> Vec<Point3<f64>> {
    let f = body.proven_face(*face);
    let surface = f.surface().unwrap();
    let mut boundary = Vec::new();
    for member in f.boundary() {
        let BoundaryMember::Edge { edge, .. } = member else {
            panic!("a fixture's face has no lone vertex");
        };
        let curve = edge.certified().unwrap();
        let (t0, t1) = curve.params();
        let at = |s: f64| curve.carrier().eval(t0 + (t1 - t0) * s);
        boundary.extend((0..=16).map(|k| at(f64::from(k) / 16.0)));
        let ends = edge.record();
        let vertex = |he| body.points[body.vertices[body.half_edges[he].start].point];
        for v in [vertex(ends.he_plus), vertex(ends.he_minus)] {
            let c = [at(0.0), at(1.0)]
                .into_iter()
                .min_by(|a, b| (*a - v).norm().total_cmp(&(*b - v).norm()))
                .unwrap();
            boundary.extend((0..=4).map(|k| c + (v - c) * (f64::from(k) / 4.0)));
        }
    }
    let foot = |&b: &Point3<f64>| normal_and_foot(surface, b).1;
    let feet: Vec<_> = boundary.iter().map(foot).collect();
    let middles = boundary.iter().zip(&feet).map(|(&b, &f)| f + (b - f) * 0.5);
    let mut points: Vec<_> = middles.collect();
    points.extend(inside(surface, &feet));
    points.extend(feet);
    points.extend(boundary);
    points
}

/// `p`'s distance from `around`; a line's direction need not be unit.
fn distance(around: &Around<f64>, p: Point3<f64>) -> f64 {
    let off = |o: Point3<f64>, a: Vec3<f64>| {
        let a = unit(a);
        let h = (p - o).dot(a);
        ((p - o - a * h).norm(), h)
    };
    match around {
        Around::Point(q) => (p - *q).norm(),
        Around::Line(line) => off(line.origin, line.dir.get()).0,
        Around::Circle(core) => {
            let (r, h) = off(core.axis.origin, core.axis.dir.get());
            ((r - core.radius).powi(2) + h.powi(2)).sqrt()
        }
        Around::Meridian(_) => panic!("only a cone proposes a line off its axis"),
    }
}

/// **How far the face stands past what the pair readings read of the face**, at
/// the worst of its lengths.
fn left_out(built: &Built) -> f64 {
    left_out_of(built, &points_of(built))
}

/// As [`left_out`], of the face's `points`.
fn left_out_of(built: &Built, points: &[Point3<f64>]) -> f64 {
    let (body, face) = built;
    let band = Band::linear(Tol::witness()).unwrap();
    let past = |(lo, hi): (f64, f64), m: &dyn Fn(Point3<f64>) -> f64| {
        let past = points.iter().map(|&p| (m(p) - hi).max(lo - m(p)));
        past.fold(f64::NEG_INFINITY, f64::max)
    };
    let from = points[0];
    let normal = normal_and_foot(body.proven_face(*face).surface().unwrap(), from).0;
    let along = [normal, -normal]
        .into_iter()
        .chain(directions(60))
        .map(|d| {
            let aim = aim(d);
            let cover = crate::cover::face_cover_toward(body, *face, band, aim).unwrap();
            past(cover.range_along(from, aim.get()), &|p| {
                (p - from).dot(aim.get())
            })
        });
    let read = depth_gap::face_read(body, *face, band).unwrap();
    let mut sites = read.cover().about();
    for d in [normal, -normal].into_iter().chain(directions(20)) {
        let at = from + d * 0.37;
        let dir = aim(d.cross(Vec3::new(0.31, 0.45, 0.84)));
        sites.push(Around::Point(at));
        sites.push(Around::Line(geom::Line { origin: at, dir }));
    }
    let about = sites.iter().map(|site| {
        let lo = depth_gap::least_on(body, *face, &read, site, band).unwrap();
        let hi = depth_gap::greatest_on(&read, site).unwrap();
        past((lo, hi), &|p| distance(site, p))
    });
    along.chain(about).fold(f64::NEG_INFINITY, f64::max)
}

/// **On a body at the worst its certificate allows, a cover's readings leave out
/// near 2ε of the face, and no more.** The surface is a hair under ε to one side
/// of its carriers and each vertex a hair under ε to the other. Red at the lower
/// bound where the fixture no longer reaches the allowance, and at the upper
/// where the allowance does not hold the face.
#[test]
fn a_face_at_its_worst_stands_near_two_epsilon_past_its_readings_and_no_more() {
    let eps = Tol::witness().eps();
    let e = NEAR * eps;
    for (kind, built) in faces() {
        let mut worst = f64::NEG_INFINITY;
        for side in [1.0, -1.0] {
            let past = left_out(&displaced(&built, -side * e, |_, n| n * (side * e)));
            assert!(
                past <= 2.0 * eps,
                "{kind}, side {side}: {past:e} past, ε {eps:e}"
            );
            worst = worst.max(past);
        }
        assert!(worst >= 1.9 * eps, "{kind}: only {worst:e} past, ε {eps:e}");
    }
}

/// **A copy carried by a rigid motion leaves out no more** than the face it
/// copies: near 2ε, and not past it. The points are the first face's own,
/// carried by the motion, so a copy put elsewhere is red too.
#[test]
fn a_moved_copy_of_a_face_at_its_worst_stands_no_further_past_its_readings() {
    let eps = Tol::witness().eps();
    let e = NEAR * eps;
    let turn = geom_core::RigidMotion::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        aim(Vec3::new(0.4, 0.7, 0.2)),
        0.9,
    );
    let motion = turn.unwrap().translated(Vec3::new(0.6, 1.1, -0.4)).unwrap();
    for (kind, built) in faces() {
        let mut worst = f64::NEG_INFINITY;
        for side in [1.0, -1.0] {
            let first = displaced(&built, -side * e, |_, n| n * (side * e));
            let points: Vec<_> = (points_of(&first).into_iter())
                .map(|p| motion.transform_point(p))
                .collect();
            let moved = crate::transform::transform_rigid(&first.0, &motion).unwrap();
            let past = left_out_of(&(moved, first.1), &points);
            assert!(
                past <= 2.0 * eps,
                "{kind}, side {side}: {past:e} past, ε {eps:e}"
            );
            worst = worst.max(past);
        }
        assert!(worst >= 1.9 * eps, "{kind}: only {worst:e} past, ε {eps:e}");
    }
}

/// **However each vertex is moved by a hair under ε, a cover's readings leave out
/// no more than 2ε of the face.**
#[test]
fn a_face_whose_vertices_stand_off_any_way_is_within_two_epsilon_of_its_readings() {
    let eps = Tol::witness().eps();
    let e = NEAR * eps;
    let ways: Vec<_> = directions(24).collect();
    for (kind, built) in faces() {
        for (round, side) in (0..ways.len()).zip([1.0, -1.0].into_iter().cycle()) {
            let shift = |k: usize, _| ways[(round + 7 * k) % ways.len()] * e;
            let past = left_out(&displaced(&built, side * e, shift));
            assert!(
                past <= 2.0 * eps,
                "{kind}, round {round}: {past:e} past, ε {eps:e}"
            );
        }
    }
}

/// **The allowance is 2ε for the kinds the rows above hold, and none for a
/// cone.**
#[test]
fn a_face_is_allowed_two_epsilon_and_a_cone_nothing_of_its_own() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for (kind, (body, face)) in faces() {
        let own = face_own_error(&body, face, band).map(geom_core::BandWidth::get);
        assert_eq!(own, Some(2.0 * band.zero()), "{kind}");
    }
    let (body, face) = cone_cap(0.5, 1.0, tol);
    assert!(face_own_error(&body, face, band).is_none());
}
