//! **A solid touching itself at a point on a curved face is read over
//! its faces' tangent cones** ([`super::self_link_verdict`],
//! [`Link::tangent_of`]): a parallelepiped's corner resting on a
//! half-disc post of its own solid (`crate::tier3_tests::half_disc`, a
//! cylinder wall, its chord's plane, and planar caps bounded by arcs),
//! held at the post's corner, inside its bottom arc, or inside its wall,
//! near the origin and placed with `far = 450` (its largest coordinate near 900 m), inside the session box. The corner's edges point off
//! the post (a rest), into it or across it (a crossing), along the
//! wall's ruling (a line the wall keeps), along an arc's tangent (a
//! tangency the bends part one order down, [`crate::link::FaceSector::tangent_on`]'s
//! second-order reading: off the post or under it a rest, into it
//! refused), or along the wall's circle's tangent (a rest: one order
//! down the wall bends away under the corner's faces).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::mapped_cube;
use geom_core::{Tol, Vec3};
use test_utils::fuzz;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The post's radius and height.
const R: f64 = 0.8;
const H: f64 = 1.0;
/// The azimuth of the touch inside the arc or the wall, and its height
/// up the wall.
const THETA: f64 = 0.7;
const UP: f64 = 0.4;

/// Where on the post the corner rests.
#[derive(Clone, Copy, Debug)]
enum Seat {
    /// On the post's corner at azimuth 0 on its bottom, tied to its
    /// vertex there.
    Corner,
    /// Inside its bottom arc at [`THETA`], tied to the arc.
    Arc,
    /// Inside its wall at [`THETA`], [`UP`] above the bottom, tied to
    /// the wall.
    Wall,
}

/// `part`'s shell moved into `body`'s one solid.
pub(super) fn graft_in(body: &mut Body<f64>, part: &Body<f64>) {
    let first = body.vertices.keys().next().unwrap();
    let keep = census_entity_solid(body, EntityId::Vertex(first)).unwrap();
    let gone = crate::instance::graft_disjoint(body, part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
}

/// The post with its axis corner at `c`, and a parallelepiped cornered
/// on it at `seat`, spanned by `edges`, each given as its components
/// along the wall's radial `n` at the seat's azimuth, the circle's
/// direction `z × n` and `z`. The parallelepiped's shell is moved into
/// the post's solid. Returns the body, the corner, and the ties that
/// hold it at the seat.
fn seat(c: Point3<f64>, at: Seat, edges: [[f64; 3]; 3]) -> (Body<f64>, VertexKey, Ties) {
    seat_r(R, H, c, at, edges)
}

/// [`seat`] on a post of radius `rr` and height `hh`, the wall's seat
/// [`UP`]`·hh` above the bottom.
fn seat_r(
    rr: f64,
    hh: f64,
    c: Point3<f64>,
    at: Seat,
    edges: [[f64; 3]; 3],
) -> (Body<f64>, VertexKey, Ties) {
    let tol = Tol::witness();
    let mut body = crate::tier3_tests::half_disc(rr, hh, (c.x, c.y, c.z), false, tol);
    let theta = match at {
        Seat::Corner => 0.0,
        Seat::Arc | Seat::Wall => THETA,
    };
    let n = Vec3::new(theta.cos(), theta.sin(), 0.0);
    let z = Vec3::unit_z();
    let up = match at {
        Seat::Wall => UP * hh,
        Seat::Corner | Seat::Arc => 0.0,
    };
    let p = c + n * rr + z * up;
    let [mut a, mut b, e] = edges.map(|[x, y, w]| n * x + z.cross(n) * y + z * w);
    if a.cross(b).dot(e) < 0.0 {
        std::mem::swap(&mut a, &mut b);
    }
    let part = mapped_cube::<f64>(move |u, v, w| p + a * u + b * v + e * w, tol);
    let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
    graft_in(&mut body, &part);
    let near =
        |body: &Body<f64>, v: VertexKey| (body.points[body.vertices[v].point] - p).norm() < 1e-9;
    let corner = body
        .vertices
        .keys()
        .find(|&v| !before.contains(&v) && near(&body, v))
        .expect("the parallelepiped's corner on the post");
    let ties = match at {
        Seat::Corner => {
            let post = before.iter().copied().find(|&v| near(&body, v)).unwrap();
            Ties {
                vv: vec![(corner, post), (post, corner)],
                ..Ties::default()
            }
        }
        Seat::Arc => {
            let arc = body
                .edges
                .iter()
                .find(|(_, edge)| {
                    matches!(
                        body.curves.get(edge.curve).and_then(crate::null::CurveGeom::certified)
                            .map(|c| c.carrier().clone()),
                        Some(geom::Curve3::Circle(arc)) if (arc.frame().origin().z - c.z).abs() < 1e-12
                    )
                })
                .map(|(k, _)| k)
                .expect("the bottom arc");
            Ties {
                ve: vec![(corner, arc)],
                ..Ties::default()
            }
        }
        Seat::Wall => {
            let wall = body
                .faces()
                .find(|(_, f)| {
                    matches!(
                        body.get_surface(f.surface),
                        Ok(geom::Surface::Cylinder { .. })
                    )
                })
                .map(|(k, _)| k)
                .expect("the wall");
            Ties {
                vf: vec![(corner, wall)],
                ..Ties::default()
            }
        }
    };
    (body, corner, ties)
}

/// The self-touch reading of the corner as `ties` hold it: what the
/// planar reading answered, and the solid's verdict.
fn read(body: &Body<f64>, corner: VertexKey, ties: &Ties) -> (TouchUnread, TouchVerdict) {
    let geo = snapshot(body);
    let keys = touch_keys(&geo, ties, &[corner]).expect("the corner's keys");
    let at = geo.vmap[&corner];
    let s = census_entity_solid(body, EntityId::Vertex(corner)).unwrap();
    let holds = gather(body, &geo, ties, s, &keys).expect("the faces at the corner");
    let planar = match Link::planar_of(body, &geo, &holds, (at, Faces::Pieces), band()) {
        Ok(_) => panic!("a link with a curved face or edge read as planar"),
        Err(why) => why,
    };
    (planar, self_link_verdict(body, &geo, &holds, at, band()))
}

/// What the whole census finds of `body`'s solid crossing itself at
/// `corner`, moved onto `other`'s point key so that the sweep reaches the
/// point with no record ([`sweep_self_touch_points`]).
fn swept(mut body: Body<f64>, corner: VertexKey, other: VertexKey) -> Vec<ValidationError> {
    let (old, key) = (body.vertices[corner].point, body.vertices[other].point);
    body.vertices[corner].point = key;
    body.points.remove(old);
    census_and_certify(&body, &Default::default(), band(), Tol::witness(), None)
        .into_iter()
        .filter(|e| {
            matches!(
                e,
                ValidationError::BoundaryCrossesItself { .. }
                    | ValidationError::BoundaryCrossesItselfUndecided { .. }
            )
        })
        .collect()
}

/// The rows at `at`: where the corner's edges point and what the
/// reading must make of it, near the origin and placed with `far = 450` (largest coordinate near 900 m).
/// Red where the planar reading reads a curved face or edge, or a row
/// reads otherwise.
fn rows_hold(at: Seat) {
    use TouchVerdict::Crossing;
    let off = [[0.3, 0.1, -0.05], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
    let into = [[-0.3, 0.1, 0.15], [-0.3, -0.1, 0.1], [-0.2, 0.05, 0.3]];
    let straddle = [[-0.2, 0.2, 0.1], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
    let ruling = [[0.0, 0.0, 0.3], [0.3, -0.1, 0.1], [0.3, 0.15, -0.1]];
    let ruling_into = [[0.0, 0.0, 0.3], [0.3, -0.1, 0.1], [-0.3, 0.15, 0.1]];
    let circle = [[0.0, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
    // Along the arc's tangent, the other two edges into the post, or
    // inward under its bottom.
    let circle_into = [[0.0, 0.3, 0.0], [-0.3, -0.1, 0.15], [-0.2, 0.05, 0.3]];
    let circle_under = [[0.0, 0.3, 0.0], [-0.3, -0.1, -0.1], [-0.2, 0.05, -0.3]];
    let corner_into = [[-0.3, 0.1, 0.15], [-0.1, 0.3, 0.1], [-0.2, 0.05, 0.3]];
    let under = [[0.0, 0.0, -0.3], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
    // Along the circle, off the wall by three of the band's zero (in
    // band) and by three of its escalation (decided).
    let lift = |by: f64| [[by, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
    let (zero, escalate) = (band().zero(), band().escalate());
    let rest = |v: &TouchVerdict| matches!(v, TouchVerdict::Rest(_));
    let in_band = |v: &TouchVerdict| *v == TouchVerdict::Unread(TouchUnread::InBand);
    let crossing = |v: &TouchVerdict| *v == Crossing;
    let refused = |v: &TouchVerdict| {
        *v == TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable))
    };
    type Reads = fn(&TouchVerdict) -> bool;
    let rows: Vec<(&str, [[f64; 3]; 3], Reads)> = match at {
        Seat::Corner => vec![
            ("off", off, rest),
            ("into", corner_into, crossing),
            ("straddling", straddle, crossing),
            ("along the arc", circle, rest),
            ("along the arc, into", circle_into, refused),
        ],
        Seat::Arc => vec![
            ("off", off, rest),
            ("into", into, crossing),
            ("along the arc", circle, rest),
            ("along the arc, into", circle_into, refused),
            ("along the arc, under the post", circle_under, rest),
            ("down the wall's plane, under the post", under, rest),
            (
                "down the wall's plane in band of it, under the post",
                [[3.0 * zero, 0.0, -0.3], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]],
                in_band,
            ),
        ],
        Seat::Wall => vec![
            ("off", off, rest),
            ("straddling", straddle, crossing),
            ("along the ruling", ruling, rest),
            ("along the ruling, into", ruling_into, crossing),
            ("along the circle", circle, rest),
            (
                "along the circle, off it in band",
                lift(3.0 * zero),
                in_band,
            ),
            (
                "along the circle, off it past the band",
                lift(3.0 * escalate),
                rest,
            ),
        ],
    };
    let mut bad = Vec::new();
    for far in [0.0, 4.5e2] {
        let c = Point3::new(0.3 + far, 0.2 - 2.0 * far, 0.5 * far);
        for &(what, edges, reads) in &rows {
            let (body, corner, ties) = seat(c, at, edges);
            let (planar, verdict) = read(&body, corner, &ties);
            if planar != TouchUnread::Curved(CurvedUnread::Unreadable) || !reads(&verdict) {
                bad.push(format!(
                    "{at:?}, {what}, {far} off: planar {planar:?}, {verdict:?}"
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **A corner on a curved post's corner reads the post's tangent
/// corner**: the corner of its wall, its chord's plane and its bottom,
/// whose arc leaves the vertex along its tangent. Off the post it rests,
/// into it or straddling it it crosses; an edge along the arc's tangent
/// parts from the arc one order down, the arc bending into the post: off
/// the post it rests, into it it refuses. Red where a curved face's
/// normal or an arc's departure or bend reads the other way.
#[test]
fn a_corner_on_its_own_curved_posts_corner_reads_its_tangent_corner() {
    rows_hold(Seat::Corner);
}

/// **A corner inside a curved post's arc reads the arc's two faces as
/// half-planes**: the wall's and the bottom's, along the arc's tangent
/// there. Off the post it rests, into it it crosses; an edge along the
/// arc's tangent rests off the post or under it, and refuses into it.
/// Red where the arc's direction or bend at the point reads the other
/// way.
#[test]
fn a_corner_inside_its_own_curved_posts_arc_reads_its_two_half_planes() {
    rows_hold(Seat::Arc);
}

/// **A corner inside a curved post's wall reads the wall as its
/// tangent plane**: off the post it rests, straddling the wall it
/// crosses; an edge along the wall's ruling lies in the wall as the
/// wall keeps it, so the corner reads as its other edges place it; an
/// edge along the wall's circle leaves the wall only to second order,
/// where the wall bends away under the corner's faces: a rest. Red where
/// the wall's normal reads the other way, a crossing reads as a rest, or
/// the circle's tangency is kept at first order or read the other way.
#[test]
fn a_corner_inside_its_own_curved_posts_wall_reads_its_tangent_plane() {
    rows_hold(Seat::Wall);
}

/// [`seat`] on the wall, and beside its corner a box whose edge lies on
/// the wall's ruling through the corner, the corner inside that edge, 0.2
/// up it of its 0.6. The box's other two edges are `arms`, each its
/// components along the wall's radial there and the circle's direction.
fn seat_beside_an_edge(
    c: Point3<f64>,
    edges: [[f64; 3]; 3],
    arms: [[f64; 2]; 2],
) -> (Body<f64>, VertexKey, Ties) {
    let (mut body, corner, mut ties) = seat(c, Seat::Wall, edges);
    let (n, z) = (Vec3::new(THETA.cos(), THETA.sin(), 0.0), Vec3::unit_z());
    let foot = c + n * R + z * (UP * H - 0.2);
    let [mut a, mut b] = arms.map(|[x, y]| n * x + z.cross(n) * y);
    if a.cross(b).dot(z) < 0.0 {
        std::mem::swap(&mut a, &mut b);
    }
    let up = z * 0.6;
    let part = mapped_cube::<f64>(move |u, v, w| foot + a * u + b * v + up * w, Tol::witness());
    let before: BTreeSet<EdgeKey> = body.edges.keys().collect();
    graft_in(&mut body, &part);
    let at = |v: VertexKey| body.points[body.vertices[v].point];
    let edge = body
        .half_edges
        .iter()
        .find(|&(he, half)| {
            !before.contains(&half.edge)
                && (at(half.start) - foot).norm() < 1e-9
                && (at(body.half_edge_end(he).unwrap()) - (foot + up)).norm() < 1e-9
        })
        .map(|(_, half)| half.edge)
        .expect("the box's edge on the ruling");
    ties.ve.push((corner, edge));
    (body, corner, ties)
}

/// **A corner on its post's wall beside an edge on the ruling through it
/// is read**: the edge holds the corner inside it, and each of its two rays
/// runs to its own vertex, where the wall's ruling is read
/// ([`crate::link::LineEnds`]). Clear of each other and of the post the
/// three rest; a corner whose edges reach round into the box crosses it.
/// Red where the edge's rays carry no vertex, or each the other's.
#[test]
fn a_corner_beside_an_edge_on_its_posts_ruling_is_read() {
    let off = [[0.3, -0.3, 0.1], [0.3, -0.1, -0.1], [0.3, -0.2, 0.2]];
    let round = [[0.3, -0.3, 0.1], [0.3, 0.2, -0.1], [0.3, -0.2, 0.2]];
    let arms = [[0.3, 0.05], [0.2, 0.3]];
    for far in [0.0, 4.5e2] {
        let c = Point3::new(0.3 + far, 0.2 - 2.0 * far, 0.5 * far);
        let (body, corner, ties) = seat_beside_an_edge(c, off, arms);
        let (_, verdict) = read(&body, corner, &ties);
        assert!(
            matches!(verdict, TouchVerdict::Rest(_)),
            "{far} off: {verdict:?}"
        );
        let geo = snapshot(&body);
        let keys = touch_keys(&geo, &ties, &[corner]).expect("the corner's keys");
        let at = geo.vmap[&corner];
        let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
        let holds = gather(&body, &geo, &ties, s, &keys).expect("the faces");
        let link = Link::tangent_of(&body, &geo, &holds, at, band()).expect("a link");
        let mut held = 0;
        for s in link.cone().sectors.iter().filter(|s| !s.closed) {
            let ends = s.wedges.first().zip(s.wedges.last());
            let (&(first, _), &(_, last)) = ends.expect("a fan");
            for ray in [first, last] {
                let to = ray.far().expect("every bound here is a line's") - at;
                let u = ray.unit().get();
                assert!(
                    (to.normalize() - u).norm() < 1e-9,
                    "{far} off: {u:?} runs to {to:?}"
                );
                held += usize::from(u.z.abs() > 1.0 - 1e-12);
            }
        }
        assert_eq!(held, 4, "two faces along the edge, each way");
        let (body, corner, ties) = seat_beside_an_edge(c, round, arms);
        assert_eq!(
            read(&body, corner, &ties).1,
            TouchVerdict::Crossing,
            "{far} off"
        );
    }
}

/// **Random corners beside a random edge on the ruling are read as they
/// stand** ([`seat_beside_an_edge`]). Along the ruling the post is a
/// half-plane, the box a wedge, and the corner the wedge from its first
/// edge's azimuth round to its last. All three being convex, and the post
/// and the box holding the ruling, the corner and the box share a point
/// near the touch exactly where their two wedges do. Where they are apart
/// the touch is never a crossing, and where they overlap never a rest.
#[test]
fn random_corners_beside_an_edge_on_the_ruling_are_read_as_they_stand() {
    let c = Point3::new(0.3, 0.2, 0.0);
    let mut rng = fuzz::start("ruling_edge");
    let mut unit = || rng.unit();
    let (mut rests, mut crossings, mut unread) = ([0, 0], [0, 0], [0, 0]);
    for i in 0..fuzz::scaled(200) {
        let mut azimuth = || (170.0 * unit() - 85.0f64).to_radians();
        let (mut arms, mut corner) = ([azimuth(), azimuth()], [azimuth(), azimuth(), azimuth()]);
        arms.sort_by(f64::total_cmp);
        corner.sort_by(f64::total_cmp);
        let lifts = [unit(), unit(), unit()].map(|x| 0.6 * x - 0.3);
        // Half a degree either way of the two wedges just touching, or a
        // wedge or a corner thinner than that, is not drawn.
        let least = 0.5f64.to_radians();
        let apart = (corner[0] - arms[1]).max(arms[0] - corner[2]);
        let edges = [0, 1, 2].map(|k| [0.3 * corner[k].cos(), 0.3 * corner[k].sin(), lifts[k]]);
        let [a, b, e] = edges.map(|[x, y, z]| Vec3::new(x, y, z).normalize());
        if apart.abs() < least || arms[1] - arms[0] < least || a.cross(b).dot(e).abs() < 1e-3 {
            continue;
        }
        let (body, at, ties) =
            seat_beside_an_edge(c, edges, arms.map(|t| [0.3 * t.cos(), 0.3 * t.sin()]));
        let verdict = read(&body, at, &ties).1;
        let clear = usize::from(apart > 0.0);
        match verdict {
            TouchVerdict::Rest(_) => rests[clear] += 1,
            TouchVerdict::Crossing => crossings[clear] += 1,
            TouchVerdict::Unread(_) => unread[clear] += 1,
        }
        assert!(
            rests[0] == 0 && crossings[1] == 0,
            "{i}: arms {arms:?}, corner {corner:?}, {lifts:?}, apart {apart}: {verdict:?}; {}",
            fuzz::replay()
        );
    }
    println!("overlapping, apart: {rests:?} rests, {crossings:?} crossings, {unread:?} unread");
    assert!(
        rests[1] > unread[1] && crossings[0] > unread[0],
        "apart or not: {rests:?} rests, {crossings:?} crossings, {unread:?} unread"
    );
}

/// **An edge leaves its vertex along its tangent there**
/// ([`departure`]): each half-edge of an arc over `[0.3, 1.9]` of the
/// unit circle, which leaves its two ends at different turns, leaves
/// its start square to the radius there and toward its other end; each
/// chord leaves along itself. Red where a half-edge reads the other
/// end's tangent, or the walk the other way.
#[test]
fn an_edge_leaves_its_vertex_along_its_tangent_there() {
    let center = Point3::new(0.3, -0.2, 0.1);
    let circle = geom::Curve3::circle(
        center,
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let (body, _) = crate::test_support_fixtures::arc_cap(
        circle,
        (0.3, 1.9),
        Vec3::new(0.0, 0.0, 0.0),
        Tol::witness(),
    );
    let at = |v: VertexKey| body.points[body.vertices[v].point];
    let mut arcs = 0;
    for (he, half) in &body.half_edges {
        let (from, to) = (at(half.start), at(body.half_edge_end(he).unwrap()));
        let (d, line, _) = departure(&body, half.start, he).unwrap();
        let d = d.unit().get();
        if line {
            assert!(
                (d - (to - from).normalize()).norm() < 1e-12,
                "a chord: {d:?}"
            );
        } else {
            arcs += 1;
            assert!(
                d.dot(from - center).abs() < 1e-12,
                "square to the radius: {d:?}"
            );
            assert!(d.dot(to - from) > 0.1, "toward the other end: {d:?}");
        }
    }
    assert_eq!(arcs, 2, "both halves of the arc");
}

/// **A corner whose two edges leave its vertex along one tangent is a
/// cusp, read one order down**: a lamina in `z = 0` bounded by the unit
/// circle's arc from `(1, 0)` to `(0, 1)`, the line on to `(1, 1)` and
/// the line back down to `(1, 0)`, which leaves that vertex along the
/// arc's own tangent there; a parallelepiped's corner below the lamina
/// on that vertex, in its solid, tied to it. The arc and the line bend
/// apart only to second order, so which side of the tangent the face
/// lies on is no first-order reading's; the lamina's two faces, on each
/// other there, are read by no lens, and the point refuses undecided
/// through the whole census. Red where the cusp reads as half a turn,
/// or as a whole one, or the point passes unread.
#[test]
fn a_cusp_corner_is_read_one_order_down() {
    use crate::euler::{FaceSurface, MefSite, MevSite};
    use crate::test_support_fixtures::line;
    let tol = Tol::witness();
    let o = Point3::origin();
    let circle = geom::Curve3::circle(
        o,
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let (a, b, c) = (
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
    );
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    let plane = body.add_surface(geom::Surface::Plane {
        frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
    });
    let wall = body.add_surface(geom::Surface::Cylinder {
        frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    });
    let arc = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            b,
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(wall, plane),
                    selector: geom_brep::CurveSelector::Witness(
                        circle.eval(core::f64::consts::FRAC_PI_4),
                    ),
                },
                carrier: geom_brep::StatedCurve::new(circle),
                param_start: 0.0,
                param_end: core::f64::consts::FRAC_PI_2,
            },
            tol,
        )
        .unwrap();
    let top = body
        .mev(
            MevSite::Fan {
                he1: arc.he_minus,
                he2: arc.he_minus,
            },
            c,
            line(b, c),
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: top.he_minus,
            he2: arc.he_plus,
        },
        line(c, a),
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )
    .unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::Shared {
            key: plane,
            sense: geom_brep::FaceSense::AGAINST,
        },
    )
    .unwrap();
    let (e0, e1, e2) = (
        Vec3::new(0.3, -0.1, -0.2),
        Vec3::new(-0.1, -0.3, -0.2),
        Vec3::new(0.1, 0.1, -0.3),
    );
    let (e0, e1) = if e0.cross(e1).dot(e2) < 0.0 {
        (e1, e0)
    } else {
        (e0, e1)
    };
    let part = mapped_cube::<f64>(move |u, v, w| a + e0 * u + e1 * v + e2 * w, tol);
    let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
    let keep = census_entity_solid(&body, EntityId::Vertex(*before.first().unwrap())).unwrap();
    let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    let at = |body: &Body<f64>, v: VertexKey| body.points[body.vertices[v].point];
    let near = |body: &Body<f64>, v: VertexKey| (at(body, v) - a).norm() < 1e-12;
    let corner = body
        .vertices
        .keys()
        .find(|&v| !before.contains(&v) && near(&body, v))
        .unwrap();
    let cusp = before.iter().copied().find(|&v| near(&body, v)).unwrap();
    let ties = Ties {
        vv: vec![(corner, cusp), (cusp, corner)],
        ..Ties::default()
    };
    let (planar, verdict) = read(&body, corner, &ties);
    assert_eq!(
        planar,
        TouchUnread::Curved(CurvedUnread::Unreadable),
        "a planar face's curved edge held at its corner"
    );
    let why = TouchUnread::Curved(CurvedUnread::Unreadable);
    assert_eq!(verdict, TouchVerdict::Unread(why));
    let found = swept(body, corner, cusp);
    assert!(
        matches!(
            &found[..],
            [ValidationError::BoundaryCrossesItselfUndecided { why: w, .. }] if *w == why
        ),
        "the cusp refuses undecided: {found:?}"
    );
}

/// **A lamina in `z = 0` pinched at the origin between a line and an arc**:
/// its loop runs along the line from `(−2, 0)` to `(1, 0)`, up to
/// `(√3/2, 1/2)`, back along the unit circle about `(0, 1)`, which is tangent
/// to the line at the origin, to `(−1/2, 1 − √3/2)`, and down to its start.
/// Neither edge has a vertex at the origin, nor its middle there. The body,
/// its two faces, and the line and the arc.
fn pinched_lamina() -> (Body<f64>, [FaceKey; 2], [EdgeKey; 2]) {
    use crate::euler::{FaceSurface, MefSite, MevSite};
    use crate::test_support_fixtures::line;
    let tol = Tol::witness();
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let half = 0.75_f64.sqrt();
    let [a, b, c, d] = [
        Point3::new(-2.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(half, 0.5, 0.0),
        Point3::new(-0.5, 1.0 - half, 0.0),
    ];
    let centre = Point3::new(0.0, 1.0, 0.0);
    // About `−z`, so that it runs from `c` through the origin to `d`.
    let circle = geom::Curve3::circle(centre, -z, geom_core::Size::fixture(1.0), x);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    let bottom = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            b,
            line(a, b),
            tol,
        )
        .unwrap();
    let after = |he| MevSite::Fan { he1: he, he2: he };
    let right = body
        .mev(after(bottom.he_minus), c, line(b, c), tol)
        .unwrap();
    let arc = body
        .mev(
            after(right.he_minus),
            d,
            geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(circle),
                core::f64::consts::FRAC_PI_6,
                2.0 * core::f64::consts::FRAC_PI_3,
            )
            .unwrap(),
            tol,
        )
        .unwrap();
    let chords = MefSite::Chords {
        he1: arc.he_minus,
        he2: bottom.he_plus,
    };
    let closed = body
        .mef(
            chords,
            line(d, a),
            FaceSurface::New {
                surface: geom::Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), z, x),
                },
                sense: geom_brep::FaceSense::AGAINST,
            },
            tol,
        )
        .unwrap();
    let under = FaceSurface::Shared {
        key: body.faces[closed.face].surface,
        sense: geom_brep::FaceSense::ALONG,
    };
    body.set_face_surface(seed.face, under).unwrap();
    let faces = [seed.face, closed.face];
    (body, faces, [bottom.edge, arc.edge])
}

/// **A face held inside a line and an arc tangent to it is the two horns
/// between them, not a half plane beside each** ([`tangent_sectors`],
/// [`crate::link::ends_at_other`]). [`pinched_lamina`]'s two faces at the
/// origin, held inside both edges: each is two horns, one along each way of
/// the line, each from one edge to the other. Held inside the line alone, a
/// face is one half plane. Each way holds its edge as it runs there: the
/// line to its own vertex that way, 2 and 1 off, the arc over its own reach,
/// 0.52 and 1 to its ends, and which of the two is the line and which the
/// circle. Red where a pass keeps its own half plane beside the other edge,
/// a horn takes both its bounds from one edge, or a way is read over the
/// other way's reach.
#[test]
fn a_face_pinched_between_a_line_and_an_arc_is_two_horns() {
    use crate::link::TangentPiece;
    let (body, faces, [line, arc]) = pinched_lamina();
    let geo = snapshot(&body);
    let p = Point3::origin();
    let both = [Held::Edge(line), Held::Edge(arc)];
    for f in faces {
        let pieces = tangent_sectors(&body, &geo, f, p, &both, band()).unwrap();
        let mut ways = Vec::new();
        for piece in &pieces {
            let TangentPiece::Horn(horn) = piece else {
                panic!("{f:?}: a horn, not a sector");
            };
            let [(out, from), (back, to)] = horn.ends;
            assert!(
                [from.edge, to.edge] == [line, arc] || [from.edge, to.edge] == [arc, line],
                "{f:?}: from one edge to the other"
            );
            let (out, back) = (out.unit().get(), back.unit().get());
            assert!((out - back).norm() < 1e-12, "{f:?}: one ray");
            for (way, bound) in horn.ends {
                let right = out.x > 0.0;
                let straight = bound.edge == line;
                assert_eq!(
                    (bound.line, bound.circle),
                    (straight, !straight),
                    "{f:?}: the line is a line, the arc a circle's"
                );
                let far = match (straight, right) {
                    (true, true) => Some(Point3::new(1.0, 0.0, 0.0)),
                    (true, false) => Some(Point3::new(-2.0, 0.0, 0.0)),
                    (false, _) => None,
                };
                assert_eq!(
                    way.far().map(witness),
                    far.map(witness),
                    "{f:?}: a line edge's vertex that way"
                );
                let chord = match (straight, right) {
                    (true, true) | (false, true) => 1.0,
                    (true, false) => 2.0,
                    (false, false) => (0.25 + (1.0 - 0.75_f64.sqrt()).powi(2)).sqrt(),
                };
                let (below, above) = (way.arm().below().length(), way.arm().above().length());
                assert!(
                    0.9 * chord < below && below <= above && above < 1.1 * chord,
                    "{f:?}: over its own reach, {chord}: {below} to {above}"
                );
            }
            ways.push(out.x.round());
        }
        ways.sort_by(f64::total_cmp);
        assert_eq!(ways, [-1.0, 1.0], "{f:?}: one horn each way");
        let alone = tangent_sectors(&body, &geo, f, p, &both[..1], band()).unwrap();
        assert!(
            matches!(&alone[..], [TangentPiece::Sector(_)]),
            "{f:?}: held inside the line alone, a half plane"
        );
    }
}

/// **Where a face left of one edge meets another's** ([`crate::link::ends_at_other`]),
/// in `z = 0` about `+z`, one edge running out along `+x`: another running
/// back a quarter turn to the left comes before the edge's own half turn, one
/// to the right after it. Back along `+x` itself, one bending left comes
/// first and one bending right last. One that bends alike, or runs back along
/// `−x`, is not read.
#[test]
fn a_face_left_of_an_edge_ends_at_the_first_edge_back() {
    use crate::link::{Dir, ends_at_other};
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let way = |u: Vec3<f64>| {
        let reach = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0));
        Dir::at(geom_core::UnitVec3::along(u), reach)
    };
    let none = Vec3::zero();
    let read = |back: Vec3<f64>, bend| {
        ends_at_other(
            Point3::origin(),
            z,
            (way(x), none),
            (way(back), bend),
            band(),
        )
    };
    assert_eq!(read(y, none), Ok(true), "a quarter turn left");
    assert_eq!(read(-y, none), Ok(false), "a quarter turn right");
    assert_eq!(read(x, y), Ok(true), "tangent, bending left");
    assert_eq!(read(x, -y), Ok(false), "tangent, bending right");
    let unread = Err(TouchUnread::Curved(CurvedUnread::Unreadable));
    assert_eq!(read(x, none), unread, "bending alike");
    assert_eq!(read(-x, y), unread, "back along the edge's own");
}

/// **An elliptic edge's direction at a touch reads at its certified
/// parameter, and where it does not read it refuses as itself**
/// ([`half_edge_tangent`]): on an oblique wall's rim, one closed ellipse,
/// at `f64` and at `Interval`. A point on the rim reads the tangent there,
/// turned to each half. A point off it, which the span does not certify
/// on its interior, is [`TouchUnread::EdgeTangent`], never
/// [`crate::CurvedUnread::Unreadable`]: no second-order reading parts it, so it
/// must not refuse as one.
#[test]
fn an_elliptic_edges_direction_reads_at_its_certified_parameter_or_refuses_as_itself() {
    fn rows<T: Decide + crate::props::AtRestPolicy + core::fmt::Debug>(
        scalar: &str,
        upper: fn(T) -> f64,
    ) {
        let (body, _, _) = crate::test_support_fixtures::oblique_rim_wall_in::<T>(0.4);
        let (e, edge) = body.edges.iter().next().expect("the rim");
        let rim = body
            .curves
            .get(edge.curve)
            .and_then(crate::null::CurveGeom::certified)
            .expect("the rim's certified curve")
            .carrier()
            .clone();
        let t = T::from_f64(1.0);
        let on = rim.eval(t);
        let want = rim.deriv(t).normalize();
        for (he, sign) in [(edge.he_plus, T::one()), (edge.he_minus, -T::one())] {
            let read = half_edge_tangent(&body, he, on, band())
                .unwrap_or_else(|why| panic!("{scalar}: on the rim, {why:?}"));
            assert!(!read.bound.line, "{scalar}: the rim is no line");
            let gap = upper((read.along - want * sign).norm());
            assert!(
                gap < 1e-9,
                "{scalar}: the tangent at t = 1 on {e:?}, off by {gap:e}"
            );
        }
        let off = on + Vec3::new(T::zero(), T::zero(), T::from_f64(0.1));
        let refused = half_edge_tangent(&body, edge.he_plus, off, band());
        assert!(
            matches!(refused, Err(TouchUnread::OffInterior)),
            "{scalar}: a point the span does not certify refuses as itself, got {refused:?}"
        );
    }
    rows::<f64>("f64", |x| x);
    rows::<geom_core::Interval>("Interval", geom_core::test_support::RawEnds::hi);
}

/// The arc of the circle about `center` of unit axis `axis` and radius
/// `radius` that edge `e` runs along, the short way from its `he_plus`
/// start to its end.
fn arc_on(
    body: &Body<f64>,
    e: EdgeKey,
    center: Point3<f64>,
    axis: Vec3<f64>,
    radius: f64,
) -> geom_brep::EdgeCurveSpec<f64> {
    let he = body.edges[e].he_plus;
    let at = |v: VertexKey| body.points[body.vertices[v].point];
    let (p0, p1) = (
        at(body.half_edges[he].start),
        at(body.half_edge_end(he).unwrap()),
    );
    let u = (p0 - center) / radius;
    let turn = |axis: Vec3<f64>| {
        let w = axis.cross(u);
        (p1 - center).dot(w).atan2((p1 - center).dot(u))
    };
    let axis = if turn(axis) < 0.0 { -axis } else { axis };
    geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(geom::Curve3::circle(
            center,
            axis,
            geom_core::Size::fixture(radius),
            u,
        )),
        0.0,
        turn(axis),
    )
    .unwrap()
}

/// The radii of the circles of [`thorn_and_corner`]'s two bent edges.
const A: f64 = 2.0;
const B: f64 = 3.0;

/// Where a thorn of tip `c` ends, at `x` along its ray: on its line, on its
/// circle in `z`, and on its circle in `y`.
fn thorn_base(c: Point3<f64>, x: f64) -> [Point3<f64>; 3] {
    let rise = |r: f64| r - (r * r - x * x).sqrt();
    [
        Vec3::new(x, 0.0, 0.0),
        Vec3::new(x, rise(A), 0.0),
        Vec3::new(x, 0.0, rise(B)),
    ]
    .map(|at| c + at)
}

/// **`body`, a thorn of tip `c` or two tip to tip, all chords and planes, put
/// on its carriers** ([`thorn_and_corner`]): the bent edges on their circles
/// through `c`, each base at `x` in `bases` on the sphere's circle there, and
/// the faces on the planes `y` and `z`, the sphere, and the bases' planes.
fn on_thorn_carriers(body: &mut Body<f64>, c: Point3<f64>, bases: &[f64]) {
    use crate::euler::FaceSurface;
    let tol = Tol::witness();
    let x = Vec3::unit_x();
    let at = |body: &Body<f64>, v: VertexKey| body.points[body.vertices[v].point];
    let near = |q: Point3<f64>, r: Point3<f64>| (q - r).norm() < 1e-9;
    // Where a point of the thorn lies, as a set: on the line (0), on the
    // circle in `z` (1) or in `y` (2), or the tip, on all three.
    let on = |q: Point3<f64>| -> [bool; 3] {
        core::array::from_fn(|k| near(q, c) || bases.iter().any(|&x| near(q, thorn_base(c, x)[k])))
    };
    let all: Vec<EdgeKey> = body.edges.keys().collect();
    for e in all {
        let he = body.edges[e].he_plus;
        let (p, q) = (
            at(body, body.half_edges[he].start),
            at(body, body.half_edge_end(he).unwrap()),
        );
        let (a, b) = (on(p), on(q));
        let both = |k: usize| a[k] && b[k];
        let (centre, axis, radius) = if both(0) {
            continue;
        } else if both(1) {
            (c + Vec3::new(0.0, A, 0.0), Vec3::unit_z(), A)
        } else if both(2) {
            (c + Vec3::new(0.0, 0.0, B), Vec3::unit_y(), B)
        } else if a[0] || b[0] {
            continue;
        } else {
            let along = (p - c).x;
            (
                c + Vec3::new(along, A, B),
                x,
                (A * A + B * B - along * along).sqrt(),
            )
        };
        let spec = arc_on(body, e, centre, axis, radius);
        body.set_edge_curve(e, spec, tol).unwrap();
    }
    let plane = |origin: Point3<f64>, normal: Vec3<f64>, u_ref: Vec3<f64>| geom::Surface::Plane {
        frame: geom::Frame::new(origin, normal, u_ref),
    };
    let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    for f in faces {
        let held: Vec<Point3<f64>> = body
            .proven_face(f)
            .cycles()
            .flat_map(|(_, cycle)| cycle)
            .map(|he| at(body, body.half_edges[he].start))
            .collect();
        // A side face misses one of the three; a base holds each.
        let missed = (0..3).find(|&k| !held.iter().any(|&q| !near(q, c) && on(q)[k]));
        let (surface, sense) = match missed {
            Some(2) => (plane(c, -Vec3::unit_z(), x), true),
            Some(1) => (plane(c, -Vec3::unit_y(), x), true),
            Some(_) => (
                geom::Surface::Sphere {
                    frame: geom::Frame::new(c + Vec3::new(0.0, A, B), x, Vec3::unit_y()),
                    radius: geom::Radius::fixture((A * A + B * B).sqrt(), tol),
                },
                false,
            ),
            None => {
                let out = x * (held[0] - c).x.signum();
                (plane(held[0], out, Vec3::unit_y()), true)
            }
        };
        body.set_face_surface(
            f,
            FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::of_same_sense(sense),
            },
        )
        .unwrap();
    }
}

/// A parallelepiped cornered at `p`, spanned by `edges`, moved into `body`'s
/// one solid: its corner there.
fn corner_at(body: &mut Body<f64>, p: Point3<f64>, edges: [Vec3<f64>; 3]) -> VertexKey {
    let [mut a, mut b, e] = edges;
    if a.cross(b).dot(e) < 0.0 {
        std::mem::swap(&mut a, &mut b);
    }
    let part = mapped_cube::<f64>(move |u, v, w| p + a * u + b * v + e * w, Tol::witness());
    let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
    graft_in(body, &part);
    let near = |v: VertexKey| (body.points[body.vertices[v].point] - p).norm() < 1e-9;
    body.vertices
        .keys()
        .find(|&v| !before.contains(&v) && near(v))
        .unwrap()
}

/// **Two thorns of one solid, tip to tip at `c`**: [`thorn_and_corner`]'s
/// carriers from `x = −1` to `x = 1` past `c`. Its three edges, the line and
/// the two circles' arcs, run through `c` with no vertex there, and each of
/// its three side faces is pinched there between two of them. The body, its
/// side faces and the three edges.
fn double_thorn(c: Point3<f64>) -> (Body<f64>, Vec<FaceKey>, Vec<EdgeKey>) {
    let [_, side_y, side_z] = thorn_base(Point3::origin(), 1.0);
    let mut body = Body::<f64>::new();
    crate::test_support_fixtures::prism_ops(
        &mut body,
        &[(0.0, 0.0), (side_y.y, 0.0), (0.0, side_z.z)],
        (-1.0, 1.0),
        |y, z, x| c + Vec3::new(x, y, z),
        crate::test_support_fixtures::FaceGeometry::Certified,
        Tol::witness(),
    );
    on_thorn_carriers(&mut body, c, &[-1.0, 1.0]);
    let at = |v: VertexKey| body.points[body.vertices[v].point];
    let past = |v: VertexKey| (at(v) - c).x > 0.0;
    let edges: Vec<EdgeKey> = body
        .edges
        .iter()
        .filter(|(_, e)| {
            let far = body.half_edge_end(e.he_plus).unwrap();
            past(body.half_edges[e.he_plus].start) != past(far)
        })
        .map(|(k, _)| k)
        .collect();
    let faces = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let cycles = body.proven_face(f).cycles();
            let mut starts = cycles
                .flat_map(|(_, cycle)| cycle)
                .map(|he| past(body.half_edges[he].start));
            let first = starts.next().unwrap();
            starts.any(|side| side != first)
        })
        .collect();
    (body, faces, edges)
}

/// **A solid pinched to a point, three edges through it and no vertex of
/// theirs there, is read at the pinch**: [`double_thorn`], and a
/// parallelepiped's corner on the point, tied to the three edges. Each side
/// face is held inside two edges and is two horns, and the horns are two
/// thorns. The corner clear of both rays rests; one round the ray of either
/// crosses it. Near the origin and far off it. Red where a face pinched
/// between two edges is a half plane beside each, or no reading.
#[test]
fn two_thorns_tip_to_tip_are_read_with_no_vertex_there() {
    let clear = [
        Vec3::new(0.0, -0.3, 0.1),
        Vec3::new(0.1, 0.1, -0.3),
        Vec3::new(-0.1, 0.1, -0.3),
    ];
    let round = |way: f64| {
        [
            Vec3::new(0.3 * way, 0.3, -0.1),
            Vec3::new(0.3 * way, -0.1, 0.3),
            Vec3::new(0.3 * way, -0.2, -0.2),
        ]
    };
    for far in [0.0, 4.5e2] {
        let c = Point3::new(0.3 + far, 0.2 - 2.0 * far, 0.5 * far);
        let verdict = |edges| {
            let (mut body, faces, through) = double_thorn(c);
            assert_eq!(
                (faces.len(), through.len()),
                (3, 3),
                "the side faces and edges"
            );
            let corner = corner_at(&mut body, c, edges);
            let ties = Ties {
                ve: through.into_iter().map(|e| (corner, e)).collect(),
                ..Ties::default()
            };
            read(&body, corner, &ties).1
        };
        let rests = verdict(clear);
        assert!(
            matches!(rests, TouchVerdict::Rest(_)),
            "{far} off: {rests:?}"
        );
        for way in [1.0, -1.0] {
            let crossed = verdict(round(way));
            assert_eq!(crossed, TouchVerdict::Crossing, "{far} off, round {way}");
        }
    }
}

/// **A block bored so that the rim is tangent, at `c`, to a line across its
/// top**: `z` from `c − 1` to `c`, `y` down to −1, and the bore of radius
/// [`A`] about the axis through `c + (0, A, 0)`. With `seam` the top is cut
/// along the line `y = 0` into two faces on one carrier, so that the strip
/// between the line and the rim is pinched at `c`, and the edge that pinches
/// it is a seam. The body, and its edges through `c`.
fn block_with_a_tangent_rim(c: Point3<f64>, seam: bool) -> (Body<f64>, Vec<EdgeKey>) {
    use crate::test_support_fixtures::{FaceGeometry, prism_ops};
    let tol = Tol::witness();
    let h = A - (A * A - 1.0).sqrt();
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &[
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 0.0),
            (1.0, h),
            (-1.0, h),
            (-1.0, 0.0),
        ],
        (-1.0, 0.0),
        |x, y, z| c + Vec3::new(x, y, z),
        FaceGeometry::Certified,
        tol,
    );
    let vertex = |body: &Body<f64>, x: f64, y: f64, z: f64| {
        let want = c + Vec3::new(x, y, z);
        let near = |v: VertexKey| (body.points[body.vertices[v].point] - want).norm() < 1e-9;
        body.vertices.keys().find(|&v| near(v)).unwrap()
    };
    let half_edge = |body: &Body<f64>, a: VertexKey, b: VertexKey| {
        body.faces()
            .find_map(|(f, _)| body.find_half_edge(f, a, b).map(|he| (f, he)))
            .unwrap()
    };
    let axis = |z: f64| c + Vec3::new(0.0, A, z);
    let mut rim = None;
    for z in [-1.0, 0.0] {
        let (a, b) = (vertex(&body, 1.0, h, z), vertex(&body, -1.0, h, z));
        let e = body.half_edges[half_edge(&body, a, b).1].edge;
        let spec = arc_on(&body, e, axis(z), Vec3::unit_z(), A);
        body.set_edge_curve(e, spec, tol).unwrap();
        rim = Some(e);
    }
    let rim = rim.unwrap();
    // The rim's two faces: the wall runs it one way and the top the other.
    let (a, b) = (vertex(&body, 1.0, h, 0.0), vertex(&body, -1.0, h, 0.0));
    let ((top, _), (wall, _)) = (half_edge(&body, a, b), half_edge(&body, b, a));
    body.set_face_surface(
        wall,
        crate::euler::FaceSurface::New {
            surface: geom::Surface::Cylinder {
                frame: geom::Frame::new(axis(0.0), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(A, tol),
            },
            sense: geom_brep::FaceSense::AGAINST,
        },
    )
    .unwrap();
    let mut through = vec![rim];
    if seam {
        let (l, r) = (vertex(&body, -1.0, 0.0, 0.0), vertex(&body, 1.0, 0.0, 0.0));
        let out = |body: &Body<f64>, v: VertexKey| {
            let cycles = body.proven_face(top).cycles();
            cycles
                .flat_map(|(_, cycle)| cycle)
                .find(|&he| body.half_edges[he].start == v)
                .unwrap()
        };
        let cut = crate::euler::MefSite::Chords {
            he1: out(&body, l),
            he2: out(&body, r),
        };
        let cut = body.mef_chord(cut, tol).unwrap();
        assert_eq!(
            body.faces[cut.face].surface, body.faces[top].surface,
            "one carrier"
        );
        through.push(cut.edge);
    }
    (body, through)
}

/// **[`double_thorn`] with its curved face cut along a seam through `c`**,
/// a third circle on the sphere between the other two: the two halves are on
/// one carrier, each pinched at `c` between the seam and an edge of the
/// thorns. The body and the four edges through `c`.
fn double_thorn_cut(c: Point3<f64>) -> (Body<f64>, Vec<EdgeKey>) {
    use crate::euler::FaceSurface;
    let tol = Tol::witness();
    let x = Vec3::unit_x();
    let near = |q: Point3<f64>, r: Point3<f64>| (q - r).norm() < 1e-9;
    // The sphere's circles through `c` along `x`, by the direction their
    // centres lie in, and where each stands a unit along `x`.
    let circles = [0.0_f64, 0.8, core::f64::consts::FRAC_PI_2].map(|turn| {
        let toward = Vec3::new(0.0, turn.cos(), turn.sin());
        let radius = toward.dot(Vec3::new(0.0, A, B));
        (
            toward,
            radius,
            toward * (radius - (radius * radius - 1.0).sqrt()),
        )
    });
    let mut body = Body::<f64>::new();
    let profile: Vec<(f64, f64)> = core::iter::once((0.0, 0.0))
        .chain(circles.map(|(_, _, at)| (at.y, at.z)))
        .collect();
    crate::test_support_fixtures::prism_ops(
        &mut body,
        &profile,
        (-1.0, 1.0),
        |y, z, x| c + Vec3::new(x, y, z),
        crate::test_support_fixtures::FaceGeometry::Certified,
        tol,
    );
    let at = |body: &Body<f64>, v: VertexKey| body.points[body.vertices[v].point];
    // Which circle a point stands on; the line's points stand on none.
    let on = |q: Point3<f64>| {
        let side = x * (q - c).x;
        circles
            .iter()
            .position(|&(.., rise)| near(q, c + side + rise))
    };
    let mut through = Vec::new();
    for e in body.edges.keys().collect::<Vec<_>>() {
        let he = body.edges[e].he_plus;
        let (p, q) = (
            at(&body, body.half_edges[he].start),
            at(&body, body.half_edge_end(he).unwrap()),
        );
        let along = (p - c).x;
        let long = along * (q - c).x < 0.0;
        if long {
            through.push(e);
        }
        let (centre, axis, radius) = match (on(p), on(q)) {
            (Some(k), Some(_)) if long => {
                let (toward, radius, _) = circles[k];
                (c + toward * radius, x.cross(toward), radius)
            }
            (Some(_), Some(_)) => (c + Vec3::new(along, A, B), x, (A * A + B * B - 1.0).sqrt()),
            _ => continue,
        };
        let spec = arc_on(&body, e, centre, axis, radius);
        body.set_edge_curve(e, spec, tol).unwrap();
    }
    let sphere = body.add_surface(geom::Surface::Sphere {
        frame: geom::Frame::new(c + Vec3::new(0.0, A, B), x, Vec3::unit_y()),
        radius: geom::Radius::fixture((A * A + B * B).sqrt(), tol),
    });
    let mut halves = 0;
    for f in body.faces().map(|(f, _)| f).collect::<Vec<_>>() {
        let cycles = body.proven_face(f).cycles();
        let held: Vec<Point3<f64>> = cycles
            .flat_map(|(_, cycle)| cycle)
            .map(|he| at(&body, body.half_edges[he].start))
            .collect();
        if held.iter().all(|&q| on(q).is_some()) {
            halves += 1;
            let surface = FaceSurface::Shared {
                key: sphere,
                sense: geom_brep::FaceSense::AGAINST,
            };
            body.set_face_surface(f, surface).unwrap();
        }
    }
    assert_eq!((halves, through.len()), (2, 4), "two halves, four edges");
    (body, through)
}

/// **A pinched face whose edge there is a seam too never reads against the
/// sheet it is a strip of** ([`tangent_sectors`], `second_order::joined`).
/// Such a strip is horns, which are no sectors, so the seam joins nothing,
/// and it can cost the reading. It gives no other.
///
/// - [`double_thorn`] whole: a corner clear of the thorns rests and one round
///   either crosses. With its curved face cut ([`double_thorn_cut`]) each is
///   unread: the seam's bend lies between its neighbours', on their line, so
///   the thorn's section has a corner of half a turn.
/// - [`block_with_a_tangent_rim`]: a corner clear of the block rests on it
///   with its top whole. With the top cut along the line that touches the
///   rim it is unread: the strip's horns stand between two half planes.
///
/// Red where a pinched face is a half plane beside each of its edges.
#[test]
fn a_face_pinched_at_a_seam_never_reads_against_its_whole_sheet() {
    let clear = [
        Vec3::new(0.0, -0.3, 0.1),
        Vec3::new(0.1, 0.1, -0.3),
        Vec3::new(-0.1, 0.1, -0.3),
    ];
    let round = |way: f64| {
        [
            Vec3::new(0.3 * way, 0.3, -0.1),
            Vec3::new(0.3 * way, -0.1, 0.3),
            Vec3::new(0.3 * way, -0.2, -0.2),
        ]
    };
    let above = [
        Vec3::new(0.3, 0.0, 0.1),
        Vec3::new(-0.2, 0.2, 0.2),
        Vec3::new(-0.1, -0.2, 0.3),
    ];
    let verdict = |mut body: Body<f64>, through: Vec<EdgeKey>, c, edges| {
        let corner = corner_at(&mut body, c, edges);
        let ties = Ties {
            ve: through.into_iter().map(|e| (corner, e)).collect(),
            ..Ties::default()
        };
        read(&body, corner, &ties).1
    };
    let unread = || TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    for far in [0.0, 4.5e2] {
        let c = Point3::new(0.3 + far, 0.2 - 2.0 * far, 0.5 * far);
        for cut in [false, true] {
            let thorns = |edges| {
                let (body, through) = if cut {
                    double_thorn_cut(c)
                } else {
                    let (body, _, through) = double_thorn(c);
                    (body, through)
                };
                verdict(body, through, c, edges)
            };
            let got = [clear, round(1.0), round(-1.0)].map(thorns);
            if cut {
                assert_eq!(
                    got,
                    [(); 3].map(|()| unread()),
                    "{far} off, the curved face cut"
                );
            } else {
                assert!(
                    matches!(
                        got,
                        [
                            TouchVerdict::Rest(_),
                            TouchVerdict::Crossing,
                            TouchVerdict::Crossing
                        ]
                    ),
                    "{far} off, whole: {got:?}"
                );
            }
        }
        let block = |seam| {
            let (body, through) = block_with_a_tangent_rim(c, seam);
            verdict(body, through, c, above)
        };
        let whole = block(false);
        assert!(
            matches!(whole, TouchVerdict::Rest(_)),
            "{far} off, the top whole: {whole:?}"
        );
        assert_eq!(
            block(true),
            unread(),
            "{far} off, the top cut at its rim's tangent"
        );
    }
}

/// **Off the point where two edges are tangent, a pinched face's two passes
/// disagree, and the link refuses them** ([`tangent_sectors`]):
/// [`double_thorn`]'s three side faces read at a point of its line 100 ε and
/// 300 ε off the pinch, each edge still in the band of it. Each face gives
/// its pieces there, and the link they make does not close. At the pinch
/// itself it rests. Red where the pieces are taken for a link that closes.
#[test]
fn a_pinched_face_read_off_its_tangent_point_does_not_close() {
    let c = Point3::origin();
    let (body, faces, through) = double_thorn(c);
    let geo = snapshot(&body);
    let holds: std::collections::BTreeMap<FaceKey, Vec<Held>> = faces
        .iter()
        .map(|&f| {
            let own = body.proven_face(f).cycles().flat_map(|(_, cycle)| cycle);
            let own: Vec<_> = own.map(|he| body.half_edges[he].edge).collect();
            let held = through.iter().filter(|e| own.contains(e));
            (f, held.map(|&e| Held::Edge(e)).collect())
        })
        .collect();
    let read = |x: f64| {
        let p = c + Vec3::new(x, 0.0, 0.0);
        for (&f, held) in &holds {
            let pieces = tangent_sectors(&body, &geo, f, p, held, band());
            assert_eq!(pieces.map(|p| p.len()), Ok(2), "{f:?} at {x}: two passes");
        }
        Link::tangent_of(&body, &geo, &holds, p, band()).map_or_else(TouchVerdict::from, |link| {
            rest::one_material_tangent(&link, band())
        })
    };
    let at = read(0.0);
    assert!(matches!(at, TouchVerdict::Rest(_)), "at the pinch: {at:?}");
    let eps = Tol::witness().eps();
    for off in [100.0, 300.0, -100.0, -300.0] {
        assert_eq!(
            read(off * eps),
            TouchVerdict::Unread(TouchUnread::Unanalysed),
            "{off} ε off"
        );
    }
}

/// **A face more than two passes hold the point inside is not read**
/// ([`tangent_sectors`]): a lamina of six sides, three of them the lines
/// through the origin at 0°, 60° and 120°, its face the three wedges between
/// them. Held inside two of the lines it is read. Red where one pass is cut
/// by whichever other comes first in the loop.
#[test]
fn a_face_held_by_more_than_two_passes_refuses() {
    use crate::euler::{MefSite, MevSite};
    let tol = Tol::witness();
    let at = |turns: f64| {
        let (y, x) = (turns * core::f64::consts::FRAC_PI_3).sin_cos();
        Point3::new(x, y, 0.0)
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(3.0), geom_brep::FaceSense::ALONG).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let first = body.mev_line(lone, at(0.0), tol).unwrap();
    let mut last = first;
    let mut sides = vec![first.edge];
    for turns in [1.0, 4.0, 5.0, 2.0] {
        let site = MevSite::Fan {
            he1: last.he_minus,
            he2: last.he_minus,
        };
        last = body.mev_line(site, at(turns), tol).unwrap();
        sides.push(last.edge);
    }
    let close = MefSite::Chords {
        he1: last.he_minus,
        he2: first.he_plus,
    };
    let f = body.mef_chord(close, tol).unwrap().face;
    let plane = crate::euler::FaceSurface::New {
        surface: geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        },
        sense: geom_brep::FaceSense::AGAINST,
    };
    body.set_face_surface(f, plane).unwrap();
    let geo = snapshot(&body);
    let read = |held: &[EdgeKey]| {
        let holds: Vec<Held> = held.iter().map(|&e| Held::Edge(e)).collect();
        tangent_sectors(&body, &geo, f, Point3::origin(), &holds, band())
    };
    let through = [sides[0], sides[2], sides[4]];
    assert_eq!(read(&through[..2]).unwrap().len(), 2, "two passes");
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    assert_eq!(read(&through).err(), Some(unread), "three passes");
}

/// **A thorn of its solid's own**, its tip at `c`: the material outside
/// the sphere about `c + (0, A, B)` through `c`, with `y` and `z` above
/// `c`'s and `x` short of a unit past it. Three faces leave the tip
/// along `+x`, each a horn: the plane `z` (outward `−z`) between the
/// line along `x` and the sphere's circle in it, the plane `y` (outward
/// `−y`) between the line and the circle in that, and the sphere
/// (outward toward its centre) between the two circles. One order
/// down along `+x` they are the triangle of the line at `0` and the
/// circles at `(0, 1/A, 0)` and `(0, 0, 1/B)`. A parallelepiped's
/// corner, spanned by `edges`, is grafted on at the tip into the
/// thorn's solid. Returns the body, the corner, and the tie that holds
/// it at the tip.
fn thorn_and_corner(c: Point3<f64>, edges: [Vec3<f64>; 3]) -> (Body<f64>, VertexKey, Ties) {
    let mut body = thorn(c);
    let near = |v: &VertexKey| (body.points[body.vertices[*v].point] - c).norm() < 1e-9;
    let tip = body.vertices.keys().find(near).unwrap();
    let corner = corner_at(&mut body, c, edges);
    let ties = Ties {
        vv: vec![(corner, tip), (tip, corner)],
        ..Ties::default()
    };
    (body, corner, ties)
}

/// [`thorn_and_corner`]'s thorn alone.
fn thorn(c: Point3<f64>) -> Body<f64> {
    use crate::euler::{MefSite, MevSite};
    let tol = Tol::witness();
    let (tip, [base, side_y, side_z]) = (c, thorn_base(c, 1.0));
    let mut body = Body::<f64>::new();
    // A tetrahedron by Euler's operators, every edge a chord, then its
    // curved edges and its faces put on their carriers.
    let seed = body.mvfs(tip, geom_brep::FaceSense::ALONG).unwrap();
    let ab = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            base,
            tol,
        )
        .unwrap();
    let bc = body
        .mev_line(
            MevSite::Fan {
                he1: ab.he_minus,
                he2: ab.he_minus,
            },
            side_y,
            tol,
        )
        .unwrap();
    let tri = body
        .mef_chord(
            MefSite::Chords {
                he1: bc.he_minus,
                he2: ab.he_plus,
            },
            tol,
        )
        .unwrap();
    let s = body
        .mev_line(
            MevSite::Fan {
                he1: ab.he_plus,
                he2: ab.he_plus,
            },
            side_z,
            tol,
        )
        .unwrap();
    let f_abd = body
        .mef_chord(
            MefSite::Chords {
                he1: s.he_minus,
                he2: bc.he_plus,
            },
            tol,
        )
        .unwrap();
    body.mef_chord(
        MefSite::Chords {
            he1: tri.he_plus,
            he2: f_abd.he_plus,
        },
        tol,
    )
    .unwrap();
    on_thorn_carriers(&mut body, c, &[1.0]);
    body
}

/// **A thorn of the solid's own, its three faces horns at its tip,
/// reads whole one order down**: a parallelepiped's corner grafted on
/// at the tip, away from the thorn's ray, rests; one round the ray, its
/// material holding the thorn, crosses it, through the whole census too.
/// The census finds exactly one more crossing, and it is expected: the
/// box's far corner, `e₀ + e₁ + e₂` from the tip, lands on the thorn's
/// line edge inside the thorn, where the two solids' boundaries cross
/// too. Near the origin and placed with `far = 450` (largest coordinate near 900 m). Red where a horn reads as
/// the whole turn, a thorn's side reads the other way, the cone round it
/// is not read, or the thorn inside the corner's material passes.
#[test]
fn a_thorn_of_its_own_reads_its_horns_one_order_down() {
    let away = [
        Vec3::new(-0.3, 0.1, 0.1),
        Vec3::new(-0.1, -0.3, 0.1),
        Vec3::new(-0.1, 0.1, -0.3),
    ];
    let round = [
        Vec3::new(0.3, 0.3, -0.1),
        Vec3::new(0.3, -0.1, 0.3),
        Vec3::new(0.3, -0.2, -0.2),
    ];
    for far in [0.0, 4.5e2] {
        let c = Point3::new(0.3 + far, 0.2 - 2.0 * far, 0.5 * far);
        let (body, corner, ties) = thorn_and_corner(c, away);
        let (planar, verdict) = read(&body, corner, &ties);
        assert_eq!(
            planar,
            TouchUnread::Curved(CurvedUnread::Unreadable),
            "{far} off: a sphere face"
        );
        assert!(
            matches!(verdict, TouchVerdict::Rest(_)),
            "{far} off, the corner away: {verdict:?}"
        );
        let found = swept(body, corner, ties.vv[0].1);
        assert!(found.is_empty(), "{far} off, the corner away: {found:?}");
        let (body, corner, ties) = thorn_and_corner(c, round);
        let (_, verdict) = read(&body, corner, &ties);
        assert_eq!(
            verdict,
            TouchVerdict::Crossing,
            "{far} off, the corner round the thorn"
        );
        let body_tip = body.points[body.vertices[ties.vv[0].1].point];
        let tip = witness(body_tip);
        let found = swept(body, corner, ties.vv[0].1);
        let corner_far = body_tip + round[0] + round[1] + round[2];
        let parse = |w: &str| -> Option<Point3<f64>> {
            let xyz: Vec<f64> = w
                .trim_matches(|c| c == '(' || c == ')')
                .split(", ")
                .map(|t| t.parse().ok())
                .collect::<Option<_>>()?;
            Some(Point3::new(*xyz.first()?, *xyz.get(1)?, *xyz.get(2)?))
        };
        let at: Vec<Point3<f64>> = found
            .iter()
            .filter_map(|e| match e {
                ValidationError::BoundaryCrossesItself { witness, .. } => parse(witness),
                _ => None,
            })
            .collect();
        let near = |q: Point3<f64>| at.iter().any(|&r| (r - q).norm() < 1e-9);
        assert!(
            found.len() == 2 && at.len() == 2 && near(body_tip) && near(corner_far),
            "{far} off, the corner round the thorn crosses at its tip {tip} and at the \
             box's far corner {corner_far:?}: {found:?}"
        );
    }
}

/// The radius of [`cusp_cavity`]'s two walls, and how far out from their
/// line its far wall stands.
const WALL: f64 = 0.87;
const FAR: f64 = 0.85;

/// **A cavity whose two walls kiss along a line that ends at `c`**, a void
/// shell: between two cylinders of radius [`WALL`] tangent along the line,
/// their centres to either side of it along `y`, its floor square to the
/// line at `c`. The gap opens from `c` over the quarter of the plane `y = 0`
/// about `+x`, which the line and the floor bound.
fn cusp_cavity(c: Point3<f64>) -> Body<f64> {
    use crate::euler::FaceSurface;
    use crate::test_support_fixtures::{FaceGeometry, prism_ops};
    let tol = Tol::witness();
    let s = core::f64::consts::FRAC_1_SQRT_2;
    // Across the gap, out from the line, and along the line.
    let (x, y, z) = (Vec3::unit_y(), Vec3::new(s, 0.0, s), Vec3::new(s, 0.0, -s));
    let at = |a: f64, b: f64, h: f64| c + x * a + y * b + z * h;
    let far = FAR;
    let wide = WALL - (WALL * WALL - far * far).sqrt();
    let mut body = Body::<f64>::new();
    // Clockwise from above: the shell inside out.
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (-wide, far), (wide, far)],
        (0.0, 1.2),
        at,
        FaceGeometry::Certified,
        tol,
    );
    let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
    for side in [-1.0, 1.0] {
        let axis = |h: f64| at(side * WALL, 0.0, h);
        for h in [0.0, 1.2] {
            let ends = [at(0.0, 0.0, h), at(side * wide, far, h)];
            let e = body
                .edges
                .iter()
                .find(|(_, e)| {
                    let he = e.he_plus;
                    let q = [body.half_edges[he].start, body.half_edge_end(he).unwrap()]
                        .map(|v| body.points[body.vertices[v].point]);
                    ends.iter().all(|&p| q.iter().any(|&q| near(p, q)))
                })
                .map(|(e, _)| e)
                .unwrap();
            let spec = arc_on(&body, e, axis(h), z, WALL);
            body.set_edge_curve(e, spec, tol).unwrap();
        }
        let corners = [at(0.0, 0.0, 0.0), at(side * wide, far, 1.2)];
        let wall = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                let held: Vec<Point3<f64>> = body
                    .proven_face(f)
                    .cycles()
                    .flat_map(|(_, cycle)| cycle)
                    .map(|he| body.points[body.vertices[body.half_edges[he].start].point])
                    .collect();
                held.len() == 4 && corners.iter().all(|&p| held.iter().any(|&q| near(p, q)))
            })
            .unwrap();
        body.set_face_surface(
            wall,
            FaceSurface::New {
                surface: geom::Surface::Cylinder {
                    frame: geom::Frame::new(axis(0.0), z, y),
                    radius: geom::Radius::fixture(WALL, tol),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    }
    body
}

/// **[`cusp_cavity`] with a thorn that runs back from its far wall to `c`**,
/// one void shell: [`thorn_and_corner`]'s thorn, its base a ring in the wall
/// and not a face of its own. The solid round it is connected.
fn cusp_cavity_with_a_thorn(c: Point3<f64>) -> Body<f64> {
    use crate::euler::{FaceSurface, MefSite, MevSite};
    let tol = Tol::witness();
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let out = Vec3::new(s, 0.0, s);
    let mut body = cusp_cavity(c);
    // Where the thorn's line and its two circles meet the wall, `FAR` out:
    // the line and the circle in `z` at `x`, the circle in `y` at `x₂`.
    let x = FAR / s;
    let k = B - x;
    let x2 = (-k + (2.0 * B * B - k * k).sqrt()) / 2.0;
    let base = [
        c + Vec3::new(x, 0.0, 0.0),
        c + Vec3::new(x, A - (A * A - x * x).sqrt(), 0.0),
        c + Vec3::new(x2, 0.0, B - (B * B - x2 * x2).sqrt()),
    ];
    let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
    let at = |body: &Body<f64>, he| body.points[body.vertices[body.half_edges[he].start].point];
    let held = |body: &Body<f64>, f: FaceKey| -> Vec<HalfEdgeKey> {
        let cycles = body.proven_face(f).cycles();
        cycles.flat_map(|(_, cycle)| cycle).collect()
    };
    let wall = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            held(&body, f)
                .iter()
                .all(|&he| ((at(&body, he) - c).dot(out) - FAR).abs() < 1e-9)
        })
        .unwrap();
    // A strut from a corner of the wall on the side of `−y`, the triangle at
    // its end, counterclockwise from inside the cavity, and the strut taken
    // away.
    let from = held(&body, wall)
        .into_iter()
        .find(|&he| (at(&body, he) - c).y < 0.0)
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let strut = body.mev_line(fan(from), base[0], tol).unwrap();
    let one = body.mev_line(fan(strut.he_minus), base[2], tol).unwrap();
    let two = body.mev_line(fan(one.he_minus), base[1], tol).unwrap();
    let cut = body
        .mef_chord(
            MefSite::Chords {
                he1: two.he_minus,
                he2: one.he_plus,
            },
            tol,
        )
        .unwrap();
    let three = |f: FaceKey| held(&body, f).len() == 3;
    let mut base_face = [cut.face, wall].into_iter().find(|&f| three(f)).unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    // The triangle drawn out to the tip.
    let start = |body: &Body<f64>, f: FaceKey, p: Point3<f64>| {
        let all = held(body, f);
        all.into_iter().find(|&he| near(at(body, he), p)).unwrap()
    };
    let he = start(&body, base_face, base[0]);
    body.mev_line(fan(he), c, tol).unwrap();
    for p in [base[1], base[2]] {
        let site = MefSite::Chords {
            he1: start(&body, base_face, c),
            he2: start(&body, base_face, p),
        };
        let cut = body.mef_chord(site, tol).unwrap();
        // The part still to be cut holds every base point not yet joined.
        base_face = [cut.face, base_face]
            .into_iter()
            .max_by_key(|&f| held(&body, f).len())
            .unwrap();
    }
    // The carriers: the two circles, the sphere's in the wall, and the faces.
    let centre = c + Vec3::new(0.0, A, B);
    let edges: Vec<EdgeKey> = body.edges.keys().collect();
    for e in edges {
        let he = body.edges[e].he_plus;
        let ends = [
            at(&body, he),
            body.points[body.vertices[body.half_edge_end(he).unwrap()].point],
        ];
        let joins = |p, q| ends.iter().any(|&r| near(r, p)) && ends.iter().any(|&r| near(r, q));
        let (middle, axis, radius) = if joins(c, base[1]) {
            (c + Vec3::new(0.0, A, 0.0), Vec3::unit_z(), A)
        } else if joins(c, base[2]) {
            (c + Vec3::new(0.0, 0.0, B), Vec3::unit_y(), B)
        } else if joins(base[1], base[2]) {
            let off = FAR - (centre - c).dot(out);
            (centre + out * off, out, (A * A + B * B - off * off).sqrt())
        } else {
            continue;
        };
        let spec = arc_on(&body, e, middle, axis, radius);
        body.set_edge_curve(e, spec, tol).unwrap();
    }
    let sides: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    for f in sides {
        let on: Vec<Point3<f64>> = held(&body, f).iter().map(|&he| at(&body, he)).collect();
        let holds = |p| on.iter().any(|&q| near(p, q));
        if on.len() != 3 || !holds(c) || base.iter().filter(|&&p| holds(p)).count() != 2 {
            continue;
        }
        let plane = |normal: Vec3<f64>| geom::Surface::Plane {
            frame: geom::Frame::new(c, normal, Vec3::unit_x()),
        };
        let (surface, sense) = if !holds(base[2]) {
            (plane(-Vec3::unit_z()), geom_brep::FaceSense::ALONG)
        } else if !holds(base[1]) {
            (plane(-Vec3::unit_y()), geom_brep::FaceSense::ALONG)
        } else {
            (
                geom::Surface::Sphere {
                    frame: geom::Frame::new(centre, Vec3::unit_x(), Vec3::unit_y()),
                    radius: geom::Radius::fixture((A * A + B * B).sqrt(), tol),
                },
                geom_brep::FaceSense::AGAINST,
            )
        };
        body.set_face_surface(f, FaceSurface::New { surface, sense })
            .unwrap();
    }
    body
}

/// The corners of `body` that stand at `c`, tied to each other and put on one
/// point: how many, what the self-touch there reads ([`read`]), and what the
/// whole census finds ([`swept`]).
fn met_at(mut body: Body<f64>, c: Point3<f64>) -> (usize, TouchVerdict, Vec<ValidationError>) {
    let near = |v: &VertexKey| (body.points[body.vertices[*v].point] - c).norm() < 1e-9;
    let at: Vec<VertexKey> = body.vertices.keys().filter(near).collect();
    let vv = at
        .iter()
        .flat_map(|&a| at.iter().map(move |&b| (a, b)))
        .filter(|(a, b)| a != b)
        .collect();
    let ties = Ties {
        vv,
        ..Ties::default()
    };
    let verdict = read(&body, at[0], &ties).1;
    for &v in &at[2..] {
        let old = body.vertices[v].point;
        body.vertices[v].point = body.vertices[at[0]].point;
        body.points.remove(old);
    }
    (at.len(), verdict, swept(body, at[1], at[0]))
}

/// **A thorn standing between two posts is no crossing**: two half-disc
/// posts ([`crate::tier3_tests::half_disc`]) on either side of the plane
/// `x = c.x`, each tangent to it at a corner at `c`, the second turned so
/// that each wall runs on past the other's edge there, over 0 to 60 degrees
/// from `+y` toward `+z`. They rest, and so they do with a [`thorn`] of tip
/// `c` that points away from the gap. With one that stands in it, touching
/// neither, the touch is refused, and the whole census finds nothing else.
/// Red where the thorn is read against the posts without their gap.
#[test]
fn a_thorn_between_two_posts_is_no_crossing() {
    let tol = Tol::witness();
    let c = Point3::new(0.3, 0.2, 0.1);
    let turned = |body: &Body<f64>, axis: Vec3<f64>, by: f64| {
        let map = geom_core::Affine3::rotation_about_axis(c, axis.normalize(), by);
        crate::transform_rigid(body, &geom_core::test_support::rigid(&map, tol)).unwrap()
    };
    let x = Vec3::unit_x();
    for (radii, clear, between) in [
        (
            [R, R],
            &[(None, 2), (Some(200.0), 3)][..],
            &[20.0, 30.0][..],
        ),
        ([0.6, 0.9], &[], &[30.0]),
    ] {
        let of = |thorn_at: Option<f64>| {
            let [mut body, other] =
                radii.map(|r| crate::tier3_tests::half_disc(r, H, (c.x - r, c.y, c.z), false, tol));
            let (s, co) = 30f64.to_radians().sin_cos();
            // A half turn about the ray at 30 degrees: `x` to `−x`, and the
            // direction at `t` to the one at `60 − t`.
            graft_in(
                &mut body,
                &turned(&other, Vec3::new(0.0, co, s), core::f64::consts::PI),
            );
            if let Some(deg) = thorn_at {
                // Its ray to `+y`, bent to `+x`, and then round to `deg`.
                let up = turned(&thorn(c), Vec3::new(1.0, 1.0, 0.0), core::f64::consts::PI);
                graft_in(&mut body, &turned(&up, x, deg.to_radians()));
            }
            met_at(body, c)
        };
        for &(thorn_at, corners) in clear {
            let (n, verdict, found) = of(thorn_at);
            assert!(
                n == corners && matches!(verdict, TouchVerdict::Rest(_)) && found.is_empty(),
                "{radii:?}, {thorn_at:?}: {n}, {verdict:?}, {found:?}"
            );
        }
        for &deg in between {
            let (n, verdict, found) = of(Some(deg));
            assert_eq!(
                (n, verdict),
                (3, TouchVerdict::Unread(TouchUnread::InBand)),
                "{radii:?}, {deg}"
            );
            assert!(
                matches!(
                    found.as_slice(),
                    [ValidationError::BoundaryCrossesItselfUndecided { .. }]
                ),
                "{radii:?}, {deg}: {found:?}"
            );
        }
    }
}

/// **A thorn standing in a cavity's gap is no crossing**: a block cornered
/// at `c` round a cavity ([`cusp_cavity`]) rests, and round a thorn
/// ([`thorn_and_corner`]) crosses it. With both, the thorn stands in the
/// gap, between walls that bend from it faster than its faces do, and the
/// solid meets itself at `c` alone; so it does where the thorn runs back to
/// the cavity's far wall ([`cusp_cavity_with_a_thorn`]). Whether a thorn fits is not read, so
/// that refuses, through the whole census too, which finds nothing else.
/// Red where the thorn is read against the block without the cavity.
#[test]
fn a_thorn_standing_in_a_cavitys_gap_is_no_crossing() {
    // The block's edges, 75° off the thorn's ray `+x`, round the cavity.
    let round: [Vec3<f64>; 3] = core::array::from_fn(|k| {
        let (s, co) = (0.4 + k as f64 * core::f64::consts::TAU / 3.0).sin_cos();
        let (l, r) = 75f64.to_radians().sin_cos();
        Vec3::new(r, l * co, l * s) * 7.0
    });
    let c = Point3::new(0.3, 0.2, 0.0);
    let of = |with_thorn: bool, cavity: Option<fn(Point3<f64>) -> Body<f64>>| {
        let mut body = if with_thorn {
            thorn_and_corner(c, round).0
        } else {
            let [a, b, e] = round;
            mapped_cube::<f64>(move |u, v, w| c + a * u + b * v + e * w, Tol::witness())
        };
        if let Some(cavity) = cavity {
            graft_in(&mut body, &cavity(c));
        }
        met_at(body, c)
    };
    let (n, verdict, found) = of(false, Some(cusp_cavity));
    assert!(matches!(verdict, TouchVerdict::Rest(_)), "{verdict:?}");
    assert!(n == 2 && found.is_empty(), "{n}: {found:?}");
    let (n, verdict, found) = of(true, None);
    assert_eq!((n, verdict, found.len()), (2, TouchVerdict::Crossing, 1));
    for (n, verdict, found) in [
        of(false, Some(cusp_cavity_with_a_thorn)),
        of(true, Some(cusp_cavity)),
    ] {
        assert_eq!((n, verdict), (3, TouchVerdict::Unread(TouchUnread::InBand)));
        assert!(
            matches!(
                found.as_slice(),
                [ValidationError::BoundaryCrossesItselfUndecided { .. }]
            ),
            "{found:?}"
        );
    }
}

/// **A solid touching itself at a lone vertex of its curved wall
/// refuses as a lone loop**: the post's wall holds a one-vertex ring at
/// the wall seat, and the parallelepiped's corner rests on it, tied
/// vertex to vertex. The wall is curved, so the planar reading aborts
/// and the tangent cones read the wall at its corner there: the lone
/// vertex, which has no tangent sector ([`TouchUnread::LoneLoop`]). Red
/// where the lone loop read as an unwalkable one ([`TouchUnread::Corrupt`]).
#[test]
fn a_self_touch_at_a_lone_vertex_of_a_curved_wall_refuses_as_a_lone_loop() {
    use crate::euler::MevSite;
    let tol = Tol::witness();
    let c = Point3::new(0.3, 0.2, 0.0);
    let off = [[0.3, 0.1, -0.05], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
    let (mut body, corner, _) = seat(c, Seat::Wall, off);
    let p = c + Vec3::new(THETA.cos(), THETA.sin(), 0.0) * R + Vec3::unit_z() * UP;
    let wall = body
        .faces()
        .find(|(_, f)| {
            matches!(
                body.get_surface(f.surface),
                Ok(geom::Surface::Cylinder { .. })
            )
        })
        .map(|(k, _)| k)
        .expect("the wall");
    let he = body.proven_face(wall).half_edges()[0];
    let strut = body
        .mev_line(MevSite::Fan { he1: he, he2: he }, p, tol)
        .expect("a strut into the wall");
    let lone = strut.vertex;
    let ring = body
        .kemr(strut.he_plus, strut.he_minus)
        .expect("the strut killed into a ring")
        .ring;
    assert_eq!(
        body.get_loop(ring).expect("the ring").boundary,
        crate::entity::LoopBoundary::Empty { vertex: lone },
        "the wall holds a one-vertex ring at the seat"
    );
    let ties = Ties {
        vv: vec![(corner, lone), (lone, corner)],
        ..Ties::default()
    };
    let (planar, verdict) = read(&body, corner, &ties);
    assert_eq!(
        planar,
        TouchUnread::Curved(CurvedUnread::Unreadable),
        "the curved wall aborts the planar reading"
    );
    assert_eq!(
        verdict,
        TouchVerdict::Unread(TouchUnread::LoneLoop),
        "the tangent cones refuse the wall's lone vertex as a lone loop"
    );
}

/// The unit cube whose top face is carried on a degree-1 chart creased at
/// the knot `u = ½` and whose `y = 0` top edge is split there
/// ([`crate::sector_face::tests::split_at_half`]), and a parallelepiped
/// `u·a + v·b + w·c` cornered at the split vertex `(½, 0, 1)`, its shell
/// moved into the cube's solid and its corner on the vertex's point key.
fn crease_corner_and(edges: [Vec3<f64>; 3]) -> (Body<f64>, VertexKey) {
    let tol = Tol::witness();
    let chart =
        crate::sector_face::tests::planar_chart(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1, &[0.0, 0.5, 1.0]);
    let (mut body, _, mid) = crate::sector_face::tests::split_at_half(chart);
    let p = body.points[body.vertices[mid].point];
    let [mut a, mut b, c] = edges;
    if a.cross(b).dot(c) < 0.0 {
        std::mem::swap(&mut a, &mut b);
    }
    let part = mapped_cube::<f64>(move |u, v, w| p + a * u + b * v + c * w, tol);
    let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
    let keep = census_entity_solid(&body, EntityId::Vertex(mid)).unwrap();
    let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    let corner = body
        .vertices
        .keys()
        .find(|&v| !before.contains(&v) && (body.points[body.vertices[v].point] - p).norm() < 1e-12)
        .expect("the parallelepiped's corner on the split vertex");
    let (old, key) = (body.vertices[corner].point, body.vertices[mid].point);
    body.vertices[corner].point = key;
    body.points.remove(old);
    (body, corner)
}

/// **A solid touching itself at a spline crease corner is read**
/// (`work/onecopy/a-solid-touching-itself-at-a-spline-crease-corner-finishes-undetected.md`):
/// the top face's corner at the split vertex lies on the chart's crease,
/// and reads the normal on its sector's side
/// ([`geom_brep::chart_normal_beside`]) where it once refused and the
/// point went to second order, skipped. A parallelepiped reaching into
/// the cube from the vertex crosses it, through the whole census; one
/// turned up and away from it rests. Red where the crease corner leaves
/// the point unread.
#[test]
fn a_solid_touching_itself_at_a_spline_crease_corner_is_read() {
    let into = [
        Vec3::new(0.1, 0.3, -0.3),
        Vec3::new(-0.1, 0.3, -0.3),
        Vec3::new(0.0, 0.2, -0.5),
    ];
    let away = [
        Vec3::new(0.1, -0.3, 0.3),
        Vec3::new(-0.1, -0.3, 0.3),
        Vec3::new(0.0, -0.2, 0.5),
    ];
    for (edges, crosses) in [(into, true), (away, false)] {
        let (body, corner) = crease_corner_and(edges);
        let geo = snapshot(&body);
        let ties = Ties::default();
        let keys = touch_keys(&geo, &ties, &[corner]).expect("the corner's keys");
        let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
        let holds = gather(&body, &geo, &ties, s, &keys).expect("the faces at the corner");
        let verdict = self_link_verdict(&body, &geo, &holds, geo.vmap[&corner], band());
        let found: Vec<_> =
            census_and_certify(&body, &Default::default(), band(), Tol::witness(), None)
                .into_iter()
                .filter(|e| {
                    matches!(
                        e,
                        ValidationError::BoundaryCrossesItself { .. }
                            | ValidationError::BoundaryCrossesItselfUndecided { .. }
                    )
                })
                .collect();
        if crosses {
            assert_eq!(verdict, TouchVerdict::Crossing, "reaching in");
            assert!(
                matches!(&found[..], [ValidationError::BoundaryCrossesItself { .. }]),
                "reaching in: {found:?}"
            );
        } else {
            assert!(
                matches!(verdict, TouchVerdict::Rest(_)),
                "turned away: {verdict:?}"
            );
            assert!(found.is_empty(), "turned away: {found:?}");
        }
    }
}

/// **A bound is a circle's only on a circle** ([`super::on_circle`],
/// `link::Bound::circle`): the oblique rim, an ellipse, is none, nor is
/// a half-disc post's line; its bottom arc is one. Two ellipse arcs
/// agreeing at a point to second order part at third, so only a circle
/// may be kept by its bend (`link::second_order::one_circle`). Red where
/// every edge reads as a circle's, or none does.
#[test]
fn a_bound_is_a_circles_only_on_a_circle() {
    let (rim, _, _) = crate::test_support_fixtures::oblique_rim_wall_in::<f64>(0.4);
    for (e, _) in &rim.edges {
        assert!(!on_circle(&rim, e), "the oblique rim {e:?} is an ellipse");
    }
    let post = crate::tier3_tests::half_disc(R, H, (0.0, 0.0, 0.0), false, Tol::witness());
    let kinds: Vec<bool> = post.edges.keys().map(|e| on_circle(&post, e)).collect();
    assert!(
        kinds.contains(&true),
        "the post's arcs are circles': {kinds:?}"
    );
    assert!(
        kinds.contains(&false),
        "the post's lines are not: {kinds:?}"
    );
}

/// A whole ball of radius 1 about the origin: one sphere face, a lone
/// vertex at `pole` its one loop, no edge.
fn whole_ball(pole: Point3<f64>) -> (Body<f64>, FaceKey) {
    whole_face(
        pole,
        geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        },
    )
}

/// One face that is the whole of `carrier`, a lone vertex at `pole` its
/// one loop, no edge.
fn whole_face(pole: Point3<f64>, carrier: geom::Surface<f64>) -> (Body<f64>, FaceKey) {
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(pole, geom_brep::FaceSense::ALONG).unwrap();
    let carrier = body.add_surface(carrier);
    body.set_face_surface(
        seed.face,
        crate::euler::FaceSurface::Shared {
            key: carrier,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    (body, seed.face)
}

/// **A touch inside a face with no boundary edge reads its tangent
/// plane.** A whole sphere face whose one loop is a lone vertex at its
/// pole: its reach from the point from below is the ball's farthest
/// point from it, a point of the face (`cover::face_reach_below`), so the
/// half or whole plane has an arm and the face is read. Red where a face
/// with no edge gives no reach from below (`NoEdge`, read as
/// `Curved(Unreadable)`).
#[test]
fn a_touch_inside_a_face_with_no_edge_reads_its_tangent_plane() {
    let (body, face) = whole_ball(Point3::new(0.0, 0.0, 1.0));
    let geo = snapshot(&body);
    let p = Point3::new(1.0, 0.0, 0.0);
    assert!(
        tangent_sectors(&body, &geo, face, p, &[Held::Inside], band()).is_ok(),
        "a whole sphere face with no edge reads its tangent plane at {p:?}"
    );
}

/// **A whole ball's tangent plane is read over the face's reach at both
/// bounds**: from below the ball's farthest point from the touch (the
/// face is its whole carrier, so across the centre, `|p − c| + r = 2`,
/// wherever its lone vertex stands), from above the cover's far distance,
/// no nearer. Every direction of the plane carries both. Red where the
/// plane takes its reach from above alone or from below alone, or where
/// the reach from below stops at the lone vertex (`√2` here).
#[test]
fn a_whole_balls_tangent_plane_is_read_at_both_bounds_of_its_reach() {
    let (body, face) = whole_ball(Point3::new(0.0, 0.0, 1.0));
    let geo = snapshot(&body);
    let p = Point3::new(1.0, 0.0, 0.0);
    let pieces = tangent_sectors(&body, &geo, face, p, &[Held::Inside], band()).unwrap();
    let mut read = 0;
    for piece in &pieces {
        let crate::link::TangentPiece::Sector(s) = piece else {
            panic!("a whole plane holds sectors alone");
        };
        for &(a, b) in s.wedges() {
            for d in [a, b] {
                let geom_brep::LeverBounds::Between { below, above } = d.arm() else {
                    panic!("the reach at both bounds: {:?}", d.arm());
                };
                assert!(
                    (below.length() - 2.0).abs() < 1e-12,
                    "from below the antipode: {below:?}"
                );
                assert!(
                    above.length() >= below.length(),
                    "from above no nearer: {above:?}"
                );
                read += 1;
            }
        }
    }
    assert!(read > 0, "the plane's directions read");
}

/// **A whole torus's tangent plane is read over the face's reach at both
/// bounds**, as a whole ball's is: from below the torus's farthest point
/// from the touch (the face is its whole carrier, so the far side of the
/// tube across the axis, `√((ρ + R)² + h²) + r` for a touch at `ρ` from
/// the axis and `h` off the ring's plane), wherever its lone vertex
/// stands; from above the cover's far distance, no nearer. A ring torus
/// of radii `R = 2`, `r = 0.5` about `z`, its lone vertex on the top of
/// the tube at `(2, 0, 0.5)`; touched on the outer equator across from
/// it, where the far point is `5` and the vertex `√10.5`, and up the tube,
/// where it is `√18.25 + 0.5`. Red where the reach from below stops at
/// the lone vertex, or where the torus arm of `cover::carrier_far_point`
/// reads any other point.
#[test]
fn a_whole_torus_tangent_plane_is_read_at_its_far_side_across_the_axis() {
    let (body, face) = whole_face(
        Point3::new(2.0, 0.0, 0.5),
        geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
        },
    );
    let geo = snapshot(&body);
    let up = core::f64::consts::FRAC_PI_3;
    for (p, far) in [
        (Point3::new(0.0, 2.5, 0.0), 5.0),
        (
            Point3::new(2.0 + 0.5 * up.cos(), 0.0, 0.5 * up.sin()),
            18.25_f64.sqrt() + 0.5,
        ),
    ] {
        let pieces = tangent_sectors(&body, &geo, face, p, &[Held::Inside], band()).unwrap();
        let mut read = 0;
        for piece in &pieces {
            let crate::link::TangentPiece::Sector(s) = piece else {
                panic!("a whole plane holds sectors alone");
            };
            for &(a, b) in s.wedges() {
                for d in [a, b] {
                    let geom_brep::LeverBounds::Between { below, above } = d.arm() else {
                        panic!("the reach at both bounds: {:?}", d.arm());
                    };
                    assert!(
                        (below.length() - far).abs() < 1e-9,
                        "from below the far side across the axis, {far}, at {p:?}: {below:?}"
                    );
                    assert!(
                        above.length() >= below.length(),
                        "from above no nearer at {p:?}: {above:?}"
                    );
                    read += 1;
                }
            }
        }
        assert!(read > 0, "the plane's directions read at {p:?}");
    }
}

/// **A corner resting on a whole ball of its own solid is read as the
/// base read it**: off the ball a rest, into it or straddling its
/// tangent plane a crossing (the verdicts on `2417cd6b9a`). The ball is
/// one sphere face with no edge, a lone vertex at its south pole; the
/// corner stands at `(0.6, 0, 0.8)`, tied to the face.
#[test]
fn a_corner_on_a_whole_ball_reads_as_the_base_read_it() {
    let tol = Tol::witness();
    for (what, edges, rest) in [
        (
            "off",
            [[0.3, 0.1, -0.05], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]],
            true,
        ),
        (
            "into",
            [[-0.3, 0.1, 0.15], [-0.3, -0.1, 0.1], [-0.2, 0.05, 0.3]],
            false,
        ),
        (
            "straddling",
            [[-0.2, 0.2, 0.1], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]],
            false,
        ),
    ] {
        let (mut body, face) = whole_ball(Point3::new(0.0, 0.0, -1.0));
        let n = Vec3::new(0.6, 0.0, 0.8);
        let t = Vec3::unit_y();
        let w = n.cross(t);
        let p = Point3::origin() + n;
        let [mut a, mut b, e] = edges.map(|[x, y, z]| n * x + t * y + w * z);
        if a.cross(b).dot(e) < 0.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let part = mapped_cube::<f64>(move |u, v, q| p + a * u + b * v + e * q, tol);
        let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
        let keep = census_entity_solid(&body, EntityId::Vertex(*before.first().unwrap())).unwrap();
        let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
        for sh in body.solids.remove(gone).unwrap().shells {
            body.shells[sh].solid = keep;
            body.solids[keep].shells.push(sh);
        }
        body.solid_provenance.remove(gone);
        let corner = body
            .vertices
            .keys()
            .find(|&v| {
                !before.contains(&v) && (body.points[body.vertices[v].point] - p).norm() < 1e-9
            })
            .unwrap();
        let ties = Ties {
            vf: vec![(corner, face)],
            ..Ties::default()
        };
        let geo = snapshot(&body);
        let keys = touch_keys(&geo, &ties, &[corner]).expect("the corner's keys");
        let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
        let holds = gather(&body, &geo, &ties, s, &keys).expect("the faces at the corner");
        let got = self_link_verdict(&body, &geo, &holds, geo.vmap[&corner], band());
        if rest {
            assert!(matches!(got, TouchVerdict::Rest(_)), "{what}: {got:?}");
        } else {
            assert_eq!(got, TouchVerdict::Crossing, "{what}");
        }
    }
}

/// **A box edge lifted off a post's wall rests whatever the post's
/// height** (the short-edge class): a parallelepiped's corner tied at
/// the post's corner, one edge 0.3 long lifted `0.3·d` off the wall.
/// `2417cd6b9a` rests it from a lift of 1.7e-8 at every height; a drawn
/// direction levered at the wedge's shortest bound (the post's height)
/// refused it below `3e-9 / h`. Read over the wedge's far side along it,
/// the wall's 1.6 at every height, it rests from the base's lift.
#[test]
fn a_box_edge_off_a_wall_rests_whatever_the_posts_height() {
    let c = Point3::new(0.3, 0.2, 0.0);
    for h in [1.0, 1e-1, 1e-2, 1e-3, 1e-4] {
        for d in [1e-6, 1e-7] {
            let edges = [[d * 0.3, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
            let (body, corner, ties) = seat_r(R, h, c, Seat::Corner, edges);
            let (_, verdict) = read(&body, corner, &ties);
            assert!(
                matches!(verdict, TouchVerdict::Rest(_)),
                "h = {h:e}, lift {:e}: {verdict:?}",
                0.3 * d
            );
        }
    }
}

/// **A corner with a short edge beside a long one, a lift off a
/// neighbour, reads as `2417cd6b9a` read it** (the battery's corner 135,
/// its short edge scaled 1, 3 and 10 times, its long edge lifted 3e-8):
/// the base's verdicts, asserted.
#[test]
fn a_short_edge_beside_a_long_one_reads_as_the_base_read_it() {
    let c = Point3::new(0.3, 0.2, 0.0);
    for s in [1.0, 3.0, 10.0] {
        let e2 = [0.02261115 * s, -0.028405169999999997 * s, -0.01598697 * s];
        let edges = [
            [-0.3, 3.0e-8, 0.0],
            [-0.297972, -0.2743023, -0.23102699999999998],
            e2,
        ];
        let (body, corner, ties) = seat(c, Seat::Corner, edges);
        let (_, verdict) = read(&body, corner, &ties);
        assert!(
            matches!(verdict, TouchVerdict::Rest(_)),
            "short x{s}: {verdict:?}"
        );
    }
}

/// **A corner seated on the post's arc, one box edge 3 m long lifted
/// 3e-8 off the arc's tangent at its tip, refuses in band** (the
/// reviewers' battery, Arc #157, near the origin and a kilometre off).
/// The deciding reading is the arc's tangent, a direction of the
/// wall's half plane, against the plane through that box edge: at the
/// face's reach from the point, 1.503, it stands `9.6e-9` off, inside
/// the band `(1e-9, 1e-8)`, and the verdict is `InBand`. `2417cd6b9a`
/// read the half plane at its fan's rim, `1.01/cos(π/8)` past the
/// face's reach (1.643, 9% beyond the face), where it stands `1.05e-8`
/// off and decides `Crossing`. The half plane is read at its face's
/// reach; the class this refuses is with Ev.
#[test]
fn a_box_edge_lifted_off_an_arcs_tangent_refuses_in_band_at_the_faces_reach() {
    let (zero, escalate) = (band().zero(), band().escalate());
    if !(zero < 9.6e-9 && 9.6e-9 < escalate) {
        test_utils::vacuity::stood_down(
            "a band not holding 9.6e-9",
            "the deciding reading is decided at this band, so the face's reach is not what refuses",
        );
        return;
    }
    let edges = [
        [-0.2465499, 0.08876159999999997, -0.20494530000000002],
        [3.0000000000000004e-8, 3.0, 0.0],
        [
            -0.05900999999999999,
            -0.04193789999999998,
            0.15769950000000002,
        ],
    ];
    // Near the origin, and a kilometre off inside the session box
    // (`geom_core::tolerance::SESSION_BOX_EXTENT`, every coordinate within
    // 1e3 m): the battery's own placement, two kilometres down `y`, now
    // lies outside it and does not build.
    for far in [0.0, 1.0] {
        let c = Point3::new(0.3 + 600.0 * far, 0.2 - 700.0 * far, 400.0 * far);
        let (body, corner, ties) = seat(c, Seat::Arc, edges);
        let geo = snapshot(&body);
        let keys = touch_keys(&geo, &ties, &[corner]).expect("the corner's keys");
        let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
        let holds = gather(&body, &geo, &ties, s, &keys).expect("the faces at the corner");
        let verdict = self_link_verdict(&body, &geo, &holds, geo.vmap[&corner], band());
        assert_eq!(
            verdict,
            TouchVerdict::Unread(TouchUnread::InBand),
            "at {c:?}"
        );
    }
}

/// **A parallelepiped's corner at a thorn's tip, its edges some 3e5
/// apart in length, reads as `2417cd6b9a` read it** (the reviewers'
/// second battery, Thorn #231; [`thorn_and_corner`]): one edge about 30 m
/// long, two about 1e-4 m, the last of them lifted `7e-10` off the plane
/// of `y` and `z` through the tip. Its parity arcs
/// at the probes' extent read nothing; read out at the references' own
/// extent, as the point picture reads its references at their own reach
/// ([`crate::link`]'s `ArcReach::Out`), they read, and the corner rests.
/// The same at a ratio of 3e3, where the near reading already answers.
#[test]
fn a_corner_in_a_thorn_with_edges_3e5_apart_rests_as_the_base_read_it() {
    let c = Point3::new(0.3, 0.2, 0.0);
    let short = Vec3::new(2.44715e-5, 7.05144e-5, 3.5884300000000005e-5);
    let lifted = Vec3::new(-0.0001, 0.0, 7e-10);
    for long in [
        Vec3::new(-1e-5, -22.94289, 18.5775),
        Vec3::new(-1e-5, -22.94289, 18.5775) * 0.01,
    ] {
        let (body, corner, ties) = thorn_and_corner(c, [short, long, lifted]);
        let (_, verdict) = read(&body, corner, &ties);
        assert!(
            matches!(verdict, TouchVerdict::Rest(_)),
            "|long| {:e}: {verdict:?}",
            long.norm()
        );
    }
}

/// **A box edge off a whole ball rests wherever the ball's lone vertex
/// stands** (row D-R1 of the second reading): a whole sphere face whose
/// one loop is a lone vertex `gap` radians from the touch, a
/// parallelepiped's corner on the ball with one 0.3 m edge lifted `3e-7`
/// at its tip. `2417cd6b9a` rests it at every gap. Read from the lone
/// vertex, the tangent plane's reach from below fell with the gap and
/// refused the body below `escalate / gap`; read from the carrier, the
/// ball's farthest point, it rests at every gap.
#[test]
fn a_box_edge_off_a_whole_ball_rests_wherever_its_lone_vertex_stands() {
    let tol = Tol::witness();
    for gap in [1.0f64, 1e-2, 1e-4] {
        let d = 1e-6;
        let n = Vec3::new(0.6, 0.0, 0.8);
        let t = Vec3::unit_y();
        let w = n.cross(t);
        let (mut body, face) = whole_ball(Point3::origin() + n * gap.cos() + w * gap.sin());
        let p = Point3::origin() + n;
        let edges = [[d * 0.3, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
        let [mut a, mut b, e] = edges.map(|[x, y, z]| n * x + t * y + w * z);
        if a.cross(b).dot(e) < 0.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let part = mapped_cube::<f64>(move |u, v, q| p + a * u + b * v + e * q, tol);
        let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
        let keep = census_entity_solid(&body, EntityId::Vertex(*before.first().unwrap())).unwrap();
        let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
        for sh in body.solids.remove(gone).unwrap().shells {
            body.shells[sh].solid = keep;
            body.solids[keep].shells.push(sh);
        }
        body.solid_provenance.remove(gone);
        let corner = body
            .vertices
            .keys()
            .find(|&v| {
                !before.contains(&v) && (body.points[body.vertices[v].point] - p).norm() < 1e-9
            })
            .unwrap();
        let ties = Ties {
            vf: vec![(corner, face)],
            ..Ties::default()
        };
        let geo = snapshot(&body);
        let keys = touch_keys(&geo, &ties, &[corner]).unwrap();
        let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
        let holds = gather(&body, &geo, &ties, s, &keys).expect("the faces at the corner");
        let got = self_link_verdict(&body, &geo, &holds, geo.vmap[&corner], band());
        assert!(matches!(got, TouchVerdict::Rest(_)), "gap {gap:e}: {got:?}");
    }
}
