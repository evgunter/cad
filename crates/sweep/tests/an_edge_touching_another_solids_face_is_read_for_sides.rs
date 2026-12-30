//! **An edge of one solid touching a face of another inside both is read for
//! its sides by the gate**, whatever a record of the two says. Every touch is
//! at the origin, the face there looks along `+x`, and the edge is tangent to
//! it: a solid whose material about the edge keeps to `x ≥ 0` rests, and any
//! other overlaps.
#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::test_support::{RawEnds as _, rigid};
use geom_core::{Affine3, Interval, Mat3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use sweep::Revolution;
use sweep::test_support::{
    ball_poled_z_at, bored_block_of_arcs, brick, cylinder_of_arcs_at, extruded, lofted_cylinder,
    revolved_about_y_at, spheroid_zone,
};
use topo::{AtRestBody, AtRestPolicy, Body, Cell, CertifiedPolicy, EdgeKey, FaceKey};
use topo::{SolidKey, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

trait Doors: CertifiedPolicy + AtRestPolicy<Finished = AtRestBody<Self>> {}
impl<T: CertifiedPolicy + AtRestPolicy<Finished = AtRestBody<T>>> Doors for T {}

fn finished<T: Doors>(body: Body<T>) -> AtRestBody<T> {
    topo::finish(topo::Built::of(body), tol()).unwrap()
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

const CANON: [(f64, f64, f64); 3] = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)];

fn canon() -> [Vec3<f64>; 3] {
    CANON.map(|(x, y, z)| v(x, y, z))
}

/// The right-handed frame whose first axis is `n` and whose third is `t`,
/// turned square to it.
fn frame(n: Vec3<f64>, t: Vec3<f64>) -> [Vec3<f64>; 3] {
    let n = n.normalize();
    let t = (t - n * n.dot(t)).normalize();
    [n, t.cross(n), t]
}

/// `body` moved so that `p` lands on the origin, and the frame `from` on `to`.
fn seated<T: Doors>(
    body: &Body<T>,
    p: Vec3<f64>,
    from: [Vec3<f64>; 3],
    to: [Vec3<f64>; 3],
) -> AtRestBody<T> {
    let image = |e: Vec3<f64>| (0..3).fold(v(0.0, 0.0, 0.0), |sum, i| sum + to[i] * from[i].dot(e));
    let at = |w: Vec3<f64>| Vec3::new(T::from_f64(w.x), T::from_f64(w.y), T::from_f64(w.z));
    let columns = canon().map(|e| at(image(e)));
    let map = Affine3::from_parts(
        Mat3::from_cols(columns[0], columns[1], columns[2]),
        at(-image(p)),
    );
    finished(topo::transform_rigid(body, &rigid(&map, tol())).unwrap())
}

/// A prism with one edge along `z` through the origin, about which its
/// material holds the angles `from..to`, in degrees from `+x`.
fn wedge<T: Doors>(from: f64, to: f64) -> AtRestBody<T> {
    wedge_out_to(6.0, from, to)
}

/// [`wedge`] with walls `out` long.
fn wedge_out_to<T: Doors>(out: f64, from: f64, to: f64) -> AtRestBody<T> {
    let n = ((to - from) / 50.0).ceil().max(1.0);
    let mut outline = vec![Point2::new(T::zero(), T::zero())];
    let mut k = 0.0;
    while k <= n {
        let a = (from + (to - from) * k / n).to_radians();
        outline.push(Point2::new(
            T::from_f64(out * a.cos()),
            T::from_f64(out * a.sin()),
        ));
        k += 1.0;
    }
    let plane = SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(-0.7)));
    let outline = ProfileLoop::polygon(outline);
    finished(extruded(plane, vec![outline], T::from_f64(1.6), tol()))
}

/// A disc of radius `rho` whose rim passes the origin along `z`. Its centre
/// lies at the angle `from` and its wall at `from + 90`, between which is its
/// material.
fn disc(rho: f64, from: f64) -> AtRestBody<f64> {
    disc_as_thick(0.3, rho, from)
}

/// [`disc`], `thick` along its axis.
fn disc_as_thick(thick: f64, rho: f64, from: f64) -> AtRestBody<f64> {
    let body = cylinder_of_arcs_at(3, rho, Point2::new(0.0, 0.0), 0.0, thick, tol());
    let out = v(0.5_f64.cos(), 0.5_f64.sin(), 0.0);
    let up = v(0.0, 0.0, 1.0);
    let a = from.to_radians();
    let (c, s) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
    seated(
        &body,
        out * rho,
        [-out, up, (-out).cross(up)],
        [c, s, c.cross(s)],
    )
}

/// A plate with a hole of radius `rho`, whose rim passes the origin along `z`,
/// its axis at the origin's `-x`.
fn plate_with_a_hole(rho: f64) -> AtRestBody<f64> {
    let body = bored_block_of_arcs(3, 4.0 * rho, 0.3, rho, tol());
    let out = v(0.5_f64.cos(), 0.5_f64.sin(), 0.0);
    let up = v(0.0, 0.0, 1.0);
    let rim = v(2.0 * rho, 2.0 * rho, 0.0) + out * rho;
    seated(&body, rim, [out, up, out.cross(up)], canon())
}

/// The point at angle 0.6 round `y`, `r` off it and `y` up it.
fn round(r: f64, y: f64) -> Vec3<f64> {
    v(r * 0.6_f64.cos(), y, r * 0.6_f64.sin())
}

fn sphere<T: Doors>() -> AtRestBody<T> {
    let zero = Vec3::new(T::zero(), T::zero(), T::zero());
    let n = v(1.0, 2.0, 3.0);
    let ball = ball_poled_z_at(T::one(), zero, tol());
    seated(&ball, n.normalize(), frame(n, v(3.0, 0.5, 1.0)), canon())
}

fn cylinder() -> AtRestBody<f64> {
    let body = cylinder_of_arcs_at(3, 1.0, Point2::new(0.0, 0.0), -2.0, 4.0, tol());
    let n = v(0.5_f64.cos(), 0.5_f64.sin(), 0.0);
    seated(&body, n, frame(n, v(0.0, 0.0, 1.0)), canon())
}

fn cone() -> AtRestBody<f64> {
    let outline = [(0.0, 0.0), (1.5, 0.0), (0.5, 2.0), (0.0, 2.0)];
    let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let body = revolved_about_y_at(outline, Revolution::Full, tol());
    let up = frame(round(2.0, 1.0), v(0.0, 1.0, 0.0));
    seated(&body, round(1.0, 1.0), up, canon())
}

fn slab() -> AtRestBody<f64> {
    finished(brick((-3.0, 0.0), (-3.0, 3.0), (-3.0, 3.0), tol()))
}

/// The wall of a ball's hollow of radius 1, from inside it.
fn hollow() -> AtRestBody<f64> {
    let block = finished(brick((-2.0, 4.0), (-3.0, 3.0), (-3.0, 3.0), tol()));
    let ball = finished(ball_poled_z_at(1.0, v(1.0, 0.0, 0.0), tol()));
    let topo::BooleanResult::Body(cut) = topo::subtract(&block, &ball, tol()).unwrap() else {
        panic!("the block is left")
    };
    let n = v(1.0, 2.0, 3.0).normalize();
    let p = v(1.0, 0.0, 0.0) + n;
    seated(&cut.body, p, frame(-n, v(3.0, 0.5, 1.0)), canon())
}

/// The wall of a bore of radius 1, from inside it.
fn bore() -> AtRestBody<f64> {
    let body = bored_block_of_arcs(3, 6.0, 4.0, 1.0, tol());
    let n = v(0.5_f64.cos(), 0.5_f64.sin(), 0.0);
    seated(
        &body,
        v(3.0, 3.0, 2.0) + n,
        frame(-n, v(0.0, 0.0, 1.0)),
        canon(),
    )
}

/// The canonical frame turned by `phi` about `+x`: the edge turned in the
/// face's tangent plane.
fn turned(phi: f64) -> [Vec3<f64>; 3] {
    let (s, c) = phi.sin_cos();
    [v(1.0, 0.0, 0.0), v(0.0, c, s), v(0.0, -s, c)]
}

/// The two in one body, `edge` in turn before the other and after it, and the
/// second of them moved as one, each with the point where they touch.
fn placed<T: Doors>(
    edge: &AtRestBody<T>,
    face: &AtRestBody<T>,
    phi: f64,
) -> [(Body<T>, Vec3<f64>); 2] {
    let edge = seated(edge, v(0.0, 0.0, 0.0), canon(), turned(phi));
    let two = |a: &AtRestBody<T>, b: &AtRestBody<T>| {
        let mut both = Body::clone(a);
        topo::graft_disjoint(&mut both, b).unwrap();
        both
    };
    let to = frame(v(1.0, -2.0, 0.5), v(0.3, 0.2, 1.0));
    let by = v(0.3, 0.1, -0.2);
    let moved = seated_unread(&two(face, &edge), by, to);
    [(two(&edge, face), v(0.0, 0.0, 0.0)), (moved, by)]
}

/// `body` turned by the frame `to` about the origin and moved by `by`.
fn seated_unread<T: Doors>(body: &Body<T>, by: Vec3<f64>, to: [Vec3<f64>; 3]) -> Body<T> {
    let at = |w: Vec3<f64>| Vec3::new(T::from_f64(w.x), T::from_f64(w.y), T::from_f64(w.z));
    let map = Affine3::from_parts(Mat3::from_cols(at(to[0]), at(to[1]), at(to[2])), at(by));
    topo::transform_rigid(body, &rigid(&map, tol())).unwrap()
}

/// What the gate says of the body with each record that it confirms, in turn,
/// of an edge of one solid that passes by `touch` and a face of the other.
fn read<T: Doors>(body: &Body<T>, touch: Vec3<f64>) -> Vec<Vec<ValidationError>> {
    let near = |e: EdgeKey| {
        let curve = body.edge(e).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        (0..=200).any(|i| {
            let p = curve
                .carrier()
                .eval(t0 + (t1 - t0) * T::from_f64(f64::from(i) / 200.0));
            (v(p.x.lo(), p.y.lo(), p.z.lo()) - touch).norm() < 0.05
        })
    };
    let solid = |f: FaceKey| -> SolidKey { body.solid_of_face(f).unwrap() };
    let of_edge = |e: EdgeKey| {
        let half = body.get_edge(e).unwrap().he_plus;
        solid(body.face_of_half_edge(half).unwrap())
    };
    let edges = body.edges().map(|(e, _)| e).filter(|&e| near(e));
    let pairs = edges.flat_map(|e| {
        let faces = body.faces().map(|(f, _)| f);
        faces
            .filter(move |&f| solid(f) != of_edge(e))
            .map(move |f| [(Cell::Edge(e), Cell::Face(f))])
    });
    let stale = |e: &ValidationError| matches!(e, ValidationError::StaleContactDeclaration { .. });
    pairs
        .map(|pair| {
            let records = topo::test_support::records(body, pair);
            let built = topo::Built::of(Body::clone(body)).recording(records);
            let gate = topo::finish(built, tol());
            gate.err().map_or_else(Vec::new, |e| e.as_slice().to_vec())
        })
        .filter(|found| !found.iter().any(stale))
        .collect()
}

/// How a pair stands ([`stand`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    Rests,
    Overlaps,
    /// Overlap, or stand too near to one to say.
    Refused,
}
use Pose::{Overlaps, Refused, Rests};

/// **The gate passes the pair at rest and refuses the other**, naming the
/// overlap or leaving it in band as `pose` has it, by the one
/// record of the edge and the face, whichever solid comes first and however
/// the two are moved. No other record of the two is confirmed: the rest of
/// their edges are clear of each other's faces.
fn stand<T: Doors>(what: &str, edge: &AtRestBody<T>, face: &AtRestBody<T>, phi: f64, pose: Pose) {
    for (body, touch) in placed(edge, face, phi) {
        let read = read(&body, touch);
        assert!(!read.is_empty(), "{what}: no record is confirmed");
        for found in &read {
            let overlap = |e: &ValidationError| {
                matches!(
                    e,
                    ValidationError::TouchInterference {
                        a: Cell::Edge(_),
                        b: Cell::Face(_),
                        ..
                    }
                )
            };
            match pose {
                Rests => assert!(found.is_empty(), "{what}: {found:?}"),
                Overlaps => assert!(found.iter().any(overlap), "{what}: {found:?}"),
                Refused => assert!(!found.is_empty(), "{what}: passes"),
            }
        }
    }
}

/// A prism's straight edge about a ball, in front of it and holding it.
#[test]
fn a_straight_edge_and_a_ball() {
    stand("clear", &wedge(-30.0, 40.0), &sphere::<f64>(), 0.7, Rests);
    stand(
        "about",
        &wedge(60.0, 330.0),
        &sphere::<f64>(),
        0.7,
        Overlaps,
    );
}

#[test]
fn a_straight_edge_and_a_ball_over_boxes() {
    stand(
        "clear",
        &wedge(-30.0, 40.0),
        &sphere::<Interval>(),
        0.7,
        Rests,
    );
    stand(
        "about",
        &wedge(60.0, 330.0),
        &sphere::<Interval>(),
        0.7,
        Overlaps,
    );
}

/// Straight edges on every kind of round face that a line is tangent to at a
/// point: a wall lying in the face's tangent plane is at rest in front of it
/// and an overlap one degree behind it.
#[test]
fn a_straight_edge_on_round_faces() {
    let faces = [
        ("sphere", sphere()),
        ("cylinder", cylinder()),
        ("cone", cone()),
    ];
    let wedges = [
        (-60.0, 90.0, Rests),
        (-91.0, 0.0, Overlaps),
        (90.0, 180.0, Overlaps),
        (100.0, 200.0, Overlaps),
    ];
    for (name, face) in faces {
        for (from, to, pose) in wedges {
            let what = format!("{name}, {from}..{to}");
            stand(&what, &wedge(from, to), &face, 0.7, pose);
        }
    }
}

/// A bore's wall bends towards a straight edge, which runs through its material:
/// between walls so thin that the bore is flat across them, as deep.
#[test]
fn a_straight_edge_in_a_bore() {
    stand("bore", &wedge(-30.0, 40.0), &bore(), 0.7, Overlaps);
    let thin = wedge_out_to(200.0 * tol().eps(), -60.0, 30.0);
    stand("bore, thin", &thin, &bore(), 0.7, Overlaps);
}

/// A rod of radius `r`, `l` long, along `z`.
fn rod(r: f64, l: f64) -> AtRestBody<f64> {
    let body = cylinder_of_arcs_at(3, r, Point2::new(0.0, 0.0), -l / 2.0, l, tol());
    let n = v(0.5_f64.cos(), 0.5_f64.sin(), 0.0);
    seated(&body, n * r, frame(n, v(0.0, 0.0, 1.0)), canon())
}

/// A cone from `0.002` to `0.4` thick, 2 long, up `z` from where it is `0.01`.
fn needle() -> AtRestBody<f64> {
    let outline = [(0.0, 0.01), (0.002, 0.01), (0.4, 2.0), (0.0, 2.0)];
    let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let body = revolved_about_y_at(outline, Revolution::Full, tol());
    let up = frame(round(1.0, -0.2), v(0.0, 1.0, 0.0));
    seated(&body, round(0.01, 0.05), up, canon())
}

fn wide_slab() -> AtRestBody<f64> {
    let along = (-30.0, 30.0);
    finished(brick((-3.0, 0.0), along, along, tol()))
}

/// Of a pipe bent about a radius 1, lying on `x = 0` along the circle that its
/// rim leaves, turned `turn` up off it about the touch.
fn elbow(turn: f64) -> AtRestBody<f64> {
    let outline = [(0.8, 0.0), (1.2, 0.0)].map(|(x, y)| (Point2::new(x, y), 1.0));
    let body = revolved_about_y_at(outline.to_vec(), Revolution::Partial(1.5), tol());
    let (s, c) = turn.sin_cos();
    seated(
        &body,
        v(1.0, -0.2, 0.0),
        [canon()[1], canon()[2], canon()[0]],
        [v(c, s, 0.0), v(-s, c, 0.0), canon()[2]],
    )
}

/// **A lean is read over all that the wall and the face run beside each
/// other**, and not over a radius of curvature: one of half an epsilon over the
/// radius goes hundreds deep at the far end of a long thin wall. With no lean
/// each rests.
#[test]
fn a_lean_is_read_over_the_whole_run() {
    for (k, pose) in [(0.0, Rests), (0.5, Refused)] {
        let lean = k * tol().eps() / 0.01;
        let deg = lean.to_degrees();
        stand(
            &format!("a thin rod's end on a plate, {lean}"),
            &disc_as_thick(10.0, 0.01, deg),
            &wide_slab(),
            0.7,
            pose,
        );
        stand(
            &format!("a slab across a thin rod, {lean}"),
            &wedge_out_to(5.0, -90.0 - deg, 0.0),
            &rod(0.01, 12.0),
            FRAC_PI_2,
            pose,
        );
        stand(
            &format!("a slab across a cone where it is thin, {lean}"),
            &wedge_out_to(1.5, 0.0, 90.0 + deg),
            &needle(),
            -FRAC_PI_2,
            pose,
        );
        let deep = k * tol().eps();
        stand(
            &format!("a wide rod's end on a plate, {deep}"),
            &disc_as_thick(50.0, 1.0, deep.to_degrees()),
            &wide_slab(),
            0.7,
            pose,
        );
    }
}

/// A rod 10 long and 0.01 thick whose wall is divided across 0.1 from its end,
/// lying on `x = 0` from its rim there, its far end `deg` degrees behind it.
fn divided_rod(deg: f64) -> AtRestBody<f64> {
    let outline = [
        (0.0, 0.0),
        (0.01, 0.0),
        (0.01, 0.1),
        (0.01, 10.0),
        (0.0, 10.0),
    ];
    let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let body = revolved_about_y_at(outline, Revolution::Full, tol());
    let (out, up) = (round(1.0, 0.0), v(0.0, 1.0, 0.0));
    let (s, c) = deg.to_radians().sin_cos();
    let to = [v(c, s, 0.0), v(-s, c, 0.0), v(0.0, 0.0, 1.0)];
    seated(&body, out * 0.01, [-out, up, (-out).cross(up)], to)
}

/// **A wall runs on past a smooth edge**: the lean of a short face is read over
/// the whole rod that it is an end of.
#[test]
fn a_lean_is_read_past_a_smooth_edge() {
    for (k, pose) in [(0.0, Rests), (0.5, Refused)] {
        let lean = k * tol().eps() / 0.01;
        let rod = divided_rod(lean.to_degrees());
        assert!(rod.faces().count() > 3, "the wall is divided");
        stand(&format!("{lean}"), &rod, &wide_slab(), 0.7, pose);
    }
}

/// A bent pipe on a plate, whose wall is a torus's, and one turned so that it
/// runs into the plate.
#[test]
fn a_bent_pipe_lies_on_a_plate() {
    stand("flat", &elbow(0.0), &wide_slab(), 0.7, Rests);
    let turn = -500.0 * tol().eps();
    stand("turned down", &elbow(turn), &wide_slab(), 0.7, Refused);
}

/// A ring whose bore is a spheroid's, of radii 1 and 0.8, from the angle `at` to
/// the angle `to`: its rim at `at` through the origin, out of the bore along
/// `+x`.
fn spheroid_ring(at: f64, to: f64) -> AtRestBody<f64> {
    let on = |u: f64| Point2::new(u.cos(), 0.8 * u.sin());
    let bore = |sweep: f64| {
        profile::Segment::Ellipse(geom_core::Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: geom_core::UnitVec2::exact_x(),
            semi_u: 1.0,
            semi_v: 0.8,
            sweep,
        })
    };
    let (top, low) = (at.max(to), at.min(to));
    let line = profile::Segment::Line;
    let chain = vec![
        (Point2::new(2.0, on(low).y), line),
        (Point2::new(2.0, on(top).y), line),
        (on(top), bore(low - top)),
        (on(low), line),
    ];
    let outline = profile::Profile::new(SketchPlane::xy(), vec![ProfileLoop::new(chain)]);
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let outline = outline.validate(tol()).unwrap();
    let ring = sweep::revolve(&outline, axis, Revolution::Full, tol()).unwrap();
    let out = round(at.cos(), at.sin() / 0.8);
    let along = v(-0.6_f64.sin(), 0.0, 0.6_f64.cos());
    let rim = round(on(at).x, on(at).y);
    seated(&ring.body, rim, frame(out, along), canon())
}

/// A spheroid of radii 1 and 4, its equator through the origin along `z`.
fn long_egg() -> AtRestBody<f64> {
    let zone = (-FRAC_PI_2, FRAC_PI_2);
    let egg = finished(spheroid_zone((1.0, 4.0), zone, Revolution::Full, tol()));
    let along = v(-0.6_f64.sin(), 0.0, 0.6_f64.cos());
    seated(
        &egg,
        round(1.0, 0.0),
        frame(round(1.0, 0.0), along),
        canon(),
    )
}

/// **A wall that bends off a face is lowest beside the point of the edge that it
/// leaves, not straight off it**, where the face turns under it: across an egg at
/// half a right angle to its axis, a wall leaves it a quarter as fast as straight
/// off the edge. Dipping a fifth of an epsilon it rests all the same.
#[test]
fn a_wall_across_an_egg_is_read_where_it_is_lowest() {
    let bend = 2.0 / 17.0;
    let turn = |depth: f64| (2.0 * bend * depth * tol().eps()).sqrt().to_degrees();
    let egg = long_egg();
    for (depth, pose) in [(0.2, Rests), (1e3, Overlaps)] {
        let edge = wedge(-90.0 - turn(depth), 0.0);
        stand(
            &format!("{depth} eps deep"),
            &edge,
            &egg,
            FRAC_PI_2 / 2.0,
            pose,
        );
    }
}

/// The bend of the ring's bore along its meridian at the angle `u`.
fn meridian_bend(u: f64) -> f64 {
    0.8 / (u.sin().powi(2) + (0.8 * u.cos()).powi(2)).powf(1.5)
}

/// A ball of radius `r` behind the origin.
fn ball(r: f64) -> AtRestBody<f64> {
    let zero = v(0.0, 0.0, 0.0);
    let n = v(1.0, 2.0, 3.0).normalize();
    let ball = ball_poled_z_at(r, zero, tol());
    seated(&ball, n * r, frame(n, v(3.0, 0.5, 1.0)), canon())
}

/// **A bend shows a rest only where the carriers' own gap says so too.** A ball
/// at a bowl's rim that bends a little more than the bowl's wall does there
/// parts from it by less than the band before the wall, which bends harder
/// farther down, runs through the ball. One that is far smaller rests, at the
/// upper rim and at the lower.
#[test]
fn a_ball_at_a_bowls_rim() {
    let hair = 1.0 / (meridian_bend(0.5) * (1.0 + 1e3 * tol().eps()));
    for (what, (at, to), r, pose) in [
        ("a little ball, the upper rim", (0.5, -0.7), 0.3, Rests),
        ("a little ball, the lower rim", (-0.7, 0.5), 0.3, Rests),
        (
            "a hair smaller than the wall's bend",
            (0.5, -0.7),
            hair,
            Refused,
        ),
    ] {
        stand(what, &spheroid_ring(at, to), &ball(r), 0.7, pose);
    }
}

/// **A wall that has parted from the face rests, though it meets the face again
/// farther out**: that meeting is no part of the touch. A disc tilted a
/// twentieth in a hollow parts from it by a thousandth, and its far rim is in
/// the hollow's wall.
#[test]
fn a_wall_that_parts_and_comes_back_rests() {
    let tilt = 0.05_f64.to_degrees();
    stand("tilted", &disc(0.4, -tilt), &hollow(), 0.7, Rests);
}

/// Curved edges: a disc's rim on a plane and on a ball, one whose wall lies
/// along a ruling of the face, and a disc in a bore that its wall lies along,
/// where second order ties and the carriers' tangency along the line does not.
#[test]
fn a_rim_on_a_face() {
    let poses = [
        (
            "a disc leaning on a plane",
            disc(0.4, -40.0),
            slab(),
            0.7,
            Rests,
        ),
        (
            "a disc on its wall on a plane",
            disc(0.4, 0.0),
            slab(),
            0.7,
            Rests,
        ),
        (
            "a disc sunk in a plane",
            disc(0.4, 30.0),
            slab(),
            0.7,
            Overlaps,
        ),
        (
            "a disc leaning on a ball",
            disc(0.4, -40.0),
            sphere(),
            0.7,
            Rests,
        ),
        (
            "a disc's cap on a ball",
            disc(0.4, -90.0),
            sphere(),
            0.7,
            Rests,
        ),
        (
            "a ball through a disc's cap",
            disc(0.4, 90.0),
            sphere(),
            0.7,
            Overlaps,
        ),
        (
            "a wide disc about a ball",
            disc(3.0, 180.0),
            sphere(),
            0.7,
            Overlaps,
        ),
        (
            "a disc on a cylinder's ruling",
            disc(0.4, 0.0),
            cylinder(),
            FRAC_PI_2,
            Rests,
        ),
        ("a disc in a bore", disc(0.4, 0.0), bore(), FRAC_PI_2, Rests),
        (
            "a hole's rim on a pin",
            plate_with_a_hole(2.5),
            cylinder(),
            FRAC_PI_2,
            Rests,
        ),
        (
            "a disc across a hollow",
            disc(0.4, 0.0),
            hollow(),
            0.7,
            Overlaps,
        ),
        (
            "a disc so thin that a hollow is flat across it",
            disc_as_thick(200.0 * tol().eps(), 0.4, 0.0),
            hollow(),
            0.7,
            Rests,
        ),
    ];
    for (what, edge, face, phi, pose) in poses {
        stand(what, &edge, &face, phi, pose);
    }
}

/// **A wall that dips behind a round face is an overlap as soon as it is a band
/// deep, and a rest while it is not**: turned `d` past the tangent plane of a
/// radius 1 it is `d²/2` deep. Turned the other way it is clear at any `d`.
#[test]
fn a_wall_a_hair_past_the_tangent_plane() {
    let turn = |depth: f64| (2.0 * depth * tol().eps()).sqrt().to_degrees();
    let face = sphere::<f64>();
    for (depth, pose) in [
        (-1e3_f64, Rests),
        (-3.0, Rests),
        (0.2, Rests),
        (1e3, Overlaps),
    ] {
        let past = turn(depth.abs()) * depth.signum();
        let what = format!("{depth} eps deep");
        stand(&what, &wedge(-90.0 - past, 0.0), &face, 0.7, pose);
    }
}

/// A closed spline wall's rim on a plane: the wall is an edge's own, read by
/// its chart. `lean` is the angle from the plane's normal to the wall.
#[test]
fn a_spline_walls_rim_on_a_plane() {
    for (lean, pose) in [(45.0_f64, Rests), (-30.0, Overlaps)] {
        let out = v(0.4_f64.cos(), 0.4_f64.sin(), 0.0);
        let (up, a) = (v(0.0, 0.0, 1.0), lean.to_radians());
        let n = -(out * a.cos() + up * a.sin());
        let loft = lofted_cylinder(2.0, tol());
        let edge = seated(&loft, out + up * 2.0, frame(n, up.cross(out)), canon());
        stand(&format!("leaning {lean}"), &edge, &slab(), 0.7, pose);
    }
}

/// **Pinned as found: a wall between the edge and the face is left out.** A
/// slab with a disc cut out of it, whose rim touches the slab's wall from
/// inside, and a block seated on that wall past the rim. The wall parts the
/// two, but the reading takes the rim's own two faces alone, which say that the
/// slab's material runs on
/// (`work/censusread/an-edge-that-touches-its-own-solids-wall-is-read-as-crossing-what-stands-on-it.md`).
#[test]
fn a_wall_between_the_edge_and_the_face_is_left_out() {
    let cut = match topo::subtract(&slab(), &disc(0.4, 140.0), tol()).unwrap() {
        topo::BooleanResult::Body(cut) => cut.body,
        topo::BooleanResult::Empty => panic!("the slab is left"),
    };
    let own: Vec<_> = cut
        .records()
        .rows()
        .iter()
        .map(|r| r.record.cells())
        .collect();
    let [touch] = own[..] else {
        panic!("one touch, the rim's: {own:?}")
    };
    let [Cell::Edge(rim), Cell::Face(wall)] = touch else {
        panic!("the rim and the wall: {touch:?}")
    };
    let mut both = Body::clone(&cut);
    let block = finished(brick((0.0, 2.0), (-1.0, 1.2), (-1.1, 1.0), tol()));
    topo::graft_disjoint(&mut both, &block).unwrap();
    let seat = both
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| both.solid_of_face(f) != both.solid_of_face(wall))
        .find(|&f| {
            let geom::Surface::Plane { frame } = both.face_surface(f).unwrap() else {
                return false;
            };
            frame.origin().x.abs() < 1e-9 && frame.axis().x.abs() > 0.5
        })
        .unwrap();
    let [w, f, e] = [Cell::Face(wall), Cell::Face(seat), Cell::Edge(rim)];
    let read = |pairs: &[(Cell, Cell)]| {
        let records = topo::test_support::records(&both, pairs.iter().copied());
        topo::finish(topo::Built::of(both.clone()).recording(records), tol())
    };
    assert!(
        read(&[(e, w), (w, f)]).is_ok(),
        "with no record of the rim and the block"
    );
    let found = read(&[(e, w), (w, f), (e, f)]).unwrap_err();
    let [ValidationError::TouchInterference { a, b, .. }] = found.as_slice() else {
        panic!("{found:?}")
    };
    assert_eq!((*a, *b), (e, f));
}
