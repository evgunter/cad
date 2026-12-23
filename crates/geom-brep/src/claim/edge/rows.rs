//! The reading's rows: poses by hand, each pair of kinds, and a search
//! against the edges sampled densely.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::Curve3;
use geom_core::{Band, NonzeroSign, Point3, Size, Vec3};
use test_utils::fuzz;

use super::{EdgeRun, EdgeSide, EdgeSideRefusal, Unread, edge_side};
use crate::curve_pair::SpanEnd;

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

fn read(first: &Edge, second: &Edge) -> Result<EdgeSide<f64>, EdgeSideRefusal> {
    edge_side(first, second, Vec3::unit_z(), band())
}

/// The side the first edge reads on, and the second the other: `Some(true)`
/// left, `None` for together or apart.
fn side(first: &Edge, second: &Edge, name: &str) -> Option<bool> {
    let one = |a, b| match read(a, b) {
        Ok(EdgeSide::Clear(clear)) => Some(clear.side() == NonzeroSign::Positive),
        Ok(EdgeSide::Together(_) | EdgeSide::Apart) => None,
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

/// **A walk that spends its budget refuses**: two arcs of one radius,
/// tilted so little that they need two tenths of a metre to part.
#[test]
fn a_spent_budget_refuses() {
    let answer = read(&arc(5e-8, 1.0, 0.9), &arc(0.0, 1.0, 0.9));
    assert!(answer.is_err(), "{answer:?}");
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
        matches!(on_it, Err(EdgeSideRefusal::Unread(Unread::Unsettled))),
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
        let read = match edge_side(&a, &b, Vec3::unit_z(), band) {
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
            EdgeSide::Together(_) => {
                let most = samples.iter().fold(0.0, |m: f64, d| m.max(d.abs()));
                assert!(most < 1.01 * zero, "{name}: {most:e} apart");
            }
            EdgeSide::Apart => {}
        }
    }
}

/// **An edge in no plane of the other's refuses**, where neither has a
/// wall.
#[test]
fn two_splines_in_no_common_plane_refuse() {
    let (a, mut b) = (parabola(0.0, 1.0, 0.9), parabola(0.1, 0.5, 0.9));
    b.carrier = match b.carrier {
        Curve3::Nurbs(net) => {
            let lifted = |p: &Point3<f64>| Point3::new(p.x, p.y, p.x * p.x);
            let control: Vec<_> = net.control().iter().map(lifted).collect();
            self::net(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], control).carrier
        }
        other => other,
    };
    let answer = read(&a, &b);
    assert!(
        matches!(answer, Err(EdgeSideRefusal::Unread(Unread::NoCommonPlane))),
        "{answer:?}"
    );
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
    use geom_core::{Interval, Real as _};
    let lift = |e: &Edge| EdgeRun {
        carrier: e
            .carrier
            .fixture_at(geom_core::lift::Stated(Interval::from_f64)),
        params: (
            Interval::from_f64(e.params.0),
            Interval::from_f64(e.params.1),
        ),
        from: e.from,
    };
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
        match edge_side(&lift(&a), &lift(&b), Vec3::unit_z(), band()) {
            Ok(EdgeSide::Clear(clear)) => {
                assert_eq!(clear.side() == NonzeroSign::Positive, left);
            }
            other => panic!("{other:?}"),
        }
    }
}

/// **On a curved face the wall reads the side**: a cylinder's rim and the
/// oblique cut through the cut's highest point, where the two are tangent
/// and share no plane, and through a point where they cross at 0.1.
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
        let (cut, rim) = (cut(theta), rim(theta, slant));
        for (a, b, below) in [(&cut, &rim, true), (&rim, &cut, false)] {
            match edge_side(a, b, n, band()) {
                Ok(EdgeSide::Clear(clear)) => {
                    assert_eq!(clear.side() == NonzeroSign::Negative, below, "{theta}");
                }
                other => panic!("{theta}: {other:?}"),
            }
        }
    }
}

/// **The known point is clear of the whole other edge**, not only of the
/// stretch beside it: an edge that turns back and passes through the point
/// refuses it.
#[test]
fn an_edge_that_comes_back_through_the_known_point_refuses() {
    let creased = |end: Point3<f64>| {
        let at = |x: f64| Point3::new(x, 0.0, 0.0);
        let middle = at(1.0) + (end - at(1.0)) * 0.5;
        let control = vec![at(0.0), at(0.5), at(1.0), middle, end];
        net(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], control)
    };
    let short = parabola(0.3, 0.1, 0.2);
    let away = creased(Point3::new(1.0, -1.0, 0.0));
    let Ok(EdgeSide::Clear(clear)) = read(&short, &away) else {
        panic!("an edge that goes on down");
    };
    let known = clear.known().point().point();
    let corner = Point3::new(1.0, 0.0, 0.0);
    let back = creased(corner + (known - corner) * 1.1);
    let answer = read(&short, &back);
    assert!(answer.is_err(), "{answer:?}");
}
