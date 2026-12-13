//! Review probes: the chart arm door at each scalar, and the pierce at
//! `Interval` on the bump.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use super::*;
use geom_brep::ScalarLanes;
use geom_core::{Dual64, DualInterval, Interval, Real};

fn pt(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// A point reach reads an arm at `Interval`; a reach one ulp wide
/// refuses `Poisoned`; a point one ulp wide refuses too.
#[test]
fn rv_interval_arm_reads_a_point_reach_and_refuses_a_hair() {
    let chart = bump();
    let p = chart.eval(UV.0, UV.1);
    let at_f64 = <f64 as ScalarLanes>::chart_arm(&chart, p, 0.2);
    println!("RVARM f64: {at_f64:?}");
    let ci = chart.map_scalar(pt);
    let point = <Interval as ScalarLanes>::chart_arm(&ci, p.map(pt), pt(0.2));
    println!("RVARM interval point reach: {point:?}");
    let hair = Interval::from_bounds(0.2, f64::from_bits(0.2f64.to_bits() + 1));
    let wide = <Interval as ScalarLanes>::chart_arm(&ci, p.map(pt), hair);
    println!("RVARM interval hair reach: {wide:?}");
    let hair_p = p.map(|x| Interval::from_bounds(x, f64::from_bits(x.to_bits() + 1)));
    let wide_p = <Interval as ScalarLanes>::chart_arm(&ci, hair_p, pt(0.2));
    println!("RVARM interval hair point: {wide_p:?}");
    let arm = at_f64.unwrap();
    assert_eq!(
        point.map(|a| (geom_core::Bounds::lo(a), geom_core::Bounds::hi(a))),
        Ok((arm, arm)),
        "the Interval arm is the f64 arm as a point"
    );
    assert!(matches!(wide, Err(geom_brep::ChartArmRefusal::Poisoned)));
    assert!(matches!(wide_p, Err(geom_brep::ChartArmRefusal::Poisoned)));
    // A dual forwards to its base: the same bits, whatever tangent the
    // build's chart carried (the door takes the value view).
    let seeded = |x: f64| Dual64::new(x, 1e3 * (0.37 - x) * (0.9 + x));
    let cd = chart.map_scalar(seeded);
    let at_dual = <Dual64 as ScalarLanes>::chart_arm(
        &cd.value_view(),
        p.map(seeded).map(Real::without_tangent),
        seeded(0.2).without_tangent(),
    );
    assert_eq!(at_dual.map(f64::to_bits), at_f64.map(f64::to_bits));
    let _ = core::marker::PhantomData::<DualInterval>;
}

/// The bump pierce at `Interval` and at `f64`, as the PR's row reads
/// them, printed.
#[test]
fn rv_bump_pierce_at_each_scalar() {
    let tangent = |x: f64| 1e3 * (0.37 - x) * (0.9 + x);
    let chart = bump();
    println!(
        "RVPIERCE f64 {:?}",
        pierce_at::<f64>(&chart, UV, |x| x, |x| x)
    );
    println!(
        "RVPIERCE Dual64 {:?}",
        pierce_at::<Dual64>(&chart, UV, Dual64::constant, |x| Dual64::new(
            x.value,
            tangent(x.value)
        ))
    );
    println!(
        "RVPIERCE Interval {:?}",
        pierce_at::<Interval>(&chart, UV, pt, |x| x)
    );
    // Other chart points and the other sense of approach, dual against f64.
    for uv in [(0.25, 0.5), (0.5, 0.5), (0.4, 0.3), (0.75, 0.6), (0.1, 0.9)] {
        let a = pierce_at::<f64>(&chart, uv, |x| x, |x| x);
        let b = pierce_at::<Dual64>(&chart, uv, Dual64::constant, |x| {
            Dual64::new(x.value, tangent(x.value))
        });
        println!("RVPIERCE uv={uv:?} f64={a:?}");
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "uv {uv:?}");
    }
}
