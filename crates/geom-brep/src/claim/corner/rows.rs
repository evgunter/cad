//! The corner reading's rows: corners by hand, and a search against the
//! edges' order round the point where they first stand clear.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

use super::super::edge::rows::{Edge, ZERO, arc, band, edge, ellipse, line, parabola};
use super::{Bound, Holds, corner_holds};
use crate::claim::edge::{EdgeSideRefusal, FaceAt};

/// The plane every edge here lies in.
fn plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

fn face(surface: &Surface<f64>, up: f64) -> FaceAt<'_, f64> {
    FaceAt {
        surface,
        normal: Vec3::unit_z() * up,
    }
}

fn read(edge: &Edge, first: &Edge, second: &Edge) -> Result<Holds, EdgeSideRefusal> {
    corner_holds(edge, [first, second], face(&plane(), 1.0), band())
}

/// An edge is inside a corner or inside the rest of the turn, never both,
/// and about the opposite normal the other way round.
fn holds(edge: &Edge, first: &Edge, second: &Edge) -> Holds {
    let there = read(edge, first, second).unwrap();
    let rest = read(edge, second, first).unwrap();
    let below = corner_holds(edge, [second, first], face(&plane(), -1.0), band()).unwrap();
    assert_eq!(below, turned(there), "about the opposite normal");
    let expected = match turned(there) {
        Holds::In => Holds::Out,
        Holds::Out => Holds::In,
        other => other,
    };
    assert_eq!(rest, expected, "in the rest of the turn");
    there
}

/// The same reading with the two bounds exchanged.
fn turned(holds: Holds) -> Holds {
    match holds {
        Holds::Along(Bound::First) => Holds::Along(Bound::Second),
        Holds::Along(Bound::Second) => Holds::Along(Bound::First),
        other => other,
    }
}

/// Far directions order as directions, at a half turn's corner and at one
/// over it, with the edge opposite a bound.
#[test]
fn far_edges_are_ordered_by_their_directions() {
    let at = |degrees: f64| line(degrees.to_radians(), 1.0);
    for (edge, first, second, inside) in [
        (90.0, 0.0, 180.0, true),
        (270.0, 0.0, 180.0, false),
        (180.0, 0.0, 270.0, true),
        (270.0, 90.0, 180.0, false),
        (10.0, 0.0, 180.0, true),
        (-10.0, 0.0, 180.0, false),
        (190.0, 0.0, 180.0, false),
        (190.0, 0.0, 200.0, true),
        (45.0, 0.0, 90.0, true),
        (45.0, 90.0, 0.0, false),
        (20.0, 0.0, 40.0, true),
        (50.0, 0.0, 40.0, false),
        (180.0, 0.0, 40.0, false),
        (180.0, 40.0, 0.0, true),
    ] {
        let expected = if inside { Holds::In } else { Holds::Out };
        assert_eq!(
            holds(&at(edge), &at(first), &at(second)),
            expected,
            "{edge} in {first}..{second}"
        );
    }
}

/// **The pinch**: arcs of radius 2 and 1 a millionth of a radian apart
/// bound a corner between them that holds an arc of radius 4/3 leaving
/// along either, and not a line or a tighter arc; and the corner's
/// complement holds what lies across the point.
#[test]
fn a_corner_between_two_arcs_holds_what_runs_between_them() {
    for tilt in [0.0, 1e-6, -1e-6] {
        let (low, high) = (arc(0.0, 1.0, 1.0), arc(tilt, 0.5, 1.0));
        for (edge, inside) in [
            (arc(tilt / 2.0, 0.75, 1.0), true),
            (line(0.0, 1.0), false),
            (arc(0.0, 1.5, 0.5), false),
            (line(3.0, 1.0), false),
        ] {
            let expected = if inside { Holds::In } else { Holds::Out };
            assert_eq!(holds(&edge, &low, &high), expected, "tilt {tilt}: {edge:?}");
        }
    }
}

/// **An edge that leaves its face over a bound is over that bound**, not
/// along it and to neither side of it.
#[test]
fn an_edge_over_a_bound_is_not_along_it() {
    let up = Vec3::unit_z();
    let standing = edge(
        geom::Curve3::circle(
            Point3::origin() + up,
            -Vec3::unit_y(),
            geom_core::Size::fixture(1.0),
            -up,
        ),
        0.5,
    );
    let (under, other) = (line(0.0, 1.0), line(1.5, 1.0));
    let first = read(&standing, &under, &other);
    assert_eq!(first.unwrap(), Holds::Over(Bound::First));
    let second = read(&standing, &other, &under);
    assert_eq!(second.unwrap(), Holds::Over(Bound::Second));
}

/// An edge that runs together with a bound is along it, and a corner
/// whose bounds run together holds nothing apart from them.
#[test]
fn an_edge_along_a_bound_is_neither_in_nor_out() {
    let (bound, other) = (arc(0.0, 1.0, 1.0), line(2.0, 1.0));
    let along = arc(1e-10, 1.0, 0.5);
    assert_eq!(holds(&along, &bound, &other), Holds::Along(Bound::First));
    assert_eq!(holds(&along, &other, &bound), Holds::Along(Bound::Second));
    assert_eq!(holds(&other, &bound, &along), Holds::OneBound);
    assert_eq!(holds(&arc(0.0, 2.0, 0.5), &bound, &along), Holds::OneBound);
}

/// An edge in band of a bound is refused, whatever else the corner holds.
#[test]
fn an_edge_in_band_of_a_bound_is_refused() {
    let (bound, other) = (line(0.0, 1.0), line(1.5, 1.0));
    let near = line(3.0 * ZERO, 1.0);
    for (first, second) in [(&bound, &other), (&other, &bound)] {
        assert!(matches!(
            read(&near, first, second),
            Err(EdgeSideRefusal::InBand(_))
        ));
        assert!(matches!(
            read(&other, &near, first),
            Err(EdgeSideRefusal::InBand(_)) | Ok(Holds::Along(_))
        ));
    }
}

/// The point of `edge` at `share` of its length.
fn point(edge: &Edge, share: f64) -> Vec3<f64> {
    let (t0, t1) = edge.params;
    edge.carrier.eval(t0 + (t1 - t0) * share) - geom_core::Point3::origin()
}

/// **The order read is the order the edges stand in**: three edges, close
/// by their tangents or not, against their points' order round the common
/// one at the least distance where every two stand twenty times the zero
/// apart. Where two of them have crossed on the way there the search
/// answers nothing, since each pair is read on its own part.
#[test]
fn the_order_read_is_the_edges_order() {
    let mut run = fuzz::start("the_order_read_is_the_edges_order");
    let (mut answered, mut near) = (0, 0);
    for case in 0..fuzz::scaled(60) {
        let base = run.range(-3.0, 3.0);
        let mut one = |k: usize| {
            let spread = 10.0_f64.powf(run.range(-7.0, 0.5));
            let tilt = base + spread * run.range(-1.0, 1.0);
            let bend = run.range(0.2, 2.0);
            match (run.below(4), k) {
                (0, _) => line(tilt, 1.0),
                (1, _) => ellipse(tilt, (1.0, 1.0 + bend), 0.7),
                (2, _) => parabola(tilt, bend, 1.0),
                _ => arc(tilt, bend, 0.6),
            }
        };
        let [edge, first, second] = [one(0), one(1), one(2)];
        let angles = |r: f64| {
            // The point of each at distance r, by bisection: every edge
            // here runs away from the origin over its span.
            [&first, &edge, &second].map(|e| {
                let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
                for _ in 0..60 {
                    let mid = f64::midpoint(lo, hi);
                    if point(e, mid).norm() < r {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let p = point(e, lo);
                p.y.atan2(p.x)
            })
        };
        let gaps = |r: f64| {
            let [a, d, b] = angles(r);
            [d - a, b - d, a - b].map(|x| {
                (x + 7.0 * std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI
            })
        };
        let radii = (0..=120).map(|k| 0.5 * 10.0_f64.powf(f64::from(k) / 20.0 - 6.0));
        let mut signs = [None; 3];
        let mut order = None;
        'out: for r in radii {
            let g = gaps(r);
            for (sign, x) in signs.iter_mut().zip(g) {
                if x.abs() * r > 2.0 * ZERO {
                    if sign.is_some_and(|s: f64| s != x.signum()) {
                        break 'out;
                    }
                    *sign = Some(x.signum());
                }
            }
            if g.iter().all(|x| x.abs() * r > 20.0 * ZERO) {
                let ccw = |x: f64| x.rem_euclid(std::f64::consts::TAU);
                order = Some(ccw(g[0]) < ccw(-g[2]));
                break;
            }
        }
        let (Some(inside), Ok(got)) = (order, read(&edge, &first, &second)) else {
            continue;
        };
        let expected = if inside { Holds::In } else { Holds::Out };
        assert_eq!(
            got,
            expected,
            "case {case}: {edge:?}\n in {first:?}\n to {second:?}\n{}",
            fuzz::replay()
        );
        answered += 1;
        if gaps(1e-3).iter().any(|x| x.abs() < 1e-2) {
            near += 1;
        }
    }
    assert!(answered * 2 > fuzz::scaled(60), "{answered} answered");
    assert!(near > 0, "no near case answered");
}
