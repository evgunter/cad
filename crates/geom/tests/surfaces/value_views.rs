//! A geometry without its tangent (`value_view()`) and a place handed to
//! its evaluator as an `f64` (`eval_at`): at a dual the view is a copy
//! whose point at a place is the dual's value part bit for bit, the
//! tangent the dual carried notwithstanding; at `Dual<Interval>` it is
//! the plain `Interval` evaluation bit for bit; at a scalar that carries
//! no tangent the view is the geometry itself; a spline curve at a dual
//! holds its view, and a curve built from it starts with none; at `Sym`
//! each place is its own unknown.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, PeriodicNurbs3};
use geom_core::scalar_map::MapScalar;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Dual64, DualInterval, Interval, Point3, Real, ValueView};

/// A biquadratic-by-linear patch with an interior `u` knot at `0.5`, its
/// control points lifted by `lift` (a dual's carries a tangent).
fn patch<T: geom_core::SpanLocate>(lift: impl Fn(f64) -> T) -> NurbsSurface<T> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for i in 0..4 {
        for j in 0..2 {
            let p = Point3::new(
                f64::from(i) * 0.7,
                f64::from(j),
                f64::from(i * j) * 0.3 + 0.1,
            );
            control.push(p.map(&lift));
            weights.push(lift(1.0 + 0.25 * f64::from(i % 2)));
        }
    }
    NurbsSurface::new(
        Knots::from(ku).fixture_at(&lift),
        Knots::from(kv).fixture_at(&lift),
        control,
        weights,
    )
    .unwrap()
}

/// A clamped cubic on `[0, 2]` with an interior knot at `1`, uneven
/// weights, its numbers lifted by `lift`.
fn clamped<T: geom_core::SpanLocate>(lift: impl Fn(f64) -> T) -> Curve3<T> {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0], 3).unwrap();
    let control = (0..5)
        .map(|i| Point3::new(f64::from(i), f64::from(i * i % 3), 0.1).map(&lift))
        .collect();
    let weights = [1.0, 2.5, 0.4, 1.5, 1.0].map(&lift).to_vec();
    let net = NurbsCurve3::new(Knots::from(knots).fixture_at(&lift), control, weights);
    Curve3::Nurbs(Arc::new(net.unwrap()))
}

/// A closed loop of five knots at the integers, its numbers lifted by
/// `lift`.
fn looped<T: Real>(lift: impl Fn(f64) -> T) -> Curve3<T> {
    let control = (0..5).map(|i| Point3::new(f64::from(i * i % 5), f64::from(i % 3), 0.1));
    let net = PeriodicNurbs3::new(3, (0..5).map(f64::from).collect(), control.collect(), 5.0);
    Curve3::Periodic(Arc::new(net.unwrap().fixture_at(lift)))
}

/// The places read: the domain's ends, the knot `0.5` and the floats
/// either side of it (where the span changes), and interior points.
fn places() -> Vec<f64> {
    vec![
        0.0,
        1.0,
        0.5,
        0.5f64.next_down(),
        0.5f64.next_up(),
        0.125,
        0.3,
        0.875,
        1.0f64.next_down(),
    ]
}

#[test]
fn a_dual_views_its_value_part_and_a_place_reads_its_value_bit_for_bit() {
    let dual = patch(Dual64::variable);
    let view = dual.value_view();
    assert!(
        matches!(view, ValueView::Stripped(_)),
        "a dual's view is a copy with its tangent removed"
    );
    for u in places() {
        for v in places() {
            let at_dual = dual.eval(Dual64::from_f64(u), Dual64::from_f64(v));
            let on_view = view.eval_at(u, v);
            for (d, x) in [
                (at_dual.x, on_view.x),
                (at_dual.y, on_view.y),
                (at_dual.z, on_view.z),
            ] {
                assert_eq!(
                    d.value.to_bits(),
                    x.to_bits(),
                    "the view's point at ({u}, {v}) is the dual's value part"
                );
            }
        }
    }
}

#[test]
fn a_dual_interval_view_is_the_plain_interval_evaluation_at_a_place() {
    let dual = patch(|x| DualInterval::variable(Interval::from_f64(x)));
    let plain = patch(Interval::from_f64);
    let view = dual.value_view();
    for u in places() {
        for v in places() {
            let p = plain.eval_at(u, v);
            let q = view.eval_at(u, v);
            for (x, e) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                assert_eq!(
                    (x.lo().to_bits(), x.hi().to_bits()),
                    (e.lo().to_bits(), e.hi().to_bits()),
                    "the view at ({u}, {v}) is the plain Interval evaluation"
                );
            }
        }
    }
}

#[test]
fn a_scalar_that_is_its_own_value_channel_views_itself() {
    let plain = patch(|x| x);
    assert!(
        matches!(plain.value_view(), ValueView::Same(s) if core::ptr::eq(s, &plain)),
        "at f64 the view borrows the surface"
    );
    let enclosed = patch(Interval::from_f64);
    assert!(
        matches!(enclosed.value_view(), ValueView::Same(s) if core::ptr::eq(s, &enclosed)),
        "at Interval the view borrows the surface"
    );
    // A spline carrier's too: nothing is copied, so it holds no projection.
    for spline in [clamped(|x| x), looped(|x| x)] {
        assert!(
            matches!(spline.value_view(), ValueView::Same(c) if core::ptr::eq(c, &spline)),
            "at f64 the view borrows the curve"
        );
    }
    for spline in [clamped(Interval::from_f64), looped(Interval::from_f64)] {
        assert!(
            matches!(spline.value_view(), ValueView::Same(c) if core::ptr::eq(c, &spline)),
            "at Interval the view borrows the curve"
        );
    }
    let curve = Curve3::line(
        Point3::new(
            Dual64::variable(1.0),
            Dual64::from_f64(0.0),
            Dual64::from_f64(0.0),
        ),
        geom_core::UnitVec3::exact_x(),
    );
    let on = curve.value_view();
    let at = curve.eval(Dual64::from_f64(0.25));
    assert_eq!(
        on.eval_at(0.25).x.to_bits(),
        at.x.value.to_bits(),
        "a curve's view reads the dual's value part at a place"
    );
}

/// **A curve built from one already viewed is viewed as itself**: a
/// spline at a dual holds its projection, and a move, an edit or a
/// reversal builds a curve that holds none, so its view is its own
/// projection, bit for bit. Red where a builder hands the held one on.
#[test]
fn a_curve_built_from_a_viewed_one_is_viewed_as_itself() {
    let own = |curve: Curve3<Dual64>, what: &str| {
        let bits = |a: f64, b: f64| a.to_bits() == b.to_bits();
        let same = match (&*curve.value_view(), &curve.projected()) {
            (Curve3::Nurbs(view), Curve3::Nurbs(own)) => view.same_values(own, bits),
            (Curve3::Periodic(view), Curve3::Periodic(own)) => view.same_values(own, bits),
            (view, _) => unreachable!("{what}: a spline is viewed as {view:?}"),
        };
        assert!(same, "{what}: the view is not the curve's own projection");
    };
    let raised = |p: Point3<Dual64>| Point3::new(p.x, p.y, p.z + Dual64::variable(1.0));

    let viewed = clamped(Dual64::variable);
    let _ = viewed.value_view();
    let Curve3::Nurbs(net) = &viewed else {
        unreachable!("the fixture is a clamped spline")
    };
    let (left, right) = net.split_at(0.75).unwrap();
    for (built, what) in [
        (net.map_points(raised), "moved"),
        (net.knots_scaled(Dual64::variable(2.0)).unwrap(), "scaled"),
        (net.on_domain(3.0, 5.0).unwrap(), "on another domain"),
        (net.insert_knot(0.75, 1).unwrap(), "a knot inserted"),
        (net.elevate_degree(1).unwrap(), "its degree raised"),
        (left, "split, below"),
        (right, "split, above"),
    ] {
        own(Curve3::Nurbs(Arc::new(built)), what);
    }

    let viewed = looped(Dual64::variable);
    let _ = viewed.value_view();
    let Curve3::Periodic(net) = &viewed else {
        unreachable!("the fixture is a periodic loop")
    };
    own(
        Curve3::Periodic(Arc::new(net.map_points(raised))),
        "a moved loop",
    );
    let back = Curve3::Periodic(Arc::new(net.reversed()));
    let _ = back.value_view();
    own(back.clone(), "a loop run back");
    let Curve3::Periodic(back) = &back else {
        unreachable!("a loop run back is a loop")
    };
    for (view, what) in [
        (net.base_opening(), "a loop's opening"),
        (back.base_opening(), "a loop's opening, run back"),
        (
            net.clamped_view((Dual64::constant(0.5), Dual64::constant(2.5)))
                .unwrap(),
            "a loop's clamped view",
        ),
    ] {
        own(Curve3::Nurbs(Arc::new(view)), what);
    }
}

#[test]
fn at_sym_the_view_borrows_and_each_evaluated_number_is_its_own_unknown() {
    use geom_core::sym::with_session;
    use geom_core::{Sym, SymBudget};
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let ((), _) = with_session(budget, || {
        let s = patch(Sym::<f64>::from_f64);
        assert!(
            matches!(s.value_view(), ValueView::Same(v) if core::ptr::eq(v, &s)),
            "over f64 a Sym surface's view borrows"
        );
        let (a, b) = (s.eval_at(0.3, 0.6), s.eval_at(0.3, 0.6));
        assert_eq!(
            a.x.value().to_bits(),
            b.x.value().to_bits(),
            "the same number"
        );
        assert!(a.x.node() != b.x.node(), "one unknown per evaluated number");
    });
}
