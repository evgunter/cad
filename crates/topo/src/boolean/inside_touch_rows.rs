//! **A covered edge with an end on the carrier and a touch strictly
//! inside it**, against each kind of surface the covered arms read a
//! touch on ([`super::touch_inside`]): a line and a circle on a torus, a
//! circle on a cone, and an ellipse on a sphere.
//!
//! The edge is on a face tangent to the target along a circle that it
//! meets twice. Its start is on the circle at the first meeting, and the
//! second is inside it. No boolean's glue door hands the arm these poses
//! (it refuses each, or leaves the pair unglued since the edge crosses
//! the circle), so the rows write the cover it would have certified and
//! run the arm alone. The cylinder's poses run through the booleans
//! (`sweep/tests/a_covered_curve_touching_twice.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{ContactAcc, CurvedEvent, curved_face_arm};
use crate::boolean::{BooleanError, CoverSide, GluedPairs, Operand, tagged};
use crate::construction::FaceSurface;
use crate::rim_wedge::{Locus, Rim};
use crate::test_support_fixtures::{
    CylFrame, CylKey, cone_cap, cyl_wall_sheet, cyl_wall_sheet_tilted, prism_z, sphere_cap,
};
use crate::{Body, EdgeKey, FaceKey};
use core::f64::consts::{FRAC_PI_4, FRAC_PI_6, PI};
use geom_brep::curve_face::{
    CrossRefusal, CrossWhy, Crossings, Meeting, MeetingKind, OnSpan, Place, Pose, PoseRefusal,
    Undecided,
};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Affine3, Band, Point3, Sign, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn point(body: &Body<f64>, v: crate::VertexKey) -> Point3<f64> {
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

/// The circle of radius `r` about `z` at height `h`.
fn about_z(r: f64, h: f64) -> geom::Circle<f64> {
    let geom::Curve3::Circle(circle) = geom::Curve3::circle(
        Point3::new(0.0, 0.0, h),
        Vec3::unit_z(),
        geom_core::Size::fixture(r),
        Vec3::unit_x(),
    ) else {
        panic!("a circle");
    };
    circle
}

/// `parent` of the first operand covered against `face` of the second on
/// its `side`, the tangent circle `locus` kept where one is given.
fn glued(
    (parent, face): (FaceKey, FaceKey),
    side: Sign,
    locus: Option<geom::Circle<f64>>,
) -> GluedPairs<f64> {
    let mut declared = GluedPairs::<f64>::default();
    declared.one_sided.insert(
        (tagged(Operand::A, parent), tagged(Operand::B, face)),
        CoverSide::Off(side),
    );
    if let Some(circle) = locus {
        declared
            .verified
            .loci
            .insert((parent, face), Locus::Rim(Rim::of_circle(&circle)));
    }
    declared
}

/// What the arm answers of `edge` against `face`, `parent` covered
/// against it on its `side`, the tangent circle `locus` kept where one is
/// given.
fn arm(
    (x, parent, edge): (&Body<f64>, FaceKey, EdgeKey),
    (y, face): (&Body<f64>, FaceKey),
    side: Sign,
    locus: Option<geom::Circle<f64>>,
) -> Result<CurvedEvent<f64>, BooleanError> {
    let (u, v) = crate::query::edge_ends(x, edge);
    curved_face_arm(
        x,
        &mut y.clone(),
        Operand::A,
        x.proven_edge(edge),
        u,
        v,
        face,
        point(x, u),
        point(x, v),
        &glued((parent, face), side, locus),
        &mut ContactAcc::default(),
        band(),
        Tol::witness(),
    )
}

/// The arm splits the edge at `want`, a touch in the face.
fn splits_at(what: &str, got: &Result<CurvedEvent<f64>, BooleanError>, want: Point3<f64>) {
    let Ok(CurvedEvent::Pierce { p, at, .. }) = got else {
        panic!("{what}: the touch inside the edge is an event: {got:?}");
    };
    assert!(
        (*p - want).norm() < 1e-9 && *at == super::FaceContainment::In,
        "{what}: the touch is at {want:?}, in the face: {got:?}"
    );
}

/// The torus `R = 2`, `r = 0.5` about `z`, its patch over the azimuth
/// `us` holding the top circle.
fn torus(us: (f64, f64)) -> (Body<f64>, FaceKey) {
    let (mut body, face) = crate::boxes::tests::torus_wall(
        Point3::origin(),
        Vec3::unit_z(),
        Vec3::unit_x(),
        2.0,
        0.5,
        us,
        (0.5, 2.6),
    );
    if body.pcurves.is_empty() {
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    }
    (body, face)
}

/// A prism standing on the plane `z = z0`, its bottom edge along
/// `y = 1.2` from `x = from` to `to`; its bottom face and that edge.
fn plate(z0: f64, (from, to): (f64, f64)) -> (Body<f64>, FaceKey, EdgeKey) {
    let prism = prism_z::<f64>(
        &[(from, 1.2), (to, 1.2), (to, -3.0), (from, -3.0)],
        z0,
        z0 + 1.0,
        Tol::witness(),
    );
    let ends = [Point3::new(from, 1.2, z0), Point3::new(to, 1.2, z0)];
    let bottom = prism.bottom_face;
    let edge = prism
        .body
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let (u, v) = crate::query::edge_ends(&prism.body, k);
            let at = [point(&prism.body, u), point(&prism.body, v)];
            [at, [at[1], at[0]]]
                .iter()
                .any(|at| (at[0] - ends[0]).norm() < 1e-12 && (at[1] - ends[1]).norm() < 1e-12)
        })
        .unwrap();
    (prism.body, bottom, edge)
}

/// **A line in a torus's tangent plane touches it at each meeting with
/// the tangent circle**: from `(1.6, 1.2)`, on the circle of radius 2,
/// past `(−1.6, 1.2)`. The arm splits the line at the second touch, the
/// plane at the torus or half a zero band off it.
///
/// Mutant: the ends placed with nothing asked of the inside, red.
#[test]
fn a_line_touches_a_torus_inside_itself() {
    let (y, face) = torus((-0.5, 3.6));
    let locus = about_z(2.0, 0.5);
    for gap in [0.0, 0.5 * band().zero()] {
        let (x, parent, edge) = plate(0.5 + gap, (1.6, -3.0));
        let got = arm((&x, parent, edge), (&y, face), Sign::Positive, Some(locus));
        let want = Point3::new(-1.6, 1.2, 0.5 + gap);
        splits_at(&format!("the plane {gap:e} off"), &got, want);
    }
}

/// **An end beside a touch does not stand for the other touch.** The same
/// line with its start, its end, or both moved off the tangent circle by
/// up to `0.3·√ε`, inside the band's strip about it: the end is on the
/// carrier by the band, and the touch beside it lies on the edge or just
/// off it. The edge, split at each event the arm answers and read again,
/// is split at every touch it holds inside itself and nowhere else.
///
/// Mutants: a stretch's one meeting taken for its end's, red at a start
/// moved inward; the inside not asked of a line with both ends on the
/// carrier, or with its first or its last there, red.
#[test]
fn an_end_beside_a_touch_hides_no_other() {
    let (y, face) = torus((-0.5, 3.6));
    let strip = band().zero().sqrt();
    for k in [0.0, 0.1, 0.3, -0.1, -0.3] {
        let near = 1.6 - k * strip;
        for (from, to) in [(near, -3.0), (3.0, -near), (near, -near)] {
            let what = format!("k = {k}, x from {from} to {to}");
            let (mut x, parent, edge) = plate(0.5, (from, to));
            let mut unread = vec![edge];
            let mut splits = Vec::new();
            while let Some(edge) = unread.pop() {
                let of = (&x, parent, edge);
                match arm(of, (&y, face), Sign::Positive, Some(about_z(2.0, 0.5))) {
                    Ok(CurvedEvent::Pierce { t, p, .. }) => {
                        splits.push(p.x);
                        let at = x.split_edge(edge, t, Tol::witness()).unwrap().vertex;
                        let ends = |&k: &EdgeKey| crate::query::edge_ends(&x, k);
                        unread.extend(
                            x.edges()
                                .map(|(k, _)| k)
                                .filter(|k| ends(k).0 == at || ends(k).1 == at),
                        );
                    }
                    Ok(_) => {}
                    Err(e) => panic!("{what}: {e:?}"),
                }
            }
            splits.sort_by(f64::total_cmp);
            let want: Vec<f64> = [-1.6, 1.6]
                .into_iter()
                .filter(|x| x + 1e-9 < from && x - 1e-9 > to)
                .collect();
            assert!(
                splits.len() == want.len()
                    && splits.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-7),
                "{what}: split at {splits:?}, touches inside {want:?}"
            );
        }
    }
}

/// **A touch nothing places refuses, and one off the face is none.** The
/// same line with no tangent circle kept: the crossing reading sees the
/// line come within the band of the torus and cannot say where, so the
/// arm refuses typed. With the circle kept, on a patch of the torus that
/// stops short of the second touch, the line reads by its ends.
///
/// Mutant: a stretch nothing accounts for passed over, red.
#[test]
fn a_touch_nothing_places_refuses_and_one_off_the_face_is_none() {
    let (x, parent, edge) = plate(0.5, (1.6, -3.0));
    let (y, face) = torus((-0.5, 3.6));
    let got = arm((&x, parent, edge), (&y, face), Sign::Positive, None);
    assert!(
        matches!(got, Err(BooleanError::CurvedPierceUnsupported { .. })),
        "the second touch is not placed: {got:?}"
    );
    let (y, face) = torus((-0.5, 1.5));
    let locus = Some(about_z(2.0, 0.5));
    let got = arm((&x, parent, edge), (&y, face), Sign::Positive, locus);
    assert!(
        matches!(got, Ok(CurvedEvent::Recorded)),
        "the start is the line's one touch on this patch: {got:?}"
    );
}

/// The rotation about the origin taking the plane of `p` and `q` to the
/// plane of `p1` and `q1`, `p` along `p1`.
fn turn(p: Vec3<f64>, q: Vec3<f64>, p1: Vec3<f64>, q1: Vec3<f64>) -> Affine3<f64> {
    let frame = |p: Vec3<f64>, q: Vec3<f64>| {
        let e = p * (1.0 / p.norm());
        let n = p.cross(q);
        let n = n * (1.0 / n.norm());
        [e, n.cross(e), n]
    };
    let (from, to) = (frame(p, q), frame(p1, q1));
    let image =
        |v: Vec3<f64>| (0..3).fold(Vec3::new(0.0, 0.0, 0.0), |s, i| s + to[i] * v.dot(from[i]));
    Affine3::from_parts(
        geom_core::Mat3::from_cols(
            image(Vec3::unit_x()),
            image(Vec3::unit_y()),
            image(Vec3::unit_z()),
        ),
        Vec3::new(0.0, 0.0, 0.0),
    )
}

/// The flat's height in the ball [`moved_ball`] moves.
const FLAT: f64 = 0.3;

/// The point of that flat's rim at angle `a`, off the ball's centre.
fn rim(a: f64) -> Vec3<f64> {
    let rho = (1.0 - FLAT * FLAT).sqrt();
    Vec3::new(rho * a.cos(), rho * a.sin(), FLAT)
}

/// The angle that rim turns through between two points of it `chord`
/// apart.
fn apart(chord: f64) -> f64 {
    2.0 * (chord / (2.0 * (1.0 - FLAT * FLAT).sqrt())).asin()
}

/// The unit ball of [`sphere_cap`] below its flat at height [`FLAT`],
/// rotated and then moved by `by`: the body, its cap, its flat, and the
/// rim's edge from angle 0, whose start is at `start`.
fn moved_ball(
    rotation: Affine3<f64>,
    by: Vec3<f64>,
    start: Point3<f64>,
) -> (Body<f64>, [FaceKey; 2], EdgeKey) {
    let tol = Tol::witness();
    let (mut ball, cap) = sphere_cap(FLAT, tol);
    let flat = ball.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
    for map in [rotation, Affine3::translation(by)] {
        ball = crate::transform::transform_rigid(&ball, &geom_core::test_support::rigid(&map, tol))
            .unwrap();
    }
    let edge = ball
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let (u, _) = crate::query::edge_ends(&ball, k);
            (point(&ball, u) - start).norm() < 1e-9
        })
        .expect("the rim's edge from its start");
    (ball, [cap, flat], edge)
}

/// A unit sphere resting in a cone of half angle `π/6` from the origin,
/// and an edge of a circle on it that runs through two points of the
/// circle they are tangent along, a quarter turn apart.
struct BallInCone {
    ball: Body<f64>,
    cap: FaceKey,
    /// The edge, from the first point (or `off` radians beside it) past
    /// the second.
    edge: EdgeKey,
    first: Point3<f64>,
    second: Point3<f64>,
    locus: geom::Circle<f64>,
}

/// [`BallInCone`], the sphere turned by `off` about its second point.
fn ball_in_cone(off: f64) -> BallInCone {
    let origin = Point3::origin();
    // The sphere's centre is `1/sin` up the cone's axis, and the circle
    // they are tangent along `sin` below it.
    let (sin, r) = (FRAC_PI_6.sin(), FRAC_PI_6.cos());
    let centre = Vec3::new(0.0, 0.0, 1.0 / sin);
    let (t0, t1) = (Vec3::new(r, 0.0, -sin), Vec3::new(0.0, r, -sin));
    let rotation = Affine3::rotation_about_axis(origin, t1, off)
        * turn(rim(0.0), rim(apart((t1 - t0).norm())), t0, t1);
    let start = rotation.transform_point(origin + rim(0.0)) + centre;
    let (ball, [cap, _], edge) = moved_ball(rotation, centre, start);
    BallInCone {
        ball,
        cap,
        edge,
        first: origin + centre + t0,
        second: origin + centre + t1,
        locus: about_z(r, 1.0 / sin - sin),
    }
}

/// **A circle on a sphere touches a cone at each meeting with the tangent
/// circle.** The arm splits the edge of [`ball_in_cone`] at its second
/// touch, and with the sphere turned by `0.3·√ε` either way, which leaves
/// the first touch beside the edge's start, at one of the two.
///
/// Mutant: the ends placed with nothing asked of the inside, red.
#[test]
fn a_circle_touches_a_cone_inside_itself() {
    let (y, face) = cone_cap(FRAC_PI_6, 3.0, Tol::witness());
    let off = 0.3 * band().zero().sqrt();
    for off in [0.0, off, -off] {
        let x = ball_in_cone(off);
        let of = (&x.ball, x.cap, x.edge);
        let got = arm(of, (&y, face), Sign::Negative, Some(x.locus));
        let near = |p: Point3<f64>, want: Point3<f64>, within| (p - want).norm() < within;
        assert!(
            matches!(
                got,
                Ok(CurvedEvent::Pierce { p, at: super::FaceContainment::In, .. })
                    if near(p, x.second, 1e-9) || near(p, x.first, 4.0 * off.abs())
            ),
            "turned by {off:e}: a touch inside the edge is an event: {got:?}"
        );
    }
}

/// **A circle in a torus's tangent plane refuses.** It touches the torus
/// at each meeting with the tangent circle, as a line there does, but the
/// crossing reading has no pose for it and answers with the whole edge.
/// That tells no stretch from another, so the meetings are not known to
/// be every touch, and the arm refuses typed.
///
/// Mutants: the ends placed with nothing asked of the inside, red; a
/// stretch that is the whole of a conic edge taken for its end's, red.
#[test]
fn a_circle_in_a_tangent_plane_of_a_torus_refuses() {
    let origin = Point3::origin();
    let top = |a: f64| Vec3::new(2.0 * a.cos(), 2.0 * a.sin(), 0.5);
    let (t0, t1) = (top(0.0), top(FRAC_PI_4));
    let step = rim(apart((t1 - t0).norm())) - rim(0.0);
    let along = |v: Vec3<f64>| v.y.atan2(v.x);
    let spin = Affine3::rotation_about_axis(origin, Vec3::unit_z(), along(t1 - t0) - along(step));
    let start = spin.transform_point(origin + rim(0.0)) - origin;
    let (x, [_, flat], edge) = moved_ball(spin, t0 - start, origin + t0);
    let (y, face) = torus((-0.5, 3.6));
    let locus = about_z(2.0, 0.5);
    let got = arm((&x, flat, edge), (&y, face), Sign::Positive, Some(locus));
    assert!(
        matches!(got, Err(BooleanError::CurvedPierceUnsupported { .. })),
        "the circle's touches are not told apart: {got:?}"
    );
}

/// The unit cylinder about `z`, tangent to the unit sphere along its
/// equator, cut by a tilted plane that meets the equator at azimuth
/// `±0.6`: the cylinder's sheet, its wall, the ellipse's edge from the
/// first of those points past the second, and the second.
fn ellipse_on_the_equator() -> (Body<f64>, FaceKey, EdgeKey, Point3<f64>) {
    let tol = Tol::witness();
    let (tilt, half, at) = (0.4, 1.2_f64, 0.6_f64);
    let mut x = Body::<f64>::new();
    let (wall, _) = cyl_wall_sheet_tilted(
        &mut x,
        CylFrame::canonical(1.0),
        CylKey::OnSeed,
        (-half, half),
        (tilt * (half.cos() - at.cos()), 1.0),
        tilt,
        tol,
    );
    let ellipse = x
        .edges()
        .find(|(_, e)| {
            matches!(
                x.get_curve_geom(e.curve),
                Some(crate::null::CurveGeom::Certified(c))
                    if matches!(c.carrier(), geom::Curve3::Ellipse(..))
            )
        })
        .map(|(k, _)| k)
        .unwrap();
    // The ellipse's parameter is the azimuth from the window's middle,
    // plus `π`.
    let split = x.split_edge(ellipse, PI - at, tol).unwrap().vertex;
    let edge = x
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let (u, v) = crate::query::edge_ends(&x, k);
            u == split && point(&x, v).y > 0.0
        })
        .unwrap();
    assert!((point(&x, split) - Point3::new(at.cos(), -at.sin(), 0.0)).norm() < 1e-9);
    (x, wall, edge, Point3::new(at.cos(), at.sin(), 0.0))
}

/// **An ellipse touches a sphere at each meeting with the tangent
/// circle**: the arm splits the edge of [`ellipse_on_the_equator`] at its
/// second touch.
///
/// Mutant: the ends placed with nothing asked of the inside, red.
#[test]
fn an_ellipse_touches_a_sphere_inside_itself() {
    let (x, wall, edge, second) = ellipse_on_the_equator();
    let (y, face) = sphere_cap(0.6, Tol::witness());
    let equator = Some(about_z(1.0, 0.0));
    let got = arm((&x, wall, edge), (&y, face), Sign::Positive, equator);
    splits_at("the sphere", &got, second);
}

/// **A stretch off the face is no touch of it.** The same edge with no
/// tangent circle kept comes within the band of the sphere at both
/// points, and nothing places them. Against a cap of the sphere that
/// holds the equator the reading refuses typed; against one that ends
/// below it, both stretches are off the face and the ends are the whole
/// answer.
///
/// Mutants: a stretch nothing accounts for passed over, red; one refused
/// without asking the face, red.
#[test]
fn a_stretch_off_the_face_is_no_touch() {
    let (x, wall, edge, _) = ellipse_on_the_equator();
    let run = |z| {
        let (y, face) = sphere_cap(z, Tol::witness());
        let answer = crossing((&x, edge), (&y, face));
        inside((&x, wall, edge), (&y, face), Sign::Positive, None, &answer)
    };
    let held = run(0.6);
    assert!(
        matches!(held, Err(BooleanError::CurvedPierceUnsupported { .. })),
        "in the face, nothing places the touches: {held:?}"
    );
    let beyond = run(-0.3);
    assert!(
        matches!(beyond, Ok(None)),
        "the edge meets the sphere beyond the face: {beyond:?}"
    );
}

/// **A touch that its face's boundary does not place refuses.** The same
/// edge with its tangent circle kept, against a face on the sphere whose
/// one loop is a lone vertex, which no point is placed against.
///
/// Mutant: a landing nothing places taken for one off the face, red.
#[test]
fn a_touch_its_face_does_not_place_refuses() {
    let (x, wall, edge, _) = ellipse_on_the_equator();
    let mut y = Body::<f64>::new();
    let along = geom_brep::FaceSense::ALONG;
    let face = y.mvfs(Point3::new(1.0, 0.0, 0.0), along).unwrap().face;
    let key = y.add_surface(geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    });
    y.set_face_surface(face, FaceSurface::Shared { key, sense: along })
        .unwrap();
    let answer = crossing((&x, edge), (&y, face));
    let equator = Some(about_z(1.0, 0.0));
    let of = (&x, wall, edge);
    let got = inside(of, (&y, face), Sign::Positive, equator, &answer);
    assert!(
        matches!(got, Err(BooleanError::CurvedPierceUnsupported { .. })),
        "{got:?}"
    );
}

/// The crossing reading of `edge` against `face`.
fn crossing(
    (x, edge): (&Body<f64>, EdgeKey),
    (y, face): (&Body<f64>, FaceKey),
) -> super::CrossAnswer<f64> {
    let curve = super::certified(x.proven_edge(edge)).unwrap();
    let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
    geom_brep::curve_face::cross(&span, y.face_surface(face).unwrap(), band())
}

/// What [`super::touch_inside`] answers of an edge whose start is on the
/// carrier, given the crossing reading `answer`.
fn inside(
    (x, parent, edge): (&Body<f64>, FaceKey, EdgeKey),
    (y, face): (&Body<f64>, FaceKey),
    side: Sign,
    locus: Option<geom::Circle<f64>>,
    answer: &super::CrossAnswer<f64>,
) -> Result<Option<CurvedEvent<f64>>, BooleanError> {
    super::touch_inside(
        (x, Operand::A, edge),
        (y, face, y.face_surface(face).unwrap()),
        [true, false],
        answer,
        &glued((parent, face), side, locus),
        band(),
        || BooleanError::CurvedPierceUnsupported {
            operand: Operand::A,
            face,
            edge,
            band: band(),
            trim: None,
        },
    )
}

/// **An edge along the tangent circle has no touch but its ends**, and is
/// not known to be along it with the circle not kept: a hemisphere's rim
/// on the equator, in the cylinder tangent to the sphere there. The
/// crossing reading says that the edge lies on the cylinder.
///
/// Mutants: an edge along the curve refused, red; one the reading puts on
/// the carrier taken for touched at its ends alone, red.
#[test]
fn an_edge_along_the_tangent_circle_is_read_by_its_ends() {
    let tol = Tol::witness();
    let (x, cap) = sphere_cap(0.0, tol);
    let edge = x.edges().next().unwrap().0;
    let mut y = Body::<f64>::new();
    let wall = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (-1.2, 1.2),
        (-1.0, 1.0),
        tol,
    );
    let answer = crossing((&x, edge), (&y, wall));
    assert!(
        matches!(&answer, Ok(found) if matches!(found.pose, Pose::Lies(_))),
        "{answer:?}"
    );
    let run = |locus| inside((&x, cap, edge), (&y, wall), Sign::Negative, locus, &answer);
    let along = run(Some(about_z(1.0, 0.0)));
    assert!(matches!(along, Ok(None)), "along the circle: {along:?}");
    let unread = run(None);
    assert!(
        matches!(unread, Err(BooleanError::CurvedPierceUnsupported { .. })),
        "no circle kept: {unread:?}"
    );
}

/// **What the crossing reading says against the cover is not passed
/// over.** The edge of [`ellipse_on_the_equator`] with its tangent circle
/// kept, and the reading's answer replaced: a crossing inside the edge,
/// which the cover rules out, refuses; one at an end is the end's; a fault
/// is a fault.
///
/// Mutants: a crossing inside ignored, red; a fault ignored, red.
#[test]
fn a_reading_the_cover_rules_out_is_not_passed_over() {
    let (x, wall, edge, second) = ellipse_on_the_equator();
    let (y, face) = sphere_cap(0.6, Tol::witness());
    let run = |answer: &super::CrossAnswer<f64>| {
        let equator = Some(about_z(1.0, 0.0));
        inside(
            (&x, wall, edge),
            (&y, face),
            Sign::Positive,
            equator,
            answer,
        )
    };
    let crossing = |on_span| {
        let place = Place::Solved {
            t: 0.0,
            point: second,
        };
        Ok(Crossings {
            pose: Pose::Apart,
            meetings: vec![Meeting {
                place,
                on_span,
                kind: MeetingKind::Cross,
                chart: None,
            }],
        })
    };
    let within = run(&crossing(OnSpan::Inside));
    assert!(
        matches!(within, Err(BooleanError::CurvedPierceUnsupported { .. })),
        "a crossing inside the edge: {within:?}"
    );
    let at_end = run(&crossing(OnSpan::End(SpanEnd::Start)));
    assert!(
        matches!(at_end, Ok(Some(CurvedEvent::Pierce { p, .. })) if (p - second).norm() < 1e-9),
        "a crossing at an end: {at_end:?}"
    );
    let window = super::certified(x.proven_edge(edge)).unwrap().params();
    let fault = run(&Err(CrossRefusal {
        found: Vec::new(),
        windows: vec![Undecided {
            window,
            why: CrossWhy::Pose(PoseRefusal::Fault("the row's fault")),
        }],
        beside_ends: Vec::new(),
    }));
    assert!(
        matches!(
            fault,
            Err(BooleanError::ClassificationInvariant {
                what: "the row's fault"
            })
        ),
        "a reading's fault: {fault:?}"
    );
}

/// **A meeting reader's kernel fault is no unread meeting.** Every other
/// refusal of it leaves the meetings unread, for the crossing reading to
/// answer.
#[test]
fn a_meeting_readers_fault_goes_out_as_one() {
    use geom_brep::curve_pair::MeetFault;
    for fault in [
        MeetFault::Desync,
        MeetFault::Contradiction { readings: "two" },
    ] {
        let got = super::fault_or_unread(fault);
        assert!(
            matches!(got, Err(BooleanError::ClassificationInvariant { .. })),
            "{fault:?}: {got:?}"
        );
    }
    let unread = super::fault_or_unread(MeetFault::Unsupported { pose: "the row's" });
    assert!(unread.is_ok(), "{unread:?}");
}

/// Review probe: a torus line's start moved along it beside its touch.
#[test]
fn r2_a_line_starting_beside_its_touch() {
    let (y, face) = torus((-0.5, 3.6));
    let locus = Some(about_z(2.0, 0.5));
    let s = band().zero().sqrt();
    for k in [
        0.0, 0.001, 0.01, 0.1, 0.3, 0.5, 1.0, -0.001, -0.01, -0.1, -0.3, -0.5, -1.0,
    ] {
        for (from, to) in [
            (1.6 - k * s, -3.0),
            (3.0, -1.6 - k * s),
            (1.6 - k * s, -1.6),
            (1.6, -1.6 - k * s),
        ] {
            let (x, parent, edge) = plate(0.5, (from, to));
            let got = arm(
                (&x, parent, edge),
                (&y, face),
                Sign::Positive,
                locus.clone(),
            );
            println!(
                "k={k:e} x {from:?}..{to:?}: {}",
                format!("{got:?}").chars().take(100).collect::<String>()
            );
        }
    }
}

/// Review probe: the windows the crossing reading gives an ellipse in a
/// torus's tangent plane that comes near the tangent circle on two sides.
#[test]
fn r2_ellipse_windows() {
    let (y, face) = torus((-0.5, 3.6));
    let surface = y.face_surface(face).unwrap().clone();
    let e = band().zero();
    for (major, minor) in [(2.0, 1.0), (2.0, 1.99), (2.0, 1.9999)] {
        for shift in [0.0, 0.3 * e.sqrt(), 3.0 * e.sqrt(), 1e-2] {
            let ellipse = geom::Curve3::ellipse(
                Point3::new(shift, 0.0, 0.5),
                Vec3::unit_z(),
                geom_core::Size::fixture(major),
                geom_core::Size::fixture(minor),
                Vec3::unit_x(),
            )
            .unwrap();
            for span in [(0.0, 5.0), (-0.5, 4.0), (0.0, 1.0), (-1.0, 1.0)] {
                let span = geom_brep::curve_pair::Span::new(&ellipse, span);
                let got = geom_brep::curve_face::cross(&span, &surface, band());
                let w = match &got {
                    Ok(c) => format!("ok {:?} {}", c.pose, c.meetings.len()),
                    Err(r) => format!(
                        "windows {:?} found {}",
                        r.windows.iter().map(|w| w.window).collect::<Vec<_>>(),
                        r.found.len()
                    ),
                };
                println!(
                    "{major}x{minor} shift {shift:e} {:?}: {}",
                    span.params(),
                    w.chars().take(170).collect::<String>()
                );
            }
        }
    }
}

/// Review probe: a line in a cone's tangent plane from the other nappe,
/// past the apex, beside the generator on the face's own nappe.
#[test]
fn r2_line_past_the_apex() {
    let (y, face) = cone_cap(FRAC_PI_6, 3.0, Tol::witness());
    let surface = y.face_surface(face).unwrap().clone();
    let g = Vec3::new(FRAC_PI_6.sin(), 0.0, FRAC_PI_6.cos());
    let side = Vec3::unit_y();
    println!("{surface:?}");
    for slope in [1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
        for from in [-1.0, 0.2, 1.0] {
            let at = |h: f64| Point3::origin() + g * h + side * (slope * (h - from));
            let (p, q) = (at(from), at(2.0));
            let line = geom::Curve3::line(
                p,
                geom_core::UnitVec3::squared((q - p) * (1.0 / (q - p).norm())),
            );
            let len = (q - p).norm();
            let span = geom_brep::curve_pair::Span::new(&line, (0.0, len));
            let got = geom_brep::curve_face::cross(&span, &surface, band());
            let w = match &got {
                Ok(c) => format!(
                    "ok {:?} {:?}",
                    c.pose,
                    c.meetings
                        .iter()
                        .map(|m| (m.kind, m.on_span))
                        .collect::<Vec<_>>()
                ),
                Err(r) => format!(
                    "windows {:?} found {}",
                    r.windows.iter().map(|w| w.window).collect::<Vec<_>>(),
                    r.found.len()
                ),
            };
            println!(
                "slope {slope:e} from {from}: len {len} {}",
                w.chars().take(200).collect::<String>()
            );
        }
    }
}

/// Review probe: an ellipse in a torus's tangent plane, near the tangent
/// circle on two sides, that meets it on one and passes the other a few
/// `1e-6` off, over a stretch shorter than the edge (drawn at ε 1e-9).
#[test]
fn r2_ellipse_two_approaches() {
    use core::f64::consts::FRAC_PI_2;
    let tol = Tol::witness();
    let scale = (band().zero() / 1e-9).sqrt();
    let (big, sx, sy) = (1.2e-4 * scale, -5e-5 * scale, 1e-5 * scale);
    let tilt = ((1.0 + big / 2.0).powi(2) - 1.0).sqrt();
    let half: f64 = 2.65;
    let mut x = Body::<f64>::new();
    let (wall, _) = cyl_wall_sheet_tilted(
        &mut x,
        CylFrame::canonical(2.0),
        CylKey::OnSeed,
        (-half, half),
        (2.0 * tilt * half.cos(), 1.0),
        tilt,
        tol,
    );
    for map in [
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), tilt.atan()),
        Affine3::translation(Vec3::new(sx, sy, 0.5)),
    ] {
        x = crate::transform::transform_rigid(&x, &geom_core::test_support::rigid(&map, tol))
            .unwrap();
    }
    let ellipse = x
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            matches!(
                super::certified(x.proven_edge(k)).unwrap().carrier(),
                geom::Curve3::Ellipse(..)
            )
        })
        .unwrap();
    let at = x.split_edge(ellipse, PI - FRAC_PI_2, tol).unwrap().vertex;
    let mut edge = x
        .edges()
        .map(|(k, _)| k)
        .find(|&k| crate::query::edge_ends(&x, k).0 == at)
        .unwrap();
    let (y, face) = torus((-1.9, 3.1));
    for _ in 0..4 {
        let (u, v) = crate::query::edge_ends(&x, edge);
        println!("edge {:?} -> {:?}", point(&x, u), point(&x, v));
        let answer = crossing((&x, edge), (&y, face));
        println!(
            "  windows {:?} params {:?}",
            answer
                .as_ref()
                .err()
                .map(|r| r.windows.iter().map(|w| w.window).collect::<Vec<_>>()),
            super::certified(x.proven_edge(edge)).unwrap().params()
        );
        let curve = super::certified(x.proven_edge(edge)).unwrap().clone();
        let (t0, t1) = curve.params();
        let line: Vec<String> = (0..=20)
            .map(|i| {
                let q = curve.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 20.0);
                format!("{:.1e}", (q.x.hypot(q.y) - 2.0).powi(2))
            })
            .collect();
        println!("  height over the torus {line:?}");
        let got = arm(
            (&x, wall, edge),
            (&y, face),
            Sign::Positive,
            Some(about_z(2.0, 0.5)),
        );
        println!(
            "  arm {}",
            format!("{got:?}").chars().take(160).collect::<String>()
        );
        let Ok(CurvedEvent::Pierce { t, .. }) = got else {
            break;
        };
        let w = x.split_edge(edge, t, tol).unwrap().vertex;
        edge = x
            .edges()
            .map(|(k, _)| k)
            .find(|&k| crate::query::edge_ends(&x, k).0 == w)
            .unwrap();
    }
}
