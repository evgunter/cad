//! Reviewer probes for `UnitVec2` (BOXFINISH unit-vec2 review 2, delta
//! round): each row prints what it measured; an assertion that holds
//! states a property found true on the frozen head.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::print_stdout)]

use geom_core::{ArcSweep, Arc2, Bounds, Dual64, Interval, Point2, Real, UnitVec2, Vec2};

/// A unit to rounding, or poison in both components.
fn unit_or_whole_poison(what: &str, v: Vec2<f64>) {
    let poison = v.x.is_nan() && v.y.is_nan();
    let unit = v.x.is_finite() && v.y.is_finite() && (v.norm() - 1.0).abs() < 1e-15;
    println!("{what}: {v:?} {}", if poison { "poison" } else if unit { "unit" } else { "NEITHER" });
    assert!(poison || unit, "{what}: {v:?} is neither a unit nor poison whole");
}

/// **D4: the reflection at the format's edges**, `f64`.
#[test]
fn d4_reflected_across_at_the_edges() {
    let u = UnitVec2::<f64>::of_angle(0.3);
    let x = UnitVec2::<f64>::exact_x();
    for d in [
        Vec2::new(1e-170, 1e-170),
        Vec2::new(1e170, 1e170),
        Vec2::new(1e300, 1e-300),
        Vec2::new(5e-324, 0.0),
        Vec2::new(5e-324, 5e-324),
        Vec2::new(f64::MAX, f64::MAX),
        Vec2::new(f64::INFINITY, 1.0),
        Vec2::new(0.0, -0.0),
        Vec2::new(-0.0, 1.0),
        Vec2::new(f64::NAN, 1.0),
    ] {
        unit_or_whole_poison(&format!("of_angle(0.3) across {d:?}"), u.reflected_across(d).get());
        unit_or_whole_poison(&format!("x across {d:?}"), x.reflected_across(d).get());
    }
    // Direction check at the long chord: across (1,1) x goes to y.
    let r = x.reflected_across(Vec2::new(1e300, 1e300)).get();
    println!("x across (1e300,1e300) = {r:?}");
    assert!((r.x).abs() < 1e-15 && (r.y - 1.0).abs() < 1e-15, "the reflection points at y");
}

/// **D4: every maker at the format's edges, `f64`.**
#[test]
fn d4_makers_at_the_edges() {
    for t in [f64::INFINITY, f64::NAN, 1e300, -0.0, 1e-320] {
        unit_or_whole_poison(&format!("of_angle({t:e})"), UnitVec2::<f64>::of_angle(t).get());
    }
    for v in [
        Vec2::new(f64::INFINITY, 0.0),
        Vec2::new(f64::INFINITY, f64::INFINITY),
        Vec2::new(f64::NAN, 1.0),
        Vec2::new(0.0, 0.0),
        Vec2::new(-0.0, -0.0),
        Vec2::new(5e-324, -5e-324),
        Vec2::new(f64::MAX, -f64::MAX),
        Vec2::new(1e308, 1e-308),
    ] {
        unit_or_whole_poison(&format!("normalized({v:?})"), UnitVec2::normalized(v).get());
    }
    let (a, b) = (Point2::new(0.0, 0.0), Point2::new(2.0, 0.0));
    for x in [0.0, 1e-300, 1e150, 1e160, f64::INFINITY, f64::NAN, -1e160] {
        for turn in [ArcSweep::Ccw, ArcSweep::Cw] {
            let (_, [ra, rb]) = Arc2::from_chord_radials(a, b, x, turn);
            unit_or_whole_poison(&format!("chord radial a x={x:e} {turn:?}"), ra.get());
            unit_or_whole_poison(&format!("chord radial b x={x:e} {turn:?}"), rb.get());
        }
    }
    // A chord of mixed magnitudes and a far, short chord.
    for (a, b) in [
        (Point2::new(0.0, 0.0), Point2::new(1e300, 1e-300)),
        (Point2::new(1e15, 1e15), Point2::new(1e15 + 0.125, 1e15)),
        (Point2::new(0.0, 0.0), Point2::new(5e-324, 0.0)),
    ] {
        let (_, [ra, rb]) = Arc2::from_chord_radials(a, b, 0.5, ArcSweep::Ccw);
        unit_or_whole_poison(&format!("chord radial a {a:?}->{b:?}"), ra.get());
        unit_or_whole_poison(&format!("chord radial b {a:?}->{b:?}"), rb.get());
    }
    let p = UnitVec2::<f64>::normalized(Vec2::new(f64::NAN, 1.0));
    let u = UnitVec2::<f64>::exact_x();
    unit_or_whole_poison("turned_by poison", u.turned_by(p).get());
    unit_or_whole_poison("poison turned_by unit", p.turned_by(u).get());
    unit_or_whole_poison("quarter_turn of poison", p.quarter_turn().get());
    let arc = Arc2 { centre: Point2::new(0.0, 0.0), radius: 1.0, sweep: f64::INFINITY };
    unit_or_whole_poison("radial_from sweep inf", arc.radial_from(u, 0.5).get());
    let arc = Arc2 { centre: Point2::new(0.0, 0.0), radius: 1.0, sweep: 1.0 };
    unit_or_whole_poison("radial_from s=inf", arc.radial_from(u, f64::INFINITY).get());
    unit_or_whole_poison("radial_from s=1e300", arc.radial_from(u, 1e300).get());
}

/// **D4 at `Interval`**: a `d` box straddling zero, a box with an
/// infinite end, a wide `v`.
#[test]
fn d4_interval_edges() {
    let iv = Interval::from_bounds;
    let u = UnitVec2::<Interval>::exact_x();
    let show = |what: &str, v: Vec2<Interval>| {
        println!("{what}: x [{:e}, {:e}] y [{:e}, {:e}]", v.x.lo(), v.x.hi(), v.y.lo(), v.y.hi());
        let half = v.x.lo().is_nan() != v.y.lo().is_nan();
        assert!(!half, "{what}: half a poison");
    };
    show("x across d straddling zero", u.reflected_across(Vec2::new(iv(-1.0, 1.0), iv(1.0, 1.0))).get());
    show("x across d = box holding 0", u.reflected_across(Vec2::new(iv(-1.0, 1.0), iv(-1.0, 1.0))).get());
    show("x across d with an infinite end", u.reflected_across(Vec2::new(iv(1.0, f64::INFINITY), iv(1.0, 1.0))).get());
    show("normalized box holding 0", UnitVec2::normalized(Vec2::new(iv(-1.0, 1.0), iv(-1.0, 1.0))).get());
    show("normalized box off 0", UnitVec2::normalized(Vec2::new(iv(2.9, 3.1), iv(4.0, 4.0))).get());
    show("of_angle wide", UnitVec2::of_angle(iv(-10.0, 10.0)).get());
    show("of_angle infinite end", UnitVec2::of_angle(iv(0.0, f64::INFINITY)).get());
}

/// **D1: the crossing to a dual is a constant jet**: a direction that
/// depends on the differentiated parameter loses its derivative.
#[test]
fn d1_a_dual_crossing_is_a_constant_jet() {
    let theta = 0.3_f64;
    let carried = UnitVec2::<f64>::of_angle(theta).lifted::<Dual64>();
    let minted = UnitVec2::<Dual64>::of_angle(Dual64::new(theta, 1.0));
    println!("carried {:?}\nminted  {:?}", carried.get(), minted.get());
    assert_eq!(carried.get().y.deriv, 0.0, "the carried direction's tangent is zero");
    assert!(minted.get().y.deriv != 0.0, "the minted one's is cos θ");
}
