//! Review probe, not for merge: public doors alone, so that it is built at the
//! base as it is at the head. Prints what each says.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use crate::Curve3;
use crate::one_foot::StoresFoot;
use geom_core::{Band, Interval, Point3, Real, Size, Sym, SymBudget, Vec3};

fn ellipse<V: geom_core::Decide>(b: f64) -> Curve3<V> {
    let f = V::from_f64;
    Curve3::ellipse(
        Point3::new(f(0.0), f(0.0), f(0.0)),
        Vec3::new(f(0.0), f(0.0), f(1.0)),
        Size::fixture(f(1.0)),
        Size::fixture(f(b)),
        Vec3::new(f(1.0), f(0.0), f(0.0)),
    )
    .unwrap()
}

fn say<V: StoresFoot + core::fmt::Debug>(what: &str, c: &Curve3<V>, q: Point3<V>, seed: f64, hold: Option<(f64, f64)>) {
    let v = |x: f64| V::from_f64(x);
    for z in [1e-6, 1e-9, 1.37e-12] {
        let band = Band::new(z, 10.0 * z).unwrap();
        let hold = hold.map(|(a, b)| (v(a), v(b)));
        let settled = c.settle_foot(q, v(seed), hold, band, geom_core::tolerance::SESSION_BOX_EXTENT);
        let foot = c.foot(q, v(seed), band);
        let on = foot.on_carrier(band);
        let short = |s: String| s.chars().take(150).collect::<String>();
        println!("DOOR {what} eps {z:e}\n   settle_foot {}\n   foot unsettled {:?}, gap {}\n   on_carrier {}", short(format!("{settled:?}")),
            foot.unsettled(), short(format!("{:?}", foot.gap())), short(format!("{on:?}")));
    }
}

#[test]
fn q3_doors() {
    let i = Interval::from_f64;
    let b = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
    for (ratio, x, y, seed) in [(0.5, -0.74, 0.0, 3.1), (0.75, -0.43, 0.0, 3.1), (0.3, -0.33, -1.04, 2.4), (0.75, 0.33, 0.04, 5.9),
        (0.75, 0.0, 0.582, 4.74), (0.4, 0.0, 2.098, 4.7), (0.5, -0.747, 0.0, 3.12), (0.75, 0.437, 0.0, 6.25)] {
        let what = format!("ellipse 1 by {ratio}, q ({x}, {y}), seed {seed}");
        say::<f64>(&format!("f64 {what}"), &ellipse(ratio), Point3::new(x, y, 0.0), seed, None);
        say::<Interval>(&format!("Interval {what}"), &ellipse(ratio), Point3::new(i(x), i(y), i(0.0)), seed, None);
        say::<Interval>(&format!("Interval, x within 1e-9, {what}"), &ellipse(ratio), Point3::new(b(x, 1e-9), i(y), i(0.0)), seed, None);
        say::<Interval>(&format!("Interval, x within 1e-6, {what}"), &ellipse(ratio), Point3::new(b(x, 1e-6), i(y), i(0.0)), seed, None);
        geom_core::sym::with_session(SymBudget { max_terms: 64, max_degree: 8 }, || {
            let s = Sym::param_over(geom_core::ParamSymbol::new(0x77), b(0.0, 1e-9), -1e-9, 1e-9);
            let f = Sym::<Interval>::from_f64;
            say::<Sym<Interval>>(&format!("Sym, x within 1e-9, {what}"), &ellipse(ratio), Point3::new(f(x) + s, f(y), f(0.0)), seed, None);
        });
    }
    // the ellipse's own seed: no caller names one
    let (ratio, x, y) = (0.35128657753506665, 0.8678052277320233, -0.0003428571921747052);
    say::<Interval>("Interval, own seed, near the vertex's centre of curvature", &ellipse(ratio), Point3::new(i(x), i(y), i(0.0)), 0.0, None);
}
