//! The corner reading's rows: corners by hand. The search against the edges'
//! own order is `tests/corners_from_any_seat.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point3, Vec3};

use super::super::edge::rows::{Edge, ZERO, arc, band, edge, line};
use super::{Bound, Holds, corner_holds, keeps_outside};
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
    for (edge, first, second) in [
        (&near, &bound, &other),
        (&near, &other, &bound),
        (&other, &near, &bound),
        (&other, &bound, &near),
    ] {
        let read = read(edge, first, second);
        assert!(matches!(read, Err(EdgeSideRefusal::InBand(_))), "{read:?}");
    }
}

/// **An edge keeps outside a corner as far as it is shown to.** The corner
/// is a quarter turn of straight bounds. An edge inside it, along a bound of
/// it or leaving outside to bend round over it does not; one opposite does,
/// straight or bent, and so does the one that bends over as far as it has
/// not come near.
#[test]
fn an_edge_keeps_outside_a_corner_until_it_may_come_over_it() {
    let at = |degrees: f64| line(degrees.to_radians(), 1.0);
    let (first, second) = (at(0.0), at(90.0));
    let keeps = |edge: &Edge, share: f64| {
        let to = edge.params.0 + (edge.params.1 - edge.params.0) * share;
        keeps_outside(edge, to, [&first, &second], face(&plane(), 1.0), band())
    };
    for inside in [at(45.0), at(0.0), at(90.0)] {
        assert!(!keeps(&inside, 0.1));
    }
    for outside in [at(225.0), at(180.0), at(270.0), arc(4.0, 1.0, 0.5)] {
        assert!(keeps(&outside, 0.8));
    }
    // A tenth of a radian outside the second bound, bending toward it by its
    // length: over it at a fifth of a metre.
    let bends_over = arc(core::f64::consts::FRAC_PI_2 + 0.1, 1.0, 0.5);
    assert_eq!(read(&bends_over, &first, &second).unwrap(), Holds::Out);
    assert!(keeps(&bends_over, 0.1));
    assert!(!keeps(&bends_over, 0.6));
    // No bound of the corner reaches past its own end.
    let short = line(0.0, 0.1);
    let away = at(225.0);
    let to = away.params.1;
    assert!(!keeps_outside(
        &away,
        to,
        [&short, &second],
        face(&plane(), 1.0),
        band()
    ));
}
