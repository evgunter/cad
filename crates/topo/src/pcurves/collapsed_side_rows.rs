#![allow(clippy::unwrap_used)]

//! **A joint at a spline net's collapsed side** (DESIGN `[extensibility]`):
//! where the side is one stored point the channel along it is free and
//! the element is the identity, and where its two ends are one ulp
//! apart the side is regular: the joint's chart gap, a whole span along
//! it, is not shown closed, nor shown open by a side that short, and the
//! joint is undecided. Where the net closes the channel along the side, the
//! element is the face's turn about the point.

use super::decision::{Arrived, JointHalf, JointSides, TurnReach, WalkEdge};
use super::{
    ChartPeriods, DescribedChart, PinMiss, SingularMiss, decide_joint, decide_plain_joint,
};
use crate::joint::{Deck, JointElement};
use crate::test_support_closed_wall::poled::PoledWall;
use geom::{NurbsSurface, Surface};
use geom_brep::{FaceSense, Pcurve};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Decide, Point2, Point3, Vec3};
use std::sync::Arc;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// A triangle of a wall ([`geom::test_support::collapsed::triangle`]).
fn triangle(pole: Point3<f64>, top: Point3<f64>) -> Surface<f64> {
    Surface::Nurbs(Arc::new(geom::test_support::collapsed::triangle(pole, top)))
}

/// The joint into the bottom row `(0, 0) → (1, 0)` from the top row's
/// end at `(0, 1)`, at the vertex `pole`.
fn joint(surface: &Surface<f64>, pole: Point3<f64>) -> Result<JointElement, PinMiss> {
    let image = Pcurve::iso_line_for_tests([0.0, 0.0], [1.0, 0.0]).unwrap();
    decide_plain_joint(
        DescribedChart::of(surface),
        &image,
        0.0,
        Point2::new(0.0, 1.0),
        pole,
        ChartPeriods::of(surface, band()),
        band(),
    )
}

/// The pole at (1, 1, 0); one ulp off, the column's top a ulp along `x`.
#[test]
fn a_joint_on_a_collapsed_side_is_the_identity_and_one_ulp_off_it_is_undecided() {
    let pole = Point3::new(1.0, 1.0, 0.0);
    let one = triangle(pole, pole);
    assert!(
        matches!(joint(&one, pole), Ok(JointElement::IDENTITY)),
        "one stored point: the identity, read {:?}",
        joint(&one, pole).ok()
    );
    let ulp = geom::test_support::collapsed::ulp_along_x(pole);
    let apart = triangle(pole, ulp);
    assert!(
        geom_brep::chart_singularity::singular_points(&apart).is_empty(),
        "one ulp apart: no singular point"
    );
    assert!(
        matches!(joint(&apart, pole), Err(PinMiss::Escalated(..))),
        "one ulp apart: not the identity, and no gap shown, read {:?}",
        joint(&apart, pole)
    );
}

/// The joint into `entry`'s image (an iso line leaving `entry`) from
/// `prev`, at `vertex` on `surface`.
fn joint_at(
    surface: &Surface<f64>,
    prev: (f64, f64),
    entry: (f64, f64),
    vertex: Point3<f64>,
) -> Result<JointElement, PinMiss> {
    let image = Pcurve::iso_line_for_tests([entry.0, entry.1], [0.0, 1.0]).unwrap();
    decide_plain_joint(
        DescribedChart::of(surface),
        &image,
        0.0,
        Point2::new(prev.0, prev.1),
        vertex,
        ChartPeriods::of(surface, band()),
        band(),
    )
}

/// **The free channel is the side's only where both ends are on it.** At
/// the triangle's pole, a joint whose two ends lie a whole `v` span apart
/// on the regular side `u = 1`, or in the chart's interior at `u = ½`,
/// walks no collapsed side: its chart gap refuses.
#[test]
fn a_joint_at_the_pole_whose_ends_are_off_its_side_is_a_gap() {
    let pole = Point3::new(1.0, 1.0, 0.0);
    let one = triangle(pole, pole);
    for u in [1.0, 0.5] {
        let got = joint_at(&one, (u, 1.0), (u, 0.0), pole);
        assert!(
            matches!(got, Err(PinMiss::Discontinuity)),
            "u = {u}: the ends are off the side, read {:?}",
            got.ok()
        );
    }
}

/// **An incidence the band cannot call refuses**, on an open net as on a
/// closed one: a vertex half a band off the pole may be on the side or
/// off it.
#[test]
fn a_vertex_in_band_of_a_collapsed_side_refuses() {
    let pole = Point3::new(1.0, 1.0, 0.0);
    let one = triangle(pole, pole);
    let near = Point3::new(1.0 + 5e-9, 1.0, 0.0);
    let got = joint_at(&one, (0.0, 1.0), (0.0, 0.0), near);
    assert!(
        matches!(got, Err(PinMiss::NetStretchUndecided(_))),
        "in band: undecided, read {:?}",
        got.ok()
    );
}

/// **Two adjacent collapsed sides at one point**: a net whose sides
/// `u = 0` and `v = 0` are both the point P. A joint along either side,
/// or one from the first across their corner onto the second, walks
/// them and is the identity; which side is read off its ends, not the
/// first side the vertex is on.
#[test]
fn a_joint_along_or_across_two_adjacent_collapsed_sides_is_the_identity() {
    let p = Point3::new(0.0, 0.0, 0.0);
    let kv = || Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap());
    let mut control = Vec::new();
    for iu in 0..3_u32 {
        for iv in 0..3_u32 {
            control.push(if iu == 0 || iv == 0 {
                p
            } else {
                Point3::new(f64::from(iu), f64::from(iv), f64::from(iu * iv) * 0.1)
            });
        }
    }
    let fan = Surface::Nurbs(Arc::new(
        NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap(),
    ));
    for (what, prev, entry) in [
        ("along u = 0", (0.0, 0.2), (0.0, 0.8)),
        ("along v = 0", (0.2, 0.0), (0.8, 0.0)),
        (
            "from u = 0 across the corner onto v = 0",
            (0.0, 0.7),
            (0.4, 0.0),
        ),
        (
            "from v = 0 across the corner onto u = 0",
            (1.0, 0.0),
            (0.0, 1.0),
        ),
    ] {
        let got = joint_at(&fan, prev, entry, p);
        assert!(
            matches!(got, Ok(JointElement::IDENTITY)),
            "{what}: the identity, read {:?}",
            got.ok()
        );
    }
}

/// How a joint at a pole meets: by one edge run up and back, or by two, whose
/// loop's other joints wind this far where it is known.
#[derive(Clone, Copy, Debug)]
enum Meets {
    Mates,
    Two(Option<Deck>),
}

/// The joint at the pole of `wall` that `high` names from the turn `prev` into
/// the turn `entry`, on a face of `sense`.
fn turn<T: Decide>(
    (wall, surface): (&PoledWall, &Surface<T>),
    high: bool,
    sense: FaceSense,
    (prev, entry): (f64, f64),
    meets: Meets,
) -> Result<Deck, PinMiss> {
    let f = T::from_f64;
    let at = |u: f64| wall.chart(u, if high { 1.0 } else { 0.0 }).map(f);
    let entry = at(entry);
    let image = Pcurve::IsoLine {
        line: geom_brep::ChartLine::column(entry.x),
        at0: entry.y,
        rate: T::zero(),
    };
    let edge = geom::Curve3::line(
        Point3::origin(),
        geom_core::UnitVec3::checked(Vec3::unit_x()),
    );
    let reach = || {
        let length = geom_core::Lever::curvature_radius(T::one());
        Some(TurnReach::exact(length))
    };
    let half = |of: WalkEdge, plus: bool| JointHalf {
        carrier: &edge,
        entry: T::zero(),
        exit: T::one(),
        plus,
        edge: of,
        reach: &reach,
    };
    let other = match meets {
        Meets::Mates => WalkEdge::New,
        Meets::Two(_) => WalkEdge::Stored(crate::EdgeKey::default()),
    };
    let rest = match meets {
        Meets::Two(Some(deck)) => Some(crate::joint::Winding { deck }),
        Meets::Mates | Meets::Two(None) => None,
    };
    decide_joint(
        DescribedChart::of(surface),
        &image,
        T::zero(),
        Arrived::point(at(prev)),
        Point3::new(f(0.0), f(0.0), f(if high { 1.0 } else { 0.0 })),
        ChartPeriods::of(surface, band()),
        band(),
        JointSides::of_halves(sense, half(WalkEdge::New, true), half(other, false), rest),
    )
    .map(JointElement::deck)
}

/// `laps` periods of the channel that `wall`'s net closes.
fn laps(wall: &PoledWall, laps: i32) -> Deck {
    let along = wall.chart(1.0, 0.5) - wall.chart(0.0, 0.5);
    let (u, v) = if along.x > 0.5 { (laps, 0) } else { (0, laps) };
    Deck { u, v, twin: false }
}

/// **At a collapsed side along a channel the net closes the joint is the
/// face's turn about the point**: from the one edge to the other on the face's
/// side, never none and never past a whole one. Seen from outside, a face with
/// its material inside is on the left of its loop, so the turn runs on at the
/// foot and back at the top; the other sense runs the other way. One edge run
/// up and back is a whole turn; so are two that leave as one where the rest of
/// the loop winds against it, and otherwise they bound no sector.
fn a_pole_turns<T: Decide>(lane: &str) {
    for wall in PoledWall::every_chart(false) {
        let surface = wall.net::<T>();
        for high in [false, true] {
            for turned in [false, true] {
                let own = wall.sense();
                let sense = FaceSense::of_same_sense(own.same_sense() != turned);
                let way = if high == turned { 1 } else { -1 };
                let what = format!("{lane} {wall:?}, high {high}, turned {turned}");
                let read = |ends, meets| turn((&wall, &surface), high, sense, ends, meets);
                // The turn from `prev` to `entry`, in sixteenths.
                for (prev, entry) in [(4, 12), (12, 4), (0, 4), (15, 1), (1, 15), (16, 5)] {
                    let ends = (f64::from(prev) / 16.0, f64::from(entry) / 16.0);
                    let deck = read(ends, Meets::Two(None));
                    assert!(deck.is_ok(), "{what}: {ends:?} read {deck:?}");
                    let deck = deck.unwrap();
                    let got = [deck.u + deck.v, 0];
                    assert_eq!(deck, laps(&wall, got[0]), "{what}: one channel");
                    let swept = way * (entry + 16 * got[0] - prev);
                    assert!((1..16).contains(&swept), "{what}: {ends:?} by {swept}/16");
                }
                for u in [0.0, 0.3125, 1.0] {
                    let whole = laps(&wall, way);
                    let got = read((u, u), Meets::Mates).unwrap();
                    assert_eq!(got, whole, "{what}: up and back at {u}");
                    let slit = Meets::Two(Some(laps(&wall, -way)));
                    let got = read((u, u), slit).unwrap();
                    assert_eq!(got, whole, "{what}: a slit at {u}");
                    for rest in [None, Some(Deck::IDENTITY), Some(whole)] {
                        let got = read((u, u), Meets::Two(rest));
                        assert!(
                            matches!(got, Err(PinMiss::Singular(SingularMiss::EdgesCoincide))),
                            "{what}: two as one at {u}, the rest {rest:?}, read {got:?}"
                        );
                    }
                }
                let near = read((0.5, 0.5 + 5e-10), Meets::Two(None));
                assert!(
                    matches!(near, Err(PinMiss::Escalated(..))),
                    "{what}: in band of none, read {near:?}"
                );
            }
        }
    }
}

#[test]
fn a_pole_of_a_closed_net_turns_on_the_faces_side() {
    a_pole_turns::<f64>("f64");
    a_pole_turns::<geom_core::Interval>("Interval");
}
