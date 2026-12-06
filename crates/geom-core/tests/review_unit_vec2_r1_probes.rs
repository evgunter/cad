//! Reviewer probes of `UnitVec2`, delta round (PR 8364 at `589e55e7d4`):
//! every maker at the format's edges at `f64` and over boxes, the
//! sealed crossing's targets, and which directions are units as forms.
//!
//! Every row prints what it read (`--nocapture`); a row asserts only
//! what the type promises (a unit, or poison in both components), so a
//! red row is a finding.

use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{
    Arc2, ArcSweep, Band, Bounds, Dual, Interval, Margin, Point2, Real, RigidMotion, Sign, Sym,
    UnitVec2, Vec2,
};

fn gram(v: Vec2<f64>) -> f64 {
    v.x * v.x + v.y * v.y - 1.0
}

fn is_unit(v: Vec2<f64>) -> bool {
    gram(v).abs() <= 8.0 * f64::EPSILON
}

fn poison(v: Vec2<f64>) -> bool {
    v.x.is_nan() && v.y.is_nan()
}

/// The type's promise at `f64`.
fn unit_or_poison(what: &str, v: Vec2<f64>) -> bool {
    let ok = is_unit(v) || poison(v);
    if !ok {
        println!("FINDING {what}: {v:?} (gram {:e})", gram(v));
    }
    ok
}

fn iv(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo, hi)
}

/// Whether the box holds a point at distance one; an unbounded box
/// does (plain arithmetic: this is a probe, and `inf` must compare).
fn holds_a_unit(v: Vec2<Interval>) -> bool {
    let near = |i: Interval| {
        if i.lo() <= 0.0 && 0.0 <= i.hi() {
            0.0
        } else {
            i.lo().abs().min(i.hi().abs())
        }
    };
    let far = |i: Interval| i.lo().abs().max(i.hi().abs());
    near(v.x).hypot(near(v.y)) <= 1.0 + 1e-15 && far(v.x).hypot(far(v.y)) >= 1.0 - 1e-15
}

fn poison_box(v: Vec2<Interval>) -> bool {
    v.x.lo().is_nan() && v.y.lo().is_nan()
}

const EDGES: [f64; 17] = [
    0.0,
    -0.0,
    5e-324,
    -5e-324,
    1e-320,
    2.2250738585072014e-308,
    1e-200,
    -1e-170,
    1e-155,
    1.0,
    -3.0,
    1e154,
    1.3e154,
    1e160,
    -1e300,
    1.7976931348623157e308,
    f64::INFINITY,
];

/// **D4 at `f64`**: every maker over a grid of edge values in each
/// component, answers a unit or poison whole.
#[test]
fn d4_every_maker_over_an_edge_grid_at_f64() {
    let mut bad = 0;
    let us = [
        UnitVec2::<f64>::exact_x(),
        UnitVec2::exact_y(),
        UnitVec2::normalized(Vec2::new(3.0, 1.0)),
        UnitVec2::of_angle(-2.2),
    ];
    for &x in &EDGES {
        for &y in &EDGES {
            for (sx, sy) in [(1.0, 1.0), (1.0, -1.0)] {
                let v = Vec2::new(sx * x, sy * y);
                let n = UnitVec2::normalized(v).get();
                bad += usize::from(!unit_or_poison(&format!("normalized({v:?})"), n));
                let (c, len) = UnitVec2::chord(v);
                bad += usize::from(!unit_or_poison(&format!("chord({v:?})"), c.get()));
                if is_unit(c.get()) && !(len > 0.0 && len.is_finite()) {
                    println!("NOTE chord({v:?}): a unit beside the length {len:e}");
                }
                // A direction is named: the unit must point along v.
                if is_unit(n) && x.is_finite() && y.is_finite() {
                    let want = (v.y).atan2(v.x);
                    let got = n.y.atan2(n.x);
                    let mut d = (want - got).abs();
                    if d > core::f64::consts::PI {
                        d = 2.0 * core::f64::consts::PI - d;
                    }
                    if d > 1e-12 {
                        bad += 1;
                        println!("FINDING normalized({v:?}) = {n:?} points elsewhere");
                    }
                }
                for u in us {
                    let r = u.reflected_across(v).get();
                    bad += usize::from(!unit_or_poison(
                        &format!("{:?}.reflected_across({v:?})", u.get()),
                        r,
                    ));
                    // Where the image is a unit, it is the reflection.
                    if is_unit(r) && is_unit(n) {
                        let d = n;
                        let k = 2.0 * (u.get().x * d.x + u.get().y * d.y);
                        let want = Vec2::new(k * d.x - u.get().x, k * d.y - u.get().y);
                        if (r - want).norm() > 1e-12 {
                            bad += 1;
                            println!(
                                "FINDING {:?}.reflected_across({v:?}) = {r:?}, the reflection is {want:?}",
                                u.get()
                            );
                        }
                    }
                }
                // The chord lowering on the chord v.
                for bulge in [0.0, 1e-9, 0.5, -0.5, 3.0, 1e154, 1.3e154, 1e160, f64::INFINITY] {
                    let (_, radials) = Arc2::from_chord_radials(
                        Point2::new(0.0, 0.0),
                        Point2::new(v.x, v.y),
                        bulge,
                        ArcSweep::Ccw,
                    );
                    for r in radials {
                        bad += usize::from(!unit_or_poison(
                            &format!("from_chord_radials(chord {v:?}, x = {bulge:e})"),
                            r.get(),
                        ));
                    }
                }
            }
        }
    }
    for theta in [0.0, -0.0, 5e-324, 1e300, -1e308, f64::INFINITY, f64::NAN, 1.5707963267948966] {
        bad += usize::from(!unit_or_poison(
            &format!("of_angle({theta:e})"),
            UnitVec2::<f64>::of_angle(theta).get(),
        ));
    }
    // radial_from at edges of the sweep and the fraction.
    for sweep in [0.0, 1.3, -6.0, 1e300, f64::INFINITY, f64::NAN] {
        for s in [0.0, 1.0, -4.0, 1e17, 1e300, f64::INFINITY] {
            let arc = Arc2 {
                centre: Point2::new(1e300, -1e300),
                radius: f64::INFINITY,
                sweep,
            };
            let r = arc.radial_from(UnitVec2::normalized(Vec2::new(3.0, 1.0)), s).get();
            bad += usize::from(!unit_or_poison(&format!("radial_from(sweep {sweep:e}, s {s:e})"), r));
        }
    }
    // The images of a poisoned unit stay poison whole.
    let p = UnitVec2::<f64>::of_angle(f64::NAN);
    for (what, u) in [
        ("turned_by", UnitVec2::exact_x().turned_by(p)),
        ("turned", p.turned_by(UnitVec2::exact_y())),
        ("quarter", p.quarter_turn()),
        ("neg", -p),
        ("reflected", p.reflected_across(Vec2::new(1.0, 2.0))),
    ] {
        bad += usize::from(!unit_or_poison(&format!("{what} of a poisoned unit"), u.get()));
    }
    assert_eq!(bad, 0, "{bad} inputs answer neither a unit nor poison whole");
}

/// **D4 over boxes**: each maker's box holds a unit or is poison in
/// both components; what a box straddling zero answers is printed.
#[test]
fn d4_makers_over_boxes() {
    let mut bad = 0;
    let mut check = |what: &str, v: Vec2<Interval>| {
        let ok = holds_a_unit(v) || poison_box(v);
        println!("{what}: {v:?}{}", if ok { "" } else { "  <-- FINDING" });
        bad += usize::from(!ok);
    };
    let u = UnitVec2::<Interval>::of_angle(iv(0.6, 0.8));
    check("normalized over a box holding zero", UnitVec2::normalized(Vec2::new(iv(-1.0, 1.0), iv(-1.0, 1.0))).get());
    check("normalized, x straddles zero", UnitVec2::normalized(Vec2::new(iv(-1.0, 1.0), iv(1.0, 2.0))).get());
    check("normalized of a far box", UnitVec2::normalized(Vec2::new(iv(1e200, 2e200), iv(-1e200, 1e200))).get());
    check("normalized of a near box", UnitVec2::normalized(Vec2::new(iv(1e-200, 2e-200), iv(-1e-200, 1e-200))).get());
    check("normalized of a box spanning magnitudes", UnitVec2::normalized(Vec2::new(iv(1e-200, 1e200), iv(1.0, 2.0))).get());
    check("reflected across a box holding zero", u.reflected_across(Vec2::new(iv(-1.0, 1.0), iv(-1.0, 1.0))).get());
    check("reflected across d, one component straddling zero", u.reflected_across(Vec2::new(iv(-0.1, 0.1), iv(0.9, 1.1))).get());
    check("reflected across a far box", u.reflected_across(Vec2::new(iv(1e200, 2e200), iv(1e200, 2e200))).get());
    check("reflected across a near box", u.reflected_across(Vec2::new(iv(1e-200, 2e-200), iv(1e-200, 2e-200))).get());
    check("reflected across a box spanning magnitudes", u.reflected_across(Vec2::new(iv(1e-200, 1e200), iv(1.0, 2.0))).get());
    check("of_angle over a wide box", UnitVec2::<Interval>::of_angle(iv(-10.0, 10.0)).get());
    check("of_angle over an unbounded box", UnitVec2::<Interval>::of_angle(iv(0.0, f64::INFINITY)).get());
    let p = |x: f64, y: f64| Point2::new(iv(x, x), iv(y, y));
    let (_, [ra, _]) = Arc2::from_chord_radials(p(0.0, 0.0), p(3.0, 1.0), iv(-0.1, 0.1), ArcSweep::Ccw);
    check("chord radial, x straddles zero", ra.get());
    let (_, [ra, _]) = Arc2::from_chord_radials(p(0.0, 0.0), p(1e160, 1e160), iv(0.4, 0.5), ArcSweep::Cw);
    check("chord radial, a far chord", ra.get());
    let (_, [ra, _]) = Arc2::from_chord_radials(
        Point2::new(iv(-1.0, 1.0), iv(-1.0, 1.0)),
        p(0.5, 0.5),
        iv(0.4, 0.5),
        ArcSweep::Cw,
    );
    check("chord radial, a chord box holding zero", ra.get());
    // Members: the reflection of each member is inside a bounded image.
    let r = u.reflected_across(Vec2::new(iv(0.9, 1.1), iv(0.9, 1.1))).get();
    for (dx, dy, th) in [(0.9, 1.1, 0.6), (1.1, 0.9, 0.8), (1.0, 1.0, 0.7)] {
        let img = UnitVec2::<f64>::of_angle(th).reflected_across(Vec2::new(dx, dy)).get();
        assert!(
            r.x.lo() <= img.x && img.x <= r.x.hi() && r.y.lo() <= img.y && img.y <= r.y.hi(),
            "a member's reflection is in the box"
        );
    }
    // A far member: the prescale must not lose members of a far box.
    let far = u.reflected_across(Vec2::new(iv(1e200, 2e200), iv(1e200, 2e200))).get();
    let img = UnitVec2::<f64>::of_angle(0.7).reflected_across(Vec2::new(1.5e200, 1.2e200)).get();
    println!("far member {img:?} in {far:?}");
    if !poison_box(far) {
        assert!(
            far.x.lo() <= img.x && img.x <= far.x.hi() && far.y.lo() <= img.y && img.y <= far.y.hi(),
            "a far member's reflection is in the far box"
        );
    }
    assert_eq!(bad, 0, "{bad} boxes hold no unit and are not poison whole");
}

/// **D1, the crossing's sentences**: to `Interval` an enclosure that
/// holds a unit and is a few ulps wide; to `Dual<f64>` and
/// `Dual<Interval>` a constant jet; of a poisoned unit, poison.
#[test]
fn d1_each_target_is_its_sentence() {
    for v in [
        UnitVec2::<f64>::normalized(Vec2::new(3.0, 1.0)),
        UnitVec2::of_angle(0.7),
        UnitVec2::exact_x_sensed(ArcSweep::Cw),
        UnitVec2::normalized(Vec2::new(1e-300, 1e-320)),
    ] {
        let b = v.lifted::<Interval>().get();
        assert!(holds_a_unit(b), "{b:?}");
        assert!(
            (b.x.hi() - b.x.lo()).max(b.y.hi() - b.y.lo()) <= 4.0 * f64::EPSILON,
            "{b:?}"
        );
        assert!(b.x.lo() <= v.get().x && v.get().x <= b.x.hi() || (b.x.lo() - v.get().x).abs() < 1e-15);
        let d = v.lifted::<Dual<f64>>().get();
        assert_eq!((d.x.value.to_bits(), d.x.deriv), (v.get().x.to_bits(), 0.0));
        let di = v.lifted::<Dual<Interval>>().get();
        assert!(holds_a_unit(Vec2::new(di.x.value, di.y.value)));
    }
    let p = UnitVec2::<f64>::of_angle(f64::NAN);
    let b = p.lifted::<Interval>().get();
    println!("a poisoned unit lifted to Interval: {b:?}");
    assert!(poison_box(b));
    // The frame turned onto a lifted direction holds a rotation's column.
    let u = UnitVec2::<f64>::normalized(Vec2::new(3.0, 1.0)).lifted::<Interval>();
    let c = RigidMotion::<Interval>::identity().spun_onto(u).u().get();
    let g = c.x.powi(2) + c.y.powi(2) + c.z.powi(2);
    assert!(Bounds::lo(g) <= 1.0 && 1.0 <= Bounds::hi(g));
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

fn unit_at_sym(build: impl FnOnce() -> UnitVec2<Sym<f64>>) -> String {
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let (out, counts) = with_session(budget(), || {
        let v = build().get();
        let g = v.x.powi(2) + v.y.powi(2) - Sym::from_f64(1.0);
        geom_core::k_stats::decide("review_unit_vec2", Margin::of(g), band)
    });
    match out {
        Ok(Sign::Zero) if counts.symbolic >= 1 => "proven".to_owned(),
        Ok(s) => format!("numeric {s:?} (symbolic {})", counts.symbolic),
        Err(e) => format!("refused {:?}", e.margin),
    }
}

fn param(name: &str, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// **At `Sym<f64>` every maker's `x² + y² = 1` is an identity the tier
/// proves**, the reflection at its prescale included.
#[test]
fn d4_every_maker_is_a_unit_as_a_form() {
    let rows: Vec<(&str, String)> = vec![
        ("of_angle(θ)", unit_at_sym(|| UnitVec2::of_angle(param("theta", 0.7)))),
        (
            "normalized(a, b)",
            unit_at_sym(|| UnitVec2::normalized(Vec2::new(param("a", 3.0), param("b", 1.0)))),
        ),
        (
            "of_angle(θ).turned_by(of_angle(φ))",
            unit_at_sym(|| {
                UnitVec2::of_angle(param("theta", 0.7)).turned_by(UnitVec2::of_angle(param("phi", 0.2)))
            }),
        ),
        (
            "of_angle(θ).reflected_across(a, b)",
            unit_at_sym(|| {
                UnitVec2::of_angle(param("theta", 0.7))
                    .reflected_across(Vec2::new(param("a", 3.0), param("b", 1.0)))
            }),
        ),
        (
            "from_chord_radials(a→b, x)",
            unit_at_sym(|| {
                Arc2::from_chord_radials(
                    Point2::new(param("ax", 0.0), param("ay", 0.0)),
                    Point2::new(param("bx", 3.0), param("by", 1.0)),
                    param("x", 0.4),
                    ArcSweep::Ccw,
                )
                .1[0]
            }),
        ),
        (
            "radial_from(exact_x, s)",
            unit_at_sym(|| {
                Arc2 {
                    centre: Point2::new(param("cx", 0.0), param("cy", 0.0)),
                    radius: param("r", 2.0),
                    sweep: param("sweep", 1.3),
                }
                .radial_from(UnitVec2::exact_x(), param("s", 0.4))
            }),
        ),
    ];
    for (what, how) in &rows {
        println!("{what}: {how}");
        assert_eq!(how, "proven", "{what}");
    }
}
