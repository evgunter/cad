//! The reading's rows: poses by hand, each pair of kinds, and a search
//! against the edges sampled densely.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_core::{Band, NonzeroSign, Point3, Size, Vec3};
use test_utils::fuzz;

use super::{EdgeRun, EdgeSide, EdgeSideRefusal, FaceAt, Unread, edge_side};
use crate::curve_pair::SpanEnd;

mod along_a_conic;
mod any_seat;
mod in_one_plane;
mod on_faces;
mod stand_off;

pub(in crate::claim) const ZERO: f64 = 1e-9;

pub(in crate::claim) fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// Each edge below leaves the origin in the plane `z = 0` along the
/// direction `tilt` off the x axis, bending down with curvature `k` there.
pub(in crate::claim) type Edge = EdgeRun<f64>;

pub(in crate::claim) fn edge(carrier: Curve3<f64>, end: f64) -> Edge {
    EdgeRun {
        carrier,
        params: (0.0, end),
        from: SpanEnd::Start,
    }
}

pub(in crate::claim) fn line(tilt: f64, length: f64) -> Edge {
    let dir = geom_core::UnitVec3::squared(Vec3::new(tilt.cos(), tilt.sin(), 0.0));
    edge(Curve3::line(Point3::origin(), dir), length)
}

pub(in crate::claim) fn arc(tilt: f64, k: f64, length: f64) -> Edge {
    let r = 1.0 / k;
    let to_origin = Vec3::new(-tilt.sin(), tilt.cos(), 0.0);
    let axis = Vec3::new(0.0, 0.0, -1.0);
    let carrier = Curve3::circle(
        Point3::origin() - to_origin * r,
        axis,
        Size::fixture(r),
        to_origin,
    );
    edge(carrier, length * k)
}

/// The ellipse of semi-axes `along` the tangent and `down` it, whose
/// curvature at the origin is `down / along²`.
pub(in crate::claim) fn ellipse(tilt: f64, (along, down): (f64, f64), turn: f64) -> Edge {
    let up = Vec3::new(-tilt.sin(), tilt.cos(), 0.0);
    let frame = geom::Frame::new(Point3::origin() - up * down, Vec3::new(0.0, 0.0, -1.0), up);
    let conic = geom::Ellipse::new(frame, Size::fixture(down), Size::fixture(along));
    edge(Curve3::Ellipse(conic), turn)
}

/// The spline through a control net, one piece with no inner knot, turned
/// by `tilt` about the origin.
fn spline(tilt: f64, control: &[(f64, f64)]) -> Edge {
    let ends = |x: f64| std::iter::repeat_n(x, control.len());
    let (s, c) = tilt.sin_cos();
    let points = control
        .iter()
        .map(|&(x, y)| Point3::new(c * x - s * y, s * x + c * y, 0.0))
        .collect();
    net(ends(0.0).chain(ends(1.0)).collect(), points)
}

/// The polynomial spline on `knots` through `control`, over `[0, 1]`.
fn net(knots: Vec<f64>, control: Vec<Point3<f64>>) -> Edge {
    let degree = knots.len() - control.len() - 1;
    let knots = geom_core::spline::KnotVector::clamped(knots, degree).unwrap();
    let weights = vec![1.0; control.len()];
    let net = geom::NurbsCurve3::new(knots, control, weights).unwrap();
    edge(Curve3::Nurbs(Arc::new(net)), 1.0)
}

/// The parabola `y = −k·x²/2` over `length`, turned by `tilt`.
pub(in crate::claim) fn parabola(tilt: f64, k: f64, length: f64) -> Edge {
    let drop = -k * length * length / 2.0;
    spline(tilt, &[(0.0, 0.0), (length / 2.0, 0.0), (length, drop)])
}

/// [`parabola`] untilted, stored the other way: it leaves from its span's
/// stop.
fn parabola_backwards(k: f64, length: f64) -> Edge {
    let drop = -k * length * length / 2.0;
    let mut stored = spline(0.0, &[(length, drop), (length / 2.0, 0.0), (0.0, 0.0)]);
    stored.from = SpanEnd::Stop;
    stored
}

/// The plane through `at` with normal `n`.
fn plane(at: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
    let across = if n.x.abs() < 0.9 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    Surface::Plane {
        frame: geom::Frame::new(at, n, n.cross(across).normalize()),
    }
}

/// The unit cylinder about the z axis.
fn unit_cylinder() -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// The unit sphere about the origin.
fn unit_sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// [`edge_side`] on the face `surface`, whose normal at the point is `n`.
fn read_on(
    surface: &Surface<f64>,
    n: Vec3<f64>,
    first: &Edge,
    second: &Edge,
) -> Result<EdgeSide<f64>, EdgeSideRefusal> {
    edge_side(first, second, FaceAt { surface, normal: n }, band())
}

/// [`edge_side`] in the plane `z = 0`.
fn read(first: &Edge, second: &Edge) -> Result<EdgeSide<f64>, EdgeSideRefusal> {
    let up = Vec3::unit_z();
    read_on(&plane(Point3::origin(), up), up, first, second)
}

/// An edge at `Interval`.
fn lift(e: &Edge) -> EdgeRun<geom_core::Interval> {
    use geom_core::{Interval, Real as _};
    EdgeRun {
        carrier: e
            .carrier
            .fixture_at(geom_core::lift::Stated(Interval::from_f64)),
        params: (
            Interval::from_f64(e.params.0),
            Interval::from_f64(e.params.1),
        ),
        from: e.from,
    }
}

/// [`edge_side`] at `Interval`, in the plane through `at` square to `n`.
fn read_lifted(
    (at, n): (Point3<f64>, Vec3<f64>),
    first: &Edge,
    second: &Edge,
    band: Band,
) -> Result<EdgeSide<geom_core::Interval>, EdgeSideRefusal> {
    use geom_core::{Interval, Real as _};
    let surface = plane(at, n).fixture_at(geom_core::lift::Stated(Interval::from_f64));
    let face = FaceAt {
        surface: &surface,
        normal: n.map(Interval::from_f64),
    };
    edge_side(&lift(first), &lift(second), face, band)
}

/// The side the first edge reads on, and the second the other: `Some(true)`
/// left, `None` for together or apart.
fn side(first: &Edge, second: &Edge, name: &str) -> Option<bool> {
    let one = |a, b| match read(a, b) {
        Ok(EdgeSide::Clear(clear)) => Some(clear.side() == NonzeroSign::Positive),
        Ok(EdgeSide::Together(_) | EdgeSide::Apart | EdgeSide::Over(_) | EdgeSide::Level(_)) => {
            None
        }
        Err(why) => panic!("{name}: {why:?}"),
    };
    let (there, back) = (one(first, second), one(second, first));
    assert_eq!(there, back.map(|left| !left), "{name}: read either way");
    there
}

/// **Two edges tilted one way and bending the other lie on the side they
/// go to**, where the tilt never takes them off by the band: whatever the
/// pair of kinds, and not on the side of their tangents.
#[test]
fn a_tilt_under_the_band_is_not_the_side() {
    // The first bends half a unit of curvature less than the second, so it
    // ends above; its tangent starts below by the tilt.
    let tilt = -1e-6;
    let first: [(&str, Edge); 3] = [
        ("arc", arc(tilt, 0.5, 0.9)),
        ("ellipse", ellipse(tilt, (1.0, 0.5), 0.8)),
        ("spline", parabola(tilt, 0.5, 0.9)),
    ];
    let second: [(&str, Edge); 3] = [
        ("arc", arc(0.0, 1.0, 0.9)),
        ("ellipse", ellipse(0.0, (1.0, 1.0 + 1e-3), 0.8)),
        ("spline", parabola(0.0, 1.0, 0.9)),
    ];
    for (a, first) in &first {
        for (b, second) in &second {
            let name = format!("{a} off {b}");
            assert_eq!(side(first, second, &name), Some(true), "{name}");
        }
    }
    // Stored the other way round.
    let backwards = parabola_backwards(1.0, 0.9);
    assert_eq!(side(&first[0].1, &backwards, "backwards"), Some(true));
    // Against a straight edge.
    for (a, first) in &first {
        let name = format!("{a} off a line");
        assert_eq!(side(first, &line(0.0, 0.9), &name), Some(false), "{name}");
    }
}

/// Two edges, the first tilted by an angle.
type Tilted = fn(f64) -> [Edge; 2];

/// **A stretch in the band on the tilt's side refuses**, and one past it
/// is the side: `peak` metres off before the edges come back together.
#[test]
fn a_tilt_past_the_band_is_the_side_and_one_in_it_refuses() {
    let pairs: [(&str, Tilted); 4] = [
        ("arcs", |t| [arc(t, 0.5, 0.9), arc(0.0, 1.0, 0.9)]),
        ("ellipses", |t| {
            [ellipse(t, (1.0, 0.5), 0.8), ellipse(0.0, (2.0, 4.0), 0.8)]
        }),
        ("splines", |t| {
            [parabola(t, 0.5, 0.9), parabola(0.0, 1.0, 0.9)]
        }),
        ("ellipse and spline", |t| {
            [ellipse(t, (1.0, 0.5), 0.8), parabola(0.0, 1.0, 0.9)]
        }),
    ];
    for (name, pair) in pairs {
        {
            let [a, b] = pair(-(2.5e-9_f64.sqrt()));
            for (a, b) in [(&a, &b), (&b, &a)] {
                let answer = read(a, b);
                assert!(answer.is_err(), "{name}, 2.5e-9 off first: {answer:?}");
            }
        }
        let [a, b] = pair(-(1e-7_f64.sqrt()));
        assert_eq!(side(&a, &b, name), Some(false), "{name}, 1e-7 off first");
    }
}

/// **Together is every point of the whole common part**: two edges never
/// `0.4e-9` apart are one, and two that part only near their far end are
/// not.
#[test]
fn together_is_the_whole_common_part() {
    let together = |a: &Edge, b: &Edge| matches!(read(a, b), Ok(EdgeSide::Together(_)));
    let twist = 0.4e-9;
    let pairs = [
        ("arcs", arc(twist, 1.0, 0.9), arc(0.0, 1.0, 0.9)),
        ("lines", line(twist, 0.9), line(0.0, 0.9)),
        (
            "ellipses",
            ellipse(twist, (1.0, 0.5), 0.8),
            ellipse(0.0, (1.0, 0.5), 0.8),
        ),
        (
            "one spline",
            parabola(0.0, 1.0, 0.9),
            parabola(0.0, 1.0, 0.9),
        ),
        // A parabola and its degree-raised cubic.
        ("splines", parabola(0.0, 1.0, 0.004), {
            let drop = -0.004f64.powi(2) / 2.0;
            let third = 0.004 / 3.0;
            let net = [
                (0.0, 0.0),
                (third, 0.0),
                (2.0 * third, drop / 3.0),
                (0.004, drop),
            ];
            spline(0.0, &net)
        }),
    ];
    for (name, a, b) in &pairs {
        assert!(together(a, b), "{name}: {:?}", read(a, b));
        assert!(together(b, a), "{name}, the other way: {:?}", read(b, a));
    }
    // The shorter's whole run, not the longer's: a short arc and a long
    // one parting past its end.
    let (short, long) = (arc(5e-8, 1.0, 0.01), arc(0.0, 1.0, 0.9));
    assert!(together(&short, &long), "{:?}", read(&short, &long));
    let (full, long) = (arc(5e-7, 1.0, 0.9), arc(0.0, 1.0, 0.9));
    assert_eq!(side(&full, &long, "arcs 5e-7 off"), Some(true));
}

/// **The common part ends where the first of the two edges ends**, though
/// the edge read is the one that runs on: two statements of one parabola,
/// the one a few nanometres the longer going faster at its
/// start than at its end, so that it is the shorter by its chords.
#[test]
fn two_edges_run_together_no_further_than_the_first_to_end() {
    let end = |length: f64| -500.0 * length * length;
    let (length, over) = (1e-3, 3e-9);
    let short = parabola(0.0, 1e3, length);
    let long = {
        let x = length + over;
        let control = [(0.0, 0.0), (x / 2.0, 0.0), (x, end(x))]
            .map(|(x, y)| Point3::new(x, y, 0.0))
            .to_vec();
        let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
        // One geometry whatever `w`: weights 1, w, w² turn the parameter.
        let w: f64 = 2.0;
        let weights = vec![1.0, w, w * w];
        let net = geom::NurbsCurve3::new(knots, control, weights).unwrap();
        edge(Curve3::Nurbs(Arc::new(net)), 1.0)
    };
    assert!(long.length() < short.length(), "the chords");
    let last = Point3::new(length, end(length), 0.0);
    for (a, b) in [(&short, &long), (&long, &short)] {
        let Ok(EdgeSide::Together(together)) = read(a, b) else {
            panic!("{:?}", read(a, b));
        };
        let known = together.part().known();
        let far = known.last().unwrap().point();
        assert!((far - last).norm() < ZERO, "{:e}", (far - last).norm());
    }
}

/// **A distance that has to be Zero counts what stands off the plane**: a
/// parabola and its degree-raised cubic, the cubic's end `0.9ε` off it in
/// the plane and as far along the normal, and two straight edges that part
/// along the normal alone.
#[test]
fn edges_apart_along_the_normal_too_are_not_together() {
    let (length, third) = (0.004, 0.004 / 3.0);
    let drop = -length * length / 2.0;
    let raised = |across: f64, up: f64| {
        let control = [
            (0.0, 0.0, 0.0),
            (third, 0.0, 0.0),
            (2.0 * third, drop / 3.0, 0.0),
            (length, drop + across, up),
        ]
        .map(|(x, y, z)| Point3::new(x, y, z))
        .to_vec();
        net(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], control)
    };
    let along = parabola(0.0, 1.0, length);
    let off = 0.9 * ZERO;
    for (across, up) in [(off, 0.0), (0.0, off)] {
        let answer = read(&raised(across, up), &along);
        assert!(matches!(answer, Ok(EdgeSide::Together(_))), "{answer:?}");
    }
    let both = raised(off, off);
    for (a, b) in [(&both, &along), (&along, &both)] {
        let answer = read(a, b);
        assert!(
            matches!(answer, Err(EdgeSideRefusal::InBand(_))),
            "{answer:?}"
        );
    }
    // Two straight edges over one line of the plane, `1.9ε` apart at the end.
    let rising = |up: f64| {
        let dir = geom_core::UnitVec3::squared(Vec3::new(1.0, 0.0, up));
        edge(Curve3::line(Point3::origin(), dir), 1.0)
    };
    let answer = read(&rising(0.95 * ZERO), &rising(-0.95 * ZERO));
    assert!(
        matches!(answer, Err(EdgeSideRefusal::InBand(_))),
        "{answer:?}"
    );
}

/// **So does one off a side's other way**: an edge that rises `0.9ε` off a
/// straight one and then falls away below it, its far end along the normal
/// too.
#[test]
fn a_side_counts_what_stands_off_the_plane_the_other_way() {
    let length = 0.01;
    let straight = spline(0.0, &[(0.0, 0.0), (length / 2.0, 0.0), (length, 0.0)]);
    // `a·x − x²/2`, whose top is `a²/2`.
    let a = (2.0 * 0.9 * ZERO).sqrt();
    let humped = |up: f64| {
        let end = a * length - length * length / 2.0;
        let control = [
            (0.0, 0.0, 0.0),
            (length / 2.0, a * length / 2.0, 0.0),
            (length, end, up),
        ]
        .map(|(x, y, z)| Point3::new(x, y, z))
        .to_vec();
        net(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], control)
    };
    let flat = side(&humped(0.0), &straight, "in the plane");
    assert_eq!(flat, Some(false));
    let lifted = read(&humped(0.9 * ZERO), &straight);
    assert!(
        matches!(lifted, Err(EdgeSideRefusal::InBand(_))),
        "{lifted:?}"
    );
}

/// **A walk that spends its budget refuses, and says so**: two ellipses
/// tilted so little that they need two tenths of a metre to part.
#[test]
fn a_spent_budget_refuses() {
    let bent = |tilt| ellipse(tilt, (1.0, 1.001), 0.9);
    let answer = read(&bent(5e-8), &bent(0.0));
    assert!(
        matches!(answer, Err(EdgeSideRefusal::Unread(Unread::Budget))),
        "{answer:?}"
    );
}

/// **A part that comes back within the zero at its end is not together**:
/// two arcs that stand `2.5e-9` apart and meet again where the shorter
/// ends.
#[test]
fn two_arcs_apart_in_between_are_not_together() {
    let (a, b) = (arc(-5e-5, 0.5, 2e-4), arc(0.0, 1.0, 0.9));
    for (a, b) in [(&a, &b), (&b, &a)] {
        let answer = read(a, b);
        assert!(
            matches!(answer, Err(EdgeSideRefusal::InBand(_))),
            "{answer:?}"
        );
    }
}

/// **An arc of half a turn tangent to a straight edge but for `±5ε`** has
/// one side, whichever way the last bits tilt it.
#[test]
fn a_half_turn_reads_one_side_whichever_way_it_is_tilted() {
    for tilt in [5.0 * ZERO, -5.0 * ZERO] {
        let turn = arc(tilt, 1.0, std::f64::consts::PI);
        assert_eq!(side(&turn, &line(0.0, 3.0), "half turn"), Some(false));
    }
}

/// **A flat ellipse and a circle `1e-8` per metre off its curvature**: the
/// circle, the tighter at the point, is outside the ellipse, which falls
/// away faster past the first few centimetres.
#[test]
fn a_circle_near_osculating_a_flat_ellipse_is_outside_it() {
    let circle = arc(0.0, 0.01 + 1e-8, 5.0);
    let flat = ellipse(0.0, (10.0, 1.0), 0.5);
    assert_eq!(side(&circle, &flat, "near osculating"), Some(true));
}

/// **Edges at a wide angle are apart**, a spline's bend bounded near the
/// point whatever it does later.
#[test]
fn a_wide_corner_is_apart() {
    let curl = spline(
        0.0,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.2, 0.2)],
    );
    for tilt in [1.2, 1.7, 3.0, -2.0] {
        for other in [
            line(tilt, 1.0),
            arc(tilt, 1.0, 1.0),
            parabola(tilt, 1.0, 1.0),
        ] {
            let answer = read(&curl, &other);
            assert!(matches!(answer, Ok(EdgeSide::Apart)), "{tilt}: {answer:?}");
        }
    }
}

/// **How short a wide corner's edge may be**: its end stands its length
/// off an edge square to it or past square, and that times the sine off a
/// sharper one. Past the band the two are apart, in it they refuse.
#[test]
fn a_wide_corner_of_a_short_edge_is_apart_where_its_end_is_past_the_band() {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_3};
    let past = band().escalate();
    for (tilt, off) in [(FRAC_PI_2, 1.0), (3.0, 1.0), (1.1 * FRAC_PI_3, 0.914)] {
        for other in [line(tilt, 1.0), arc(tilt, 1.0, 1.0)] {
            for (share, apart) in [(1.05, true), (0.95, false)] {
                let short = line(0.0, share * past / off);
                let answer = read(&short, &other);
                assert!(
                    match answer {
                        Ok(EdgeSide::Apart) => apart,
                        Err(EdgeSideRefusal::InBand(_)) => !apart,
                        _ => false,
                    },
                    "{tilt} at {share}: {answer:?}"
                );
            }
        }
    }
}

/// **Two halves of one small circle are apart** down to a radius three
/// quarters of the band's top: the end of a run half as long again as the
/// radius stands 1.36 radii off the other half.
#[test]
fn two_halves_of_a_small_circle_are_apart() {
    let read_at = |radius: f64| {
        let ahead = arc(0.0, 1.0 / radius, 3.0 * radius);
        let (start, end) = ahead.params;
        let behind = EdgeRun {
            params: (start - (end - start), start),
            from: SpanEnd::Stop,
            ..ahead.clone()
        };
        read(&ahead, &behind)
    };
    let past = band().escalate();
    assert!(matches!(read_at(0.75 * past), Ok(EdgeSide::Apart)));
    assert!(matches!(
        read_at(0.7 * past),
        Err(EdgeSideRefusal::InBand(_))
    ));
}

/// **A spline edge that curls back under a straight tangent**: at a clear
/// angle it reads the side it leaves on, and not where it ends.
#[test]
fn a_spline_at_a_clear_angle_reads_where_it_leaves() {
    let curl = spline(0.4, &[(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.0, -3.0)]);
    for other in [
        ("line", line(0.0, 2.0)),
        ("ellipse", ellipse(0.0, (4.0, 1.0), 0.8)),
        ("spline", parabola(0.0, 0.2, 2.0)),
    ] {
        assert_eq!(side(&curl, &other.1, other.0), Some(true), "{}", other.0);
    }
}

/// **A crease refuses only where the part holds it**: a spline that runs
/// on a parabola as far as a crease and turns off it there is not proved
/// past the crease, and one clear before its crease reads its side.
#[test]
fn a_crease_is_read_only_past_the_known_point() {
    let knots = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
    // The first piece is the first half of `parabola(0.0, k, 0.01)`.
    let creased = |k: f64| {
        let drop = -k * 0.005 * 0.005 / 2.0;
        let points = [
            (0.0, 0.0),
            (0.0025, 0.0),
            (0.005, drop),
            (0.0075, 0.005),
            (0.01, 0.01),
        ];
        net(
            knots.clone(),
            points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
        )
    };
    let along = parabola(0.0, 1.0, 0.01);
    let on_it = read(&creased(1.0), &along);
    assert!(
        matches!(on_it, Err(EdgeSideRefusal::Unread(Unread::Crease))),
        "on it to the crease: {on_it:?}"
    );
    assert_eq!(side(&creased(3.0), &along, "off it before"), Some(false));
}

/// The signed distance of the points of `a` from `b`, sampled `count`
/// times by `grade`, out to where the nearer far end stands: positive to
/// `b`'s left. `b`'s nearest point is looked for by Newton from the last.
fn sampled(a: &Edge, b: &Edge) -> Vec<f64> {
    let far = |e: &Edge| {
        (0..=400)
            .map(|k| (e.carrier.eval(e.params.1 * f64::from(k) / 400.0) - Point3::origin()).norm())
            .fold(0.0, f64::max)
    };
    let within = far(a).min(far(b));
    let mut foot = 0.0;
    let mut out = Vec::new();
    for k in 1..=1000 {
        // Graded towards the point.
        let t = a.params.1 * (f64::from(k) / 1000.0).powi(2);
        let q = a.carrier.eval(t);
        if (q - Point3::origin()).norm() > within {
            break;
        }
        for _ in 0..6 {
            let (r, d, dd) = (
                b.carrier.eval(foot) - q,
                b.carrier.deriv(foot),
                b.carrier.deriv2(foot),
            );
            let next: f64 = foot - r.dot(d) / (d.dot(d) + r.dot(dd));
            foot = next.clamp(0.0, b.params.1);
        }
        let left = Vec3::unit_z().cross(b.carrier.deriv(foot)).normalize();
        out.push((q - b.carrier.eval(foot)).dot(left));
    }
    out
}

/// **No side is read that the edges do not stand on**: over random pairs
/// of kinds, tilts, bends and lengths, at three bands, an answered side is
/// the sign of the first sample past the band, no sample before it past
/// the zero the other way, and an answered together has no sample past the
/// zero. A pair refuses only on a number in the band.
#[test]
fn a_side_read_is_the_side_the_edges_stand_on() {
    let mut fuzz = fuzz::start("a_side_read_is_the_side_the_edges_stand_on");
    for case in 0..fuzz::scaled(24) {
        let zero = [1e-6, 1e-9, 1e-12][case % 3];
        let mut one = || {
            let size = fuzz.log_uniform(zero, 0.3);
            let tilt = if fuzz.below(2) == 0 { size } else { -size };
            let k = fuzz.log_uniform(0.1, 5.0);
            let length = fuzz.log_uniform(1e-3, 1.0) / k.max(1.0);
            match fuzz.below(4) {
                0 => ellipse(tilt, (1.0, k), length),
                2 => {
                    let mut off = || length * fuzz.range(-1.0, 1.0);
                    let (third, end) = (off(), off());
                    let run = length / 3.0;
                    let net = [(0.0, 0.0), (run, 0.0), (2.0 * run, third), (length, end)];
                    spline(tilt, &net)
                }
                1 => parabola(tilt, k, length),
                _ => arc(tilt, k, length),
            }
        };
        let (a, b) = (one(), one());
        let name = format!(
            "{}, case {case} at {zero:e}: {a:?} against {b:?}",
            fuzz::replay()
        );
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let up = Vec3::unit_z();
        let surface = plane(Point3::origin(), up);
        let face = FaceAt {
            surface: &surface,
            normal: up,
        };
        let read = match edge_side(&a, &b, face, band) {
            Ok(read) => read,
            Err(EdgeSideRefusal::InBand(_)) => continue,
            Err(why) => panic!("{name}: {why:?}"),
        };
        let samples = sampled(&a, &b);
        let first = samples.iter().position(|d| d.abs() > 10.0 * zero);
        match read {
            EdgeSide::Clear(clear) => {
                let sign = if clear.side() == NonzeroSign::Positive {
                    1.0
                } else {
                    -1.0
                };
                let upto = first.unwrap_or(samples.len());
                let worst = samples[..upto].iter().map(|d| d * sign).fold(0.0, f64::min);
                assert!(worst > -1.01 * zero, "{name}: {worst:e} the other way");
                if let Some(at) = first {
                    assert!(samples[at] * sign > 0.0, "{name}: clear the other way");
                }
            }
            EdgeSide::Over(_) | EdgeSide::Level(_) => {
                panic!("{name}: over an edge of its own plane")
            }
            EdgeSide::Together(_) => {
                let most = samples.iter().fold(0.0, |m: f64, d| m.max(d.abs()));
                assert!(most < 1.01 * zero, "{name}: {most:e} apart");
            }
            EdgeSide::Apart => {}
        }
    }
}

/// **Two edges in no common plane are read along the face**, where neither
/// has a wall: the first bends down `y`, the second leaves up it and climbs
/// off the face.
#[test]
fn two_splines_in_no_common_plane_read_the_side_they_leave_on() {
    let (a, mut b) = (parabola(0.0, 1.0, 0.9), parabola(0.1, 0.5, 0.9));
    b.carrier = match b.carrier {
        Curve3::Nurbs(net) => {
            let lifted = |p: &Point3<f64>| Point3::new(p.x, p.y, p.x * p.x);
            let control: Vec<_> = net.control().iter().map(lifted).collect();
            self::net(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], control).carrier
        }
        other => other,
    };
    for (first, second, side) in [
        (&a, &b, NonzeroSign::Negative),
        (&b, &a, NonzeroSign::Positive),
    ] {
        let answer = read(first, second);
        assert!(
            matches!(&answer, Ok(EdgeSide::Clear(clear)) if clear.side() == side),
            "{answer:?}"
        );
    }
}

/// A cubic beside a helix of the unit cylinder, from `(1, 0, 0)` at the angle `slope` over its rim.
fn on_the_shaft(slope: f64, length: f64) -> Edge {
    let (turn, rise) = (length * slope.cos(), length * slope.sin());
    let (s, c) = turn.sin_cos();
    let start = Point3::new(1.0, 0.0, 0.0);
    let end = Point3::new(c, s, rise);
    let leaves = Vec3::new(0.0, turn, rise) / 3.0;
    let arrives = Vec3::new(-s * turn, c * turn, rise) / 3.0;
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    net(knots, vec![start, start + leaves, end - arrives, end])
}

/// **Two fitted curves of a turning face that leave at an angle read the
/// side they leave on**, in no common plane and with no wall: about their
/// common point they stand clear of each other before either turns off the
/// face's plane there. Seams of a rod crossing a cone's side are two.
#[test]
fn two_splines_of_a_shaft_at_an_angle_read_the_side_they_leave_on() {
    let (cylinder, n) = (unit_cylinder(), Vec3::unit_x());
    for (slope, length) in [(0.02, 0.5), (0.3, 0.1), (0.3, 1.0), (-0.9, 0.5), (0.9, 2.0)] {
        for turned in [0.0, 0.7] {
            let (first, second) = (
                on_the_shaft(turned + slope, length),
                on_the_shaft(turned, 0.4),
            );
            for (a, b, left) in [
                (&first, &second, slope > 0.0),
                (&second, &first, slope < 0.0),
            ] {
                let name = format!("{slope} over {length}, from {turned}");
                let Ok(EdgeSide::Clear(clear)) = read_on(&cylinder, n, a, b) else {
                    panic!("{name}: {:?}", read_on(&cylinder, n, a, b));
                };
                assert_eq!(clear.side() == NonzeroSign::Positive, left, "{name}");
            }
        }
    }
}

/// **Two great rims of touching shafts read as they stand on the wall**,
/// farther round than a wall's plane is read from where it is framed: they
/// part along the wall's normal, to neither side.
#[test]
fn two_rims_past_a_walls_reach_part_along_the_normal() {
    for r in [3.0, 300.0, 900.0] {
        let rim = |centre: f64, from| {
            let at = Point3::new(centre, 0.0, 0.0);
            let (up, out) = (Vec3::unit_z(), Vec3::unit_x());
            let mut half = edge(
                Curve3::circle(at, up, Size::fixture(r), out),
                std::f64::consts::PI,
            );
            half.from = from;
            half
        };
        let (near, far) = (rim(0.0, SpanEnd::Start), rim(2.0 * r, SpanEnd::Stop));
        let mut shaft = unit_cylinder();
        if let Surface::Cylinder { radius, .. } = &mut shaft {
            *radius = geom::Radius::fixture(r, geom_core::Tol::witness());
        }
        for (a, b) in [(&near, &far), (&far, &near)] {
            let got = read_on(&shaft, Vec3::unit_x(), a, b);
            assert!(matches!(got, Ok(EdgeSide::Over(_))), "{r}: {got:?}");
        }
    }
}

/// **An edge that comes back beside the point is not read by how it
/// leaves**: a side is one of the whole edge only where the rest of it stays
/// farther off than the foot. One comes back near the point down the wall's
/// normal, and one along the first edge, to its other side.
#[test]
fn an_edge_that_comes_back_beside_the_point_has_no_side_by_how_it_leaves() {
    let first = on_the_shaft(0.3, 1e-5);
    let start = Point3::new(1.0, 0.0, 0.0);
    let loops_by = |round: Vec3<f64>| {
        let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let out = start + Vec3::new(0.0, 1.0, 0.0);
        let end = start + Vec3::new(0.0, 0.0, 1e-9);
        net(knots, vec![start, out, start + round, end])
    };
    let read = |round| read_on(&unit_cylinder(), Vec3::unit_x(), &first, &loops_by(round));
    let away = read(Vec3::new(-1.0, 0.0, 1.0));
    assert!(matches!(away, Ok(EdgeSide::Clear(_))), "{away:?}");
    let back = read(Vec3::new(0.0, 0.4f64.cos(), 0.4f64.sin()));
    assert!(back.is_err(), "{back:?}");
}

/// **The claims a side holds**: the part runs from the point to the known
/// point, on the shorter edge, and the known point stands past the band
/// off the other.
#[test]
fn a_side_holds_its_part_and_its_known_point() {
    let (first, second) = (arc(-1e-6, 0.5, 0.9), arc(0.0, 1.0, 0.9));
    let Ok(EdgeSide::Clear(clear)) = read(&first, &second) else {
        panic!("a clear side");
    };
    assert_eq!(clear.part().side(), clear.known().side().unwrap());
    assert!(clear.known().floor() > 10.0 * ZERO);
    let known = clear.part().reach().known();
    let start = known.first().unwrap().point();
    assert!((start - Point3::origin()).norm() < 1e-15, "{start:?}");
    let end = known.last().unwrap().point();
    let gap = (end - clear.known().point().point()).norm();
    assert_eq!(gap.to_bits(), 0.0f64.to_bits(), "{end:?}");
}

/// The reading holds at `Interval`, with a verdict that is the `f64`
/// lane's or a refusal.
#[test]
fn the_interval_lane_reads_no_other_side() {
    let tilt = -1e-6;
    for (a, b, left) in [
        (arc(tilt, 0.5, 0.9), arc(0.0, 1.0, 0.9), true),
        (
            ellipse(tilt, (1.0, 0.5), 0.8),
            parabola(0.0, 1.0, 0.9),
            true,
        ),
        (parabola(tilt, 0.5, 0.9), line(0.0, 0.9), false),
    ] {
        match read_lifted((Point3::origin(), Vec3::unit_z()), &a, &b, band()) {
            Ok(EdgeSide::Clear(clear)) => {
                assert_eq!(clear.side() == NonzeroSign::Positive, left);
            }
            other => panic!("{other:?}"),
        }
    }
}

/// **On a curved face the wall reads the side**: a cylinder's rim and the
/// oblique cut through the cut's highest point, where the two are tangent
/// and share no plane, and through a point where they cross at 0.1. The
/// rim's circle is stored turning either way, so its wall, the plane it
/// lies in, is positive on its left or on its right.
#[test]
fn an_oblique_cut_of_a_cylinder_runs_under_the_rim_at_its_top() {
    let up = Vec3::unit_z();
    // The rim of the unit cylinder at the cut's height at `theta`.
    let rim = |theta: f64, slant: f64| {
        let (s, c) = theta.sin_cos();
        let centre = Point3::new(0.0, 0.0, slant * c);
        let carrier = Curve3::circle(centre, up, Size::fixture(1.0), Vec3::new(c, s, 0.0));
        edge(carrier, 1.0)
    };
    let rim_backwards = |theta: f64, slant: f64| {
        let (s, c) = theta.sin_cos();
        let centre = Point3::new(0.0, 0.0, slant * c);
        let carrier = Curve3::circle(centre, -up, Size::fixture(1.0), Vec3::new(c, s, 0.0));
        EdgeRun {
            carrier,
            params: (-1.0, 0.0),
            from: SpanEnd::Stop,
        }
    };
    let slant = 0.1f64;
    let cut = |theta: f64| {
        // z = slant·x: semi-axes √(1 + slant²) along the slope and 1 across.
        let along = Vec3::new(1.0, 0.0, slant).normalize();
        let normal = along.cross(Vec3::unit_y());
        let frame = geom::Frame::new(Point3::origin(), normal, along);
        let conic = geom::Ellipse::new(frame, Size::fixture(slant.hypot(1.0)), Size::fixture(1.0));
        EdgeRun {
            carrier: Curve3::Ellipse(conic),
            params: (theta, theta + 1.0),
            from: SpanEnd::Start,
        }
    };
    for theta in [0.0f64, 1.5] {
        let (s, c) = theta.sin_cos();
        // The outward normal of the wall: left of the rim is up.
        let n = Vec3::new(c, s, 0.0);
        let (cut, rims) = (cut(theta), [rim(theta, slant), rim_backwards(theta, slant)]);
        let both = rims
            .iter()
            .flat_map(|rim| [(&cut, rim, true), (rim, &cut, false)]);
        for (a, b, below) in both {
            match read_on(&unit_cylinder(), n, a, b) {
                Ok(EdgeSide::Clear(clear)) => {
                    assert_eq!(clear.side() == NonzeroSign::Negative, below, "{theta}");
                }
                other => panic!("{theta}: {other:?}"),
            }
        }
    }
}

/// **The side is the side of the whole other edge**: one that turns back
/// at a crease and comes up across the part. Far out, a point known short
/// of it reads the side; near the point none is past the band there, and
/// the reading refuses on the number where that lies in the band.
#[test]
fn an_edge_that_comes_back_across_the_part_is_read_short_of_it() {
    let back = |x: f64| {
        let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let mid = |a: Point3<f64>, b: Point3<f64>| a + (b - a) * 0.5;
        let [a, b, c, d] = [at(0.0, 0.0), at(1.0, 0.0), at(x, -1.0), at(x, 0.5)];
        let control = vec![a, mid(a, b), b, mid(b, c), c, mid(c, d), d];
        let (third, two) = (1.0 / 3.0, 2.0 / 3.0);
        let knots = vec![0.0, 0.0, 0.0, third, third, two, two, 1.0, 1.0, 1.0];
        net(knots, control)
    };
    // `5e-9` under the axis at 0.01, past the band at 0.01414.
    let part = parabola(0.0, 1e-4, 0.5);
    for x in [0.1, 0.024, 0.021, 0.018, 0.016] {
        let far = read(&part, &back(x));
        let Ok(EdgeSide::Clear(clear)) = &far else {
            panic!("read short of {x}: {far:?}");
        };
        assert_eq!(clear.side(), NonzeroSign::Negative);
        let known = clear.known().point().point();
        // The other branch is nearer than the axis past there.
        assert!(x - known.x > clear.known().floor(), "{x}: {known:?}");
    }
    let in_band = read(&part, &back(0.01));
    assert!(
        matches!(in_band, Err(EdgeSideRefusal::InBand(_))),
        "{in_band:?}"
    );
    let past = read(&part, &back(0.0144));
    assert!(
        matches!(past, Err(EdgeSideRefusal::Unread(Unread::ComesBack))),
        "{past:?}"
    );
}

/// **A bump of either edge between two readings is not stepped over**: the
/// one runs straight, and the other leaves along it, stands off it a
/// quarter of the way out, crosses it, and runs level the other way over
/// its whole far half. The middle and the end alone read that side. It is
/// a fifth of a millimetre in a metre, so nothing but its bend shows it. The edge
/// read is the shorter: the bump beside a long line, and the line beside a
/// long bump.
#[test]
fn a_bump_of_either_edge_is_not_stepped_over() {
    let straight = line(0.0, 2.0);
    for up in [1.0, -1.0] {
        let y = [0.0, 0.0, 2.0, 2.0, -1.5, -1.5, -1.5, -1.5, -1.5, -1.5, -1.5];
        let control: Vec<_> = y
            .iter()
            .enumerate()
            .map(|(k, y)| {
                // At even speed along: the bend is the bump's alone.
                let x = match k {
                    0 => 0.0,
                    10 => 1.0,
                    k => (2 * k - 1) as f64 / 18.0,
                };
                Point3::new(x, up * 1e-4 * y, 0.0)
            })
            .collect();
        let mut knots = vec![0.0; 3];
        knots.extend((1..9).map(|k| f64::from(k) / 9.0));
        knots.extend([1.0; 3]);
        let bump = net(knots, control);
        assert_eq!(side(&bump, &straight, "a bump"), Some(up > 0.0), "{up}");
        let short = line(0.0, 0.95);
        assert_eq!(side(&short, &bump, "a longer bump"), Some(up < 0.0), "{up}");
    }
}

/// **How far an edge leaves a plane through its start** is no less than any
/// point of it stands off, and a conic's is no wider for standing far from
/// the origin.
#[test]
fn an_edges_height_off_a_plane_holds_every_point_of_it() {
    let mut fuzz = fuzz::start("an_edges_height_off_a_plane_holds_every_point_of_it");
    for case in 0..fuzz::scaled(200) {
        let mut unit = || {
            let mut x = || fuzz.range(-1.0, 1.0);
            geom_core::UnitVec3::squared(Vec3::new(x(), x(), x())).get()
        };
        let (n, out) = (unit(), unit());
        let ahead = out.cross(unit()).normalize();
        let at = Point3::origin() + unit() * 100.0;
        let r = fuzz.log_uniform(0.1, 10.0);
        let turn = fuzz.log_uniform(1e-4, 6.0);
        let carrier = Curve3::circle(at + out * r, (-out).cross(ahead), Size::fixture(r), -out);
        let leaves = edge(carrier, turn);
        let most = super::off_plane(&leaves, n, at).unwrap();
        let farthest = (0..=400)
            .map(|k| leaves.carrier.eval(turn * f64::from(k) / 400.0))
            .map(|p| (p - at).dot(n).abs())
            .fold(0.0, f64::max);
        assert!(
            farthest <= most + 1e-12,
            "case {case}: {farthest:e} past {most:e}"
        );
    }
    // A flat circle 100 m out, its plane known to a rounding: a millimetre
    // of it is read to stand off that plane by no more than a femtometre.
    let f = <geom_core::Interval as geom_core::Real>::from_f64;
    let v = |x: f64, y: f64, z: f64| Vec3::new(f(x), f(y), f(z));
    let blur = geom_core::Interval::from_bounds(-1e-15, 1e-15);
    let at = Point3::new(f(100.0), f(100.0), f(100.0));
    let carrier = Curve3::circle(
        at + v(0.0, 1.0, 0.0),
        v(0.0, 0.0, 1.0),
        Size::fixture(f(1.0)),
        v(0.0, -1.0, 0.0),
    );
    let flat = EdgeRun {
        carrier,
        params: (f(0.0), f(1e-3)),
        from: SpanEnd::Start,
    };
    let n = Vec3::new(blur, blur, f(1.0));
    let most = super::off_plane(&flat, n, at).unwrap();
    assert!(!geom_core::structure_ascends(f(1e-14), most), "{most:?}");
    assert!(geom_core::structure_ascends(most, f(1e-14)), "{most:?}");
}

/// **A tight rim square to a line is apart from it by its radius**: no point
/// of the circle's first half is farther off, and the reading shows all but a
/// hundredth of that, whole circle or quarter, so a rim a little over the
/// band's top answers and one under it does not.
#[test]
fn a_tight_rim_square_to_a_line_is_apart_by_its_radius() {
    let line = line(0.0, 1.0);
    for turn in [std::f64::consts::FRAC_PI_2, std::f64::consts::TAU] {
        let read = |radius: f64| {
            let rim = arc(std::f64::consts::FRAC_PI_2, 1.0 / radius, turn * radius);
            super::apart(&[rim, line.clone()], band())
        };
        assert!(matches!(read(10.2 * ZERO), Ok(EdgeSide::Apart)), "{turn}");
        assert!(read(9.9 * ZERO).is_err(), "{turn}");
    }
}

/// **A short edge square to a whole rim is apart from it by its own length**:
/// the rim's first chord is nothing, and the edge is not halved with it.
#[test]
fn a_short_edge_square_to_a_whole_rim_is_apart_by_its_length() {
    let rim = arc(std::f64::consts::FRAC_PI_2, 1.0, std::f64::consts::TAU);
    let read = |length: f64| super::apart(&[line(0.0, length), rim.clone()], band());
    for zeros in [10.2, 18.3, 1e3] {
        assert!(matches!(read(zeros * ZERO), Ok(EdgeSide::Apart)), "{zeros}");
    }
    assert!(read(9.9 * ZERO).is_err());
}
