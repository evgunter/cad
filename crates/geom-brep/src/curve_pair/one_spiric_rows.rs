//! Two spirics that are one curve ([`super::one_spiric`]): what bounds how far
//! two statements part, and how two spans of one oval meet.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/one_spiric.rs",
    "crates/geom-brep/src/curve_pair/runs_along.rs",
];

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Frame, RingTorus, StoresFoot};
use geom_core::{Band, Interval, Point3, Tol, Vec3};
use test_utils::fuzz;

use super::one_spiric::{one_curve, part};
use super::walk::PairWalkRead;
use super::{Hit, Sense, Span, meet, meet_with_route};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The oval of the torus `(major, minor)` about `y` at `x = offset`, on `+z`,
/// its centre moved by `lift` along `y`. `back` states it the other way round.
fn oval<T: StoresFoot>(
    (major, minor): (f64, f64),
    offset: f64,
    lift: f64,
    back: bool,
) -> Curve3<T> {
    moved((major, minor), offset, T::from_f64(lift), back)
}

/// [`oval`], its `lift` a box.
fn moved<T: StoresFoot>((major, minor): (f64, f64), offset: f64, lift: T, back: bool) -> Curve3<T> {
    let f = T::from_f64;
    // `−x × y = −z` and `x × −y = −z`, so this is the `+z` oval either way.
    let way = if back { 1.0 } else { -1.0 };
    let along = |x: f64, y: f64| Vec3::new(f(x), f(y), f(0.0));
    Curve3::Spiric {
        frame: Frame::new(
            Point3::new(f(0.0), lift, f(0.0)),
            along(0.0, -way),
            along(way, 0.0),
        ),
        ring: RingTorus::fixture(f(major), f(minor), Tol::witness()),
        offset: f(way * offset),
    }
}

const RING: (f64, f64) = (2.0, 1.0);

/// **No place of two spirics stands farther apart than the bound says**, in
/// the way that each runs: tori and planes moved, turned and resized by up to
/// a hundredth, read at places all round. A search for a counterexample.
#[test]
fn no_place_parts_by_more_than_the_bound() {
    let mut rng = fuzz::start("one spiric's bound");
    for _ in 0..fuzz::scaled(300) {
        let by = 10f64.powf(rng.range(-9.0, -2.0));
        let mut off = || rng.range(-by, by);
        let turned = |v: Vec3<f64>, w: Vec3<f64>| (v + w).normalize();
        let axis = turned(Vec3::unit_y(), Vec3::new(off(), off(), off()));
        let across = Vec3::unit_x() + Vec3::new(off(), off(), off());
        let across = (across - axis * across.dot(axis)).normalize();
        let centre = Point3::new(off(), off(), off());
        let (major, minor, moved) = (2.0 + off(), 1.0 + off(), off());
        let offset = rng.range(0.05, 0.9);
        let state =
            |way: f64, major, minor, offset: f64, centre, axis: Vec3<f64>, across: Vec3<f64>| {
                Curve3::Spiric {
                    frame: Frame::new(centre, axis * way, across * way),
                    ring: RingTorus::fixture(major, minor, Tol::witness()),
                    offset: way * offset,
                }
            };
        let origin = Point3::new(0.0, 0.0, 0.0);
        let a = state(
            1.0,
            2.0,
            1.0,
            offset,
            origin,
            Vec3::unit_y(),
            Vec3::unit_x(),
        );
        for (way, sense) in [(1.0, Sense::Same), (-1.0, Sense::Opposite)] {
            let b = state(way, major, minor, offset + moved, centre, axis, across);
            let most = part(&a, &b, sense).unwrap();
            for k in 0..200 {
                let v = TAU * f64::from(k) / 200.0;
                let apart = (a.eval(v) - b.eval(way * v)).norm();
                assert!(
                    apart <= most + 1e-14,
                    "{apart:e} past {most:e} at {v}: {a:?} {b:?}"
                );
            }
        }
    }
}

/// **One oval is one curve in either statement, and within the zero; past it,
/// in the band's gap or where only an arc agrees, nothing is claimed.** The
/// last pair's radii differ by the same length each way, so the two are one
/// where the tube is farthest from the axis and part round the rest.
#[test]
fn only_an_oval_that_is_one_all_round_is_one_curve() {
    let (z, b) = (band().zero(), band());
    let own = oval::<f64>(RING, 0.5, 0.0, false);
    let read = |other: &Curve3<f64>| one_curve(&own, other, b).sense;
    assert_eq!(read(&oval(RING, 0.5, 0.0, false)), Some(Sense::Same));
    assert_eq!(read(&oval(RING, 0.5, 0.0, true)), Some(Sense::Opposite));
    assert_eq!(read(&oval(RING, 0.5, 0.5 * z, true)), Some(Sense::Opposite));
    let far = 100.0 * z;
    for (what, other) in [
        ("lifted into the gap", oval(RING, 0.5, 3.0 * z, true)),
        ("lifted past the band", oval(RING, 0.5, far, true)),
        ("the other oval", oval(RING, -0.5, 0.0, false).reversed()),
        (
            "one at its far end",
            oval((2.0 + far, 1.0 - far), 0.5, 0.0, true),
        ),
    ] {
        assert_eq!(read(&other), None, "{what}");
    }
    let near =
        (own.eval(0.0) - oval::<f64>((2.0 + far, 1.0 - far), 0.5, 0.0, false).eval(0.0)).norm();
    assert!(near < z, "the last two meet: {near:e}");
}

/// Two spans of one oval, their run (its middle on each) or none, and how many
/// places they list, held alike in both orders.
fn meetings<T: StoresFoot>(s: (f64, f64), back: bool, t: (f64, f64)) -> (bool, usize) {
    let f = T::from_f64;
    let own = oval::<T>(RING, 0.5, 0.0, false);
    let other = oval::<T>(RING, 0.5, 0.0, back);
    let a = Span::new(&own, (f(s.0), f(s.1)));
    let b = Span::new(&other, (f(t.0), f(t.1)));
    let want = if back { Sense::Opposite } else { Sense::Same };
    let read = |a: &Span<'_, T>, b: &Span<'_, T>| {
        let met = meet(a, b, band()).unwrap_or_else(|e| panic!("{s:?} {t:?}: {:?}", e.fault));
        assert_eq!(met.shared, Some(want), "{s:?} {t:?}");
        assert!(met.beside.is_empty() && met.undecided.is_none(), "{met:?}");
        for m in &met.points {
            if let (Hit::On { t: x, .. }, Hit::On { t: y, .. }) = (m.on_a, m.on_b) {
                let gap = (a.carrier().eval(x) - b.carrier().eval(y)).norm();
                assert!(gap.middle().unwrap() < 1e-9, "the run's place: {met:?}");
            }
        }
        (met.shares_a_run(), met.points.len())
    };
    let got = read(&a, &b);
    assert_eq!(read(&b, &a), got, "{s:?} {t:?} swapped");
    got
}

/// **Two spans of one oval meet as two arcs of one circle do**: along what
/// they share, wherever their turns are named, and at their ends alone where
/// they share no length. At `f64` and at an enclosure.
#[test]
fn two_spans_of_one_oval_meet_as_two_arcs_do() {
    fn at<T: StoresFoot>() {
        for turn in [0.0, TAU, -TAU] {
            let same = |t: (f64, f64)| (t.0 + turn, t.1 + turn);
            let over = |t: (f64, f64)| (turn - t.1, turn - t.0);
            for (what, s, t, want) in [
                ("copies", (PI, TAU), (PI, TAU), (true, 3)),
                ("a part of one", (0.0, 3.0), (1.0, 2.0), (true, 3)),
                ("overlapping", (0.0, 2.0), (1.0, 3.0), (true, 3)),
                ("abutting", (0.0, 1.0), (1.0, 2.0), (false, 1)),
                ("two halves", (0.0, PI), (PI, TAU), (false, 2)),
                ("apart", (0.0, 1.0), (2.0, 3.0), (false, 0)),
                (
                    "past a turn between them",
                    (0.0, 4.0),
                    (3.0, 7.0),
                    (true, 5),
                ),
            ] {
                assert_eq!(meetings::<T>(s, false, same(t)), want, "{what}, {turn}");
                assert_eq!(meetings::<T>(s, true, over(t)), want, "{what} back, {turn}");
            }
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// Two ovals at `offset`, `lift` apart in a box about the zero, over the spans
/// `s` and `t`, which share a run or not: whether the walk answered them. The
/// member at `lift.0` is one curve. What the walk left open is read off its route
/// ([`meet_with_route`]).
fn walked(offset: f64, s: (f64, f64), t: (f64, f64), lift: (f64, f64), shares: bool) -> bool {
    let b = band();
    let point = |x: f64| Interval::from_bounds(x, x);
    let what = format!("{offset} {s:?} {t:?} {lift:?}");
    let own = oval::<Interval>(RING, offset, 0.0, false);
    let other = moved(RING, offset, Interval::from_bounds(lift.0, lift.1), false);
    let (met, route) = meet_with_route(
        &Span::new(&own, (point(s.0), point(s.1))),
        &Span::new(&other, (point(t.0), point(t.1))),
        b,
    );
    let open =
        (route.escalations.iter()).any(|e| e.predicate() == PairWalkRead::OneSpiric.erased());
    let Ok(met) = met else {
        assert!(open, "a refusal says what it went without: {what}");
        return false;
    };
    assert!(!shares && met.shared.is_none(), "{what}: {met:?}");
    assert!(open, "a member says that they are one curve: {what}");
    for (lift, shared) in [(lift.0, Some(Sense::Same)), (lift.1, None)] {
        let own = oval::<f64>(RING, offset, 0.0, false);
        let other = oval(RING, offset, lift, false);
        if let Ok(member) = meet(&Span::new(&own, s), &Span::new(&other, t), b) {
            let count = member.points.len();
            assert_eq!(count, met.points.len(), "{what} at {lift}");
            assert_eq!(member.shared, shared, "{what} at {lift}");
        }
    }
    true
}

/// **A pair whose box is not shown to be one curve is the walk's, and whether it
/// is one stays open**: two ovals a lift apart that is boxed about the zero, so
/// that some members are one curve and the box is not. Two spans that stand apart
/// are answered, with as many meetings as the member that is one curve and the one
/// that is not, and the reading left open beside it. Two that abut are refused, and
/// what was left open is on its route.
#[test]
fn a_pair_not_shown_to_be_one_is_the_walks() {
    let z = band().zero();
    let read = |t| walked(0.5, (0.0, 1.0), t, (0.5 * z, 1.5 * z), false);
    assert!(read((1.5, 2.5)), "apart");
    assert!(!read((1.0, 2.0)), "abutting");
}

/// [`a_pair_not_shown_to_be_one_is_the_walks`] over drawn ovals, lifts and
/// spans that abut, stand apart or overlap: two that share a run are refused.
#[test]
fn a_drawn_pair_not_shown_to_be_one_is_the_walks() {
    let z = band().zero();
    let mut rng = fuzz::start("a boxed pair of spirics");
    let (mut answered, mut refused) = (0, 0);
    for case in 0..fuzz::scaled(24) {
        let offset = rng.range(0.1, 0.8);
        let s = (0.0, rng.range(0.5, 2.0));
        let shares = case % 3 == 2;
        let t0 = match case % 3 {
            0 => s.1,
            1 => s.1 + rng.range(0.1, 1.0),
            _ => s.1 - rng.range(0.1, 0.4),
        };
        let t = (t0, t0 + rng.range(0.5, 2.0));
        let lift = (rng.range(0.1, 0.8) * z, rng.range(1.2, 2.0) * z);
        if walked(offset, s, t, lift, shares) {
            answered += 1;
        } else {
            refused += 1;
        }
    }
    assert!(
        answered > 0 && refused > 0,
        "{answered} answered, {refused} refused"
    );
}
