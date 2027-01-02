//! [`along_faces`] against faces whose meeting is known in closed form:
//! the direction and its error hold the true one, and where the faces do
//! not say, nothing is read.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use super::*;
use geom::{Curve3, Frame, NurbsCurve3, Radius, Surface};
use geom_core::Tol;
use geom_core::spline::KnotVector;

type P = Point3<f64>;
type V = Vec3<f64>;

fn tol() -> Tol {
    Tol::witness()
}

/// [`super::along_faces`] of an edge a metre long, at the run's band.
fn along_faces(
    faces: [&Surface<f64>; 2],
    edge: &Curve3<f64>,
    p: P,
    toward: (f64, f64),
) -> Option<Heading<f64>> {
    let metre = geom_core::test_support::fixture_lever(1.0);
    let band = Band::linear(tol()).unwrap();
    let sheets = faces.map(|surface| Sheet::at(surface, p));
    super::along_faces((&sheets, [None; 2]), edge, p, toward, (metre, band)).ok()
}

/// The most a direction between two faces that cross can stand from the
/// true one.
fn turn(got: &Heading<f64>) -> f64 {
    match got.error {
        Some(DirError::Across { turn, .. }) => turn,
        got => panic!("the faces cross: {got:?}"),
    }
}

/// Past the direction's error, what the row's own arithmetic rounds by.
const ROUNDS: f64 = 1e-15;

fn plane(n: V, through: P) -> Surface<f64> {
    let n = n.normalize();
    let side = if n.x.abs() < 0.9 {
        V::unit_x()
    } else {
        V::unit_y()
    };
    Surface::Plane {
        frame: Frame::new(through, n, n.cross(side).normalize()),
    }
}

/// The cylinder of radius 1 about `z`.
fn cylinder() -> Surface<f64> {
    Surface::Cylinder {
        frame: Frame::new(P::origin(), V::unit_z(), V::unit_x()),
        radius: Radius::fixture(1.0, tol()),
    }
}

fn spline(points: Vec<P>, weights: Vec<f64>, knots: Vec<f64>, degree: usize) -> Curve3<f64> {
    let knots = KnotVector::clamped(knots, degree).unwrap();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, points, weights).unwrap()))
}

/// The straight spline from `a` to `b`, over 0..1.
fn straight(a: P, b: P) -> Curve3<f64> {
    spline(vec![a, b], vec![1.0; 2], vec![0.0, 0.0, 1.0, 1.0], 1)
}

/// The unit circle at `z = 0` as a closed spline, from `x` toward `y`,
/// over 0..1.
fn round() -> Curve3<f64> {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let corners = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    spline(
        corners.map(|(x, y)| P::new(x, y, 0.0)).to_vec(),
        (0..9).map(|i| if i % 2 == 0 { 1.0 } else { w }).collect(),
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
}

/// **The error holds the true direction where the point stands off its two
/// faces and they meet at a small angle**: on the unit cylinder and a
/// plane that crosses its tangent plane at `(1, 0, 0)` at `θ`, along the
/// diagonal of it. A point `r` off both, one each way, stands `2r/θ` from
/// the edge, so the wall's normal under it is that much turned, and the
/// line of the two planes by `1/θ` of that again.
///
/// At the least angle the true direction stands past the bound with one
/// factor of `sin θ` left out.
#[test]
fn the_error_holds_the_edge_at_a_small_angle_between_its_faces() {
    let r = 0.9 * tol().eps();
    let (n1, t) = (V::unit_x(), V::new(0.0, 1.0, 1.0).normalize());
    let at = P::new(1.0, 0.0, 0.0);
    for theta in [0.03_f64, 0.2, 1.0] {
        let n2 = n1 * theta.cos() + t.cross(n1) * theta.sin();
        for (a, b) in [(r, r), (r, -r), (-r, r), (-r, -r)] {
            // The offset square to the edge that stands `a` and `b` off.
            let across = t.cross(n1);
            let p = at + n1 * a + across * ((b - a * theta.cos()) / theta.sin());
            let faces = [&cylinder(), &plane(n2, at)];
            // Long against what the ends stand off the edge, `90r/θ`, and
            // short against how the wall turns, `θ/8`, at every ε; to a place
            // on both faces.
            let mut q = at + t * (11.25 * r).sqrt();
            let along_plane = n2.cross(t);
            for _ in 0..30 {
                let (rise, slope) = (
                    q.x * q.x + q.y * q.y - 1.0,
                    2.0 * (q.x * along_plane.x + q.y * along_plane.y),
                );
                q = q - along_plane * (rise / slope);
            }
            let edge = straight(p, q);
            let got = along_faces(faces, &edge, p, (0.0, 1.0))
                .unwrap_or_else(|| panic!("θ {theta}, off ({a:e}, {b:e}): not read"));
            let off = (got.dir.get() - t).norm();
            assert!(
                off <= turn(&got) + ROUNDS,
                "θ {theta}, off ({a:e}, {b:e}): {off:e} from the edge, error {:e}",
                turn(&got)
            );
            assert!(
                theta > 0.1 || a * b > 0.0 || off > turn(&got) * theta.sin(),
                "θ {theta}: {off:e} within a factor of sin θ less"
            );
        }
    }
}

/// **The error holds on a stretched quadric, whose normal off the wall is no
/// foot's**: an elliptic cylinder and a spheroid at their round and their
/// sharp places, each crossed by a plane at small and wide angles, the point
/// off both either way. At the coarser ε the smallest angle is not read.
///
/// Red where the wall is read to turn as slowly as at its flattest place.
#[test]
fn the_error_holds_the_edge_on_a_stretched_quadric() {
    /// Both walls' least radius of curvature, `0.5²/2`.
    const SHARPEST: f64 = 0.125;
    let r = 0.9 * tol().eps();
    let upright = Frame::new(P::origin(), V::unit_z(), V::unit_x());
    let wall = Surface::EllipticCylinder {
        frame: upright,
        section: geom::SectionAxes::fixture_at(2.0, 0.5, tol()),
    };
    let egg = Surface::Spheroid {
        frame: upright,
        radii: geom::SpheroidRadii::fixture_at(0.5, 2.0, tol()),
    };
    for (what, face, axes) in [
        ("an elliptic cylinder", &wall, V::new(2.0, 0.5, 0.0)),
        ("a spheroid", &egg, V::new(0.5, 0.5, 2.0)),
    ] {
        for (azimuth, height) in [(0.0_f64, 0.0_f64), (0.1, 0.9), (0.8, 0.5), (1.5, 0.2)] {
            let ring = (1.0 - height * height).sqrt();
            let (x, y) = (axes.x * azimuth.cos(), axes.y * azimuth.sin());
            let at = if axes.z > 0.0 {
                P::new(x * ring, y * ring, axes.z * height)
            } else {
                P::new(x, y, height)
            };
            let n1 = geom_brep::implicit_gradient(face, at).normalize();
            let side = n1.cross(V::new(0.3, -0.2, 1.0)).normalize();
            let t = (side + n1.cross(side)).normalize();
            let across = t.cross(n1);
            for theta in [0.05_f64, 0.3, 1.2] {
                let n2 = n1 * theta.cos() + across * theta.sin();
                for (a, b) in [(r, r), (r, -r), (-r, r), (-r, -r)] {
                    let p = at + n1 * a + across * ((b - a * theta.cos()) / theta.sin());
                    let edge = straight(p, at + t * (1e3 * r / theta));
                    let got = along_faces([face, &plane(n2, at)], &edge, p, (0.0, 1.0));
                    // Where the point stands off by much against the wall's bend
                    // and the angle, no ball is wide enough to hold both it and
                    // one strand, and nothing is read.
                    let Some(got) = got else {
                        let coarse = r / (SHARPEST * theta * theta);
                        assert!(coarse > 1e-5, "{what} at {at:?}, θ {theta}: not read");
                        continue;
                    };
                    let off = (got.dir.get() - t).norm();
                    assert!(
                        off <= turn(&got) + ROUNDS / theta,
                        "{what} at {at:?}, θ {theta}, off ({a:e}, {b:e}): {off:e} from the \
                         edge, error {:e}",
                        turn(&got)
                    );
                }
            }
        }
    }
}

/// **The way the edge runs is read off a place on it**: a closed edge
/// leaves its one vertex both ways, and an edge is read toward either of
/// its ends from inside it, whatever slope its spline has there.
#[test]
fn an_edge_runs_the_way_its_spline_goes() {
    let (wall, floor) = (cylinder(), plane(V::unit_z(), P::origin()));
    let start = P::new(1.0, 0.0, 0.0);
    for (toward, way) in [((0.0, 1.0), 1.0), ((1.0, 0.0), -1.0)] {
        let got = along_faces([&wall, &floor], &round(), start, toward).expect("a closed edge");
        assert!(
            (got.dir.get() - V::unit_y() * way).norm() <= turn(&got) + ROUNDS,
            "{toward:?}: {got:?}"
        );
    }
    // Two planes along `x`, and a spline that leaves its start backward.
    let (a, b) = (
        plane(V::unit_z(), P::origin()),
        plane(V::unit_y(), P::origin()),
    );
    let hook = 0.1 * tol().eps();
    let x = |x: f64| P::new(x, 0.0, 0.0);
    let back = spline(
        vec![x(0.0), x(-hook), x(0.6), x(1.0)],
        vec![1.0; 4],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
    );
    let (d, _) = back.deriv(0.0).checked_direction().unwrap();
    assert!(d.x < 0.0, "the spline's own tangent points back");
    for (t, far, way) in [(0.0, 1.0, 1.0), (0.5, 1.0, 1.0), (0.5, 0.0, -1.0)] {
        let got = along_faces([&a, &b], &back, back.eval(t), (t, far)).expect("read");
        assert!(
            (got.dir.get() - V::unit_x() * way).norm() <= turn(&got) + ROUNDS,
            "from {t} toward {far}: {got:?}"
        );
    }
}

/// **Where the faces do not say, nothing is read**: two faces with one
/// tangent plane, a face with no normal at the point, and an edge no longer
/// than its ends stand off its faces. An edge as short, with its ends on them,
/// is read.
#[test]
fn what_the_faces_do_not_say_is_not_read() {
    let at = P::new(1.0, 0.0, 0.0);
    let up = straight(at, at + V::unit_z());
    let none = |faces: [&Surface<f64>; 2], edge: &Curve3<f64>, p: P, what: &str| {
        let got = along_faces(faces, edge, p, (0.0, 1.0));
        assert!(got.is_none(), "{what}: {got:?}");
    };
    let (wall, wall_tangent) = (cylinder(), plane(V::unit_x(), at));
    none(
        [&wall, &wall_tangent],
        &up,
        at,
        "a wall and its tangent plane",
    );
    let cone = Surface::Cone(geom::Cone::at_apex(
        Frame::new(P::origin(), V::unit_z(), V::unit_x()),
        geom::ConeSlope::fixture_half_angle(0.5),
    ));
    let ruling = V::new(0.5_f64.sin(), 0.0, 0.5_f64.cos());
    let from_apex = straight(P::origin(), P::origin() + ruling);
    let through = plane(V::unit_y(), P::origin());
    none([&cone, &through], &from_apex, P::origin(), "a cone's apex");
    let mid = P::origin() + ruling;
    let onward = straight(mid, mid + ruling);
    assert!(
        along_faces([&cone, &through], &onward, mid, (0.0, 1.0)).is_some(),
        "the same ruling off the apex"
    );
    let (floor, r) = (plane(V::unit_z(), P::origin()), 0.9 * tol().eps());
    let off = |y: f64| P::new(1.0 + r, y, r);
    none(
        [&wall, &floor],
        &straight(off(0.0), off(r)),
        off(0.0),
        "a short edge",
    );
    let on = P::new(1.0, 0.0, 0.0);
    let near = P::new(1e-6_f64.cos(), 1e-6_f64.sin(), 0.0);
    assert!(
        along_faces([&wall, &floor], &straight(on, near), on, (0.0, 1.0)).is_some(),
        "a micron edge between ends on its faces"
    );
}

/// The radius of the wider of [`tangent_walls`]: wide enough that at every ε
/// a stretch is short against both and long against what ε says of the gap.
const WALL: f64 = 20.0;

/// How long the rows' splines are.
const RUN: f64 = 0.03 * WALL;

/// Two cylinders tangent at the origin, both behind the plane `x = 0`: one of
/// radius `wide` about `z`, and one of `r` times that whose axis is turned
/// `phi` from `z` in the tangent plane. The gap's form on `(y, z)` is
/// `((y·cos φ − z·sin φ)²/r − y²)/wide`, zero along the two lines returned.
fn walls_of(wide: f64, phi: f64, r: f64) -> ([Surface<f64>; 2], [V; 2]) {
    let wall = |axis: V, r: f64| Surface::Cylinder {
        frame: Frame::new(P::new(-r, 0.0, 0.0), axis, V::unit_x()),
        radius: Radius::fixture(r, tol()),
    };
    let axis = V::new(0.0, phi.sin(), phi.cos());
    let walls = [wall(V::unit_z(), wide), wall(axis, r * wide)];
    // `y·cos φ − z·sin φ = ±√r·y`.
    let lines =
        [1.0, -1.0].map(|way| V::new(0.0, phi.sin(), phi.cos() - way * r.sqrt()).normalize());
    (walls, lines)
}

/// [`walls_of`], the wider of radius [`WALL`].
fn tangent_walls(phi: f64, r: f64) -> ([Surface<f64>; 2], [V; 2]) {
    walls_of(WALL, phi, r)
}

/// **Between two faces tangent at the point, the edge runs along the line
/// its spline goes by**, whatever slope the spline has there: along each of
/// the four ways the two walls' gap is zero, read off a spline that leaves a
/// fiftieth of a radian off it. A spline that goes between two of them is
/// not read.
///
#[test]
fn between_tangent_faces_an_edge_runs_where_their_gap_is_zero() {
    let at = P::origin();
    for (phi, r) in [(0.9, 0.2), (core::f64::consts::FRAC_PI_2, 0.5), (0.4, 0.6)] {
        let ([a, b], lines) = tangent_walls(phi, r);
        for u in lines.into_iter().flat_map(|u| [u, -u]) {
            let across = V::unit_x().cross(u);
            for slope in [0.0, 0.02, -0.02] {
                let toward = (u + across * slope).normalize();
                let edge = straight(at, at + toward * RUN);
                let got = along_faces([&a, &b], &edge, at, (0.0, 1.0))
                    .unwrap_or_else(|| panic!("φ {phi}, r {r}, {u:?}, slope {slope}: not read"));
                let off = (got.dir.get() - u).norm();
                assert!(
                    off < 1e-13,
                    "φ {phi}, r {r}, slope {slope}: {off:e} off {u:?}"
                );
            }
        }
        let between = (lines[0] + lines[1] * 0.9).normalize();
        for way in [between, V::unit_x().cross(between)] {
            let edge = straight(at, at + way * RUN);
            let got = along_faces([&a, &b], &edge, at, (0.0, 1.0));
            assert!(got.is_none(), "φ {phi}, r {r}, between: {got:?}");
        }
    }
}

/// **The error of a direction between tangent faces holds the edge over
/// every stretch**: from a point standing `r` off one of them, the edge
/// (where the gap's form is `r` rather than zero) is, a stretch `L` on,
/// within `area/L² + length/L` of the direction, and a third of it off. So it
/// is where the two faces' planes part by `τ` there, and the gap by `τL`.
#[test]
fn the_error_between_tangent_faces_holds_the_edge_over_every_stretch() {
    let ([a, b], lines) = tangent_walls(0.9, 0.2);
    let (u, off) = (lines[0], 0.9 * tol().eps());
    let across = V::unit_x().cross(u);
    // The second wall, its plane at the origin turned to rise along `u`.
    let axis = V::new(0.0, 0.9_f64.sin(), 0.9_f64.cos());
    let normal = (V::unit_x() - u * off).normalize();
    let radius = 0.2 * WALL;
    let leaning = Surface::Cylinder {
        frame: Frame::new(
            P::origin() - normal * radius,
            (axis - normal * normal.dot(axis)).normalize(),
            normal,
        ),
        radius: Radius::fixture(radius, tol()),
    };
    let form =
        |w: V| ((w.y * 0.9_f64.cos() - w.z * 0.9_f64.sin()).powi(2) / 0.2 - w.y * w.y) / WALL;
    // Where the point stands off one face, and where the planes part: what
    // the gap is, a stretch on, past its form. Both faces read the point as
    // far off, so the gap there can be twice that where it stands between. By
    // a constant and by the stretch.
    let raised = P::new(off, 0.0, 0.0);
    let cases = [
        ("off a face", &b, raised, [2.0, 0.0]),
        ("planes apart", &leaning, P::origin(), [0.0, 1.0]),
    ];
    for (what, second, p, [fixed, rises]) in cases {
        let got = along_faces([&a, second], &straight(p, p + u * RUN), p, (0.0, 1.0));
        let got = got.unwrap_or_else(|| panic!("{what}: not read"));
        let Some(DirError::Within { area, length }) = got.error else {
            panic!("{what}: tangent faces: {got:?}");
        };
        assert!((got.dir.get() - u).norm() < 2.0 * off, "{what}: {got:?}");
        for stretch in [0.1, 0.3, 1.0] {
            let bound = area / (stretch * stretch) + length / stretch;
            for way in [off, -off] {
                // The turn off `u` at which the form over the stretch is that.
                let gap = fixed + rises * stretch;
                let want = 2.0 * way * gap / (stretch * stretch);
                let (mut lo, mut hi) = (-0.2, 0.2);
                let at = |x: f64| form((u + across * x).normalize());
                let climbs = at(hi) > at(lo);
                for _ in 0..100 {
                    let mid = 0.5 * (lo + hi);
                    if (at(mid) > want) == climbs {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                let turned = lo.abs();
                assert!(
                    turned <= bound * (1.0 + 1e-6) && turned * 6.0 > bound,
                    "{what}, {stretch}: {turned:e} from the edge, bound {bound:e}"
                );
            }
        }
    }
}

/// **Between two faces tangent at the point, the way the edge leaves is read
/// at the shortest stretch that tells the four apart**, no shorter: a spline
/// that first strays along another of them, within what it may stand off its
/// faces, is read by the way it goes on, and one that bends to another later
/// by the way it leaves.
#[test]
fn between_tangent_faces_an_edge_is_read_where_it_first_tells_its_way() {
    let at = P::origin();
    // Walls so wide that a stretch of metres is short against both, and a gap
    // whose lesser bulge is `λ` of it. A stretch tells the four apart from
    // `√(32ε/λ)` on.
    let wide = 2000.0;
    let ([a, b], [u, w]) = walls_of(wide, 0.9, 0.2);
    let tells = (32.0 * tol().eps() / (0.6585 / wide)).sqrt();
    let bent = |first: V, then: V| {
        let points = vec![at, at + first, at + then];
        let turns = first.norm() / (first.norm() + (then - first).norm());
        spline(points, vec![1.0; 3], vec![0.0, 0.0, turns, 1.0, 1.0], 1)
    };
    for (what, edge) in [
        ("strays", bent(w * (0.4 * tells), u * 7.0)),
        ("bends", bent(u * 1.5, w * 7.0)),
    ] {
        let got = along_faces([&a, &b], &edge, at, (0.0, 1.0));
        let got = got.unwrap_or_else(|| panic!("{what}: not read"));
        assert!(
            (got.dir.get() - u).norm() < 1e-13,
            "{what}: {got:?}, not {u:?}"
        );
    }
}

/// **An edge too short for its faces to tell its direction is named so**
/// ([`Unsaid::Short`]), and does not go by its spline's slope: two planes that cross at an angle which
/// parts them by nothing over it, and two walls whose gap takes both signs and
/// is nothing over it. The same faces tell the direction of a longer one.
#[test]
fn an_edge_too_short_for_its_faces_to_tell_is_named_so() {
    let root = tol().eps().sqrt();
    let at = P::new(1.0, 0.0, 0.0);
    let (n, t) = (V::unit_x(), V::new(0.0, 0.6, 0.8));
    let sin = 0.1 * root;
    let leaning = plane(n + t.cross(n) * sin, at);
    // Tangent to the wall at the point; the gap is zero along `z = ±√2·y`.
    let across = Surface::Cylinder {
        frame: Frame::new(P::new(-1.0, 0.0, 0.0), V::unit_y(), V::unit_x()),
        radius: Radius::fixture(2.0, tol()),
    };
    let zero = V::new(0.0, 1.0, core::f64::consts::SQRT_2).normalize();
    let read = |faces: [&Surface<f64>; 2], u: V, length: f64| {
        let edge = straight(at, at + u * length);
        let extent = geom_core::test_support::fixture_lever(length);
        let band = Band::linear(tol()).unwrap();
        let sheets = faces.map(|surface| Sheet::at(surface, at));
        super::along_faces((&sheets, [None; 2]), &edge, at, (0.0, 1.0), (extent, band))
    };
    for (what, faces, u, short, long) in [
        (
            "planes",
            [&plane(n, at), &leaning],
            t,
            0.05 * root,
            1e3 * root,
        ),
        (
            "a saddle",
            [&cylinder(), &across],
            zero,
            0.3 * root,
            100.0 * root,
        ),
    ] {
        let got = read(faces, u, short);
        assert!(
            matches!(got, Err(Unsaid::Short)),
            "{what}, {short:e} long: {got:?}"
        );
        let got = read(faces, u, long);
        assert!(
            matches!(&got, Ok(way) if way.dir.get().dot(u) > 0.99),
            "{what}, {long:e} long: {got:?}"
        );
    }
}

/// **Only an edge too short is named so**: one no longer than its ends stand
/// off its two faces, and one from a point where its faces are tangent over
/// which their gap passes the band and not what the reading charges it with. A
/// long one that lies between two of the four ways is undecided, and not short.
#[test]
fn an_edge_is_named_short_for_its_length_alone() {
    let read = |faces: [&Surface<f64>; 2], edge: &Curve3<f64>, p: P, length: f64| {
        let extent = geom_core::test_support::fixture_lever(length);
        let band = Band::linear(tol()).unwrap();
        let sheets = faces.map(|surface| Sheet::at(surface, p));
        super::along_faces((&sheets, [None; 2]), edge, p, (0.0, 1.0), (extent, band))
    };
    let r = 0.9 * tol().eps();
    let off = |y: f64| P::new(1.0 + r, y, r);
    let (wall, floor) = (cylinder(), plane(V::unit_z(), P::origin()));
    let aside = straight(off(0.0), off(20.0 * r));
    let got = read([&wall, &floor], &aside, off(0.0), 20.0 * r);
    assert!(matches!(got, Err(Unsaid::Short)), "off its faces: {got:?}");
    // The gap of these is `L²/4` over a stretch `L` along either line.
    let across = Surface::Cylinder {
        frame: Frame::new(P::new(-1.0, 0.0, 0.0), V::unit_y(), V::unit_x()),
        radius: Radius::fixture(2.0, tol()),
    };
    let zero = V::new(0.0, 1.0, core::f64::consts::SQRT_2).normalize();
    let along = |at: P, u: V, length: f64| {
        let edge = straight(at, at + u * length);
        read([&wall, &across], &edge, at, length)
    };
    let root = tol().eps().sqrt();
    // 10.9 ε, past the band, where what is charged is 11.6 ε.
    let got = along(P::new(1.0 + r, 0.0, 0.0), zero, 6.6 * root);
    assert!(matches!(got, Err(Unsaid::Short)), "a saddle: {got:?}");
    let got = along(P::new(1.0, 0.0, 0.0), V::unit_y(), 100.0 * root);
    assert!(matches!(got, Err(Unsaid::Undecided)), "between: {got:?}");
}
