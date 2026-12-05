//! Reviewer probes of `UnitVec2` (PR 8364 at `da2c4afca8`): each maker
//! at the edges of each scalar, the `map_scalar` closure, and what the
//! symbolic tier can prove of a direction's squared length.
//!
//! Every row prints what it read (`--nocapture`) and asserts the reading
//! as it stands on the reviewed head, so a row that goes red says the
//! behaviour moved, not that it was right before.

use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{
    Arc2, ArcSweep, Band, Bounds, Interval, Margin, Point2, Real, RigidMotion, Sign, Sym, UnitVec2,
    Vec2,
};

fn gram(v: Vec2<f64>) -> f64 {
    v.x * v.x + v.y * v.y - 1.0
}

fn is_unit(v: Vec2<f64>) -> bool {
    gram(v).abs() <= 8.0 * f64::EPSILON
}

fn iv(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo, hi)
}

/// Whether the box holds a point at distance one (to a rounding of the
/// plain test: this is a probe, not a proof).
fn holds_a_unit(v: Vec2<Interval>) -> bool {
    let near = |i: Interval| {
        if i.lo() <= 0.0 && 0.0 <= i.hi() {
            0.0
        } else {
            i.lo().abs().min(i.hi().abs())
        }
    };
    let far = |i: Interval| i.lo().abs().max(i.hi().abs());
    let (n, f) = (
        near(v.x).powi(2) + near(v.y).powi(2),
        far(v.x).powi(2) + far(v.y).powi(2),
    );
    n <= 1.0 && 1.0 <= f
}

fn width(v: Vec2<Interval>) -> f64 {
    (v.x.hi() - v.x.lo()).max(v.y.hi() - v.y.lo())
}

/// **`reflected_across` at `f64` answers a WRONG unit for a long `d`**:
/// `d·d` overflows, the quotient is zero, and the image is `−u` whatever
/// `d`'s direction. A unit, so the type's claim holds, and not the
/// reflection, so the maker's does not.
#[test]
fn p1_reflected_across_a_long_d_is_minus_u_not_the_reflection() {
    let u = UnitVec2::<f64>::exact_x();
    // Across the diagonal, +x reflects to +y at any length of `d`.
    let short = u.reflected_across(Vec2::new(1.0, 1.0)).get();
    assert_eq!((short.x, short.y), (0.0, 1.0));
    let long = u.reflected_across(Vec2::new(1e160, 1e160)).get();
    println!("reflected across (1e160, 1e160): {long:?} (the reflection is (0, 1))");
    assert!(is_unit(long), "still a unit");
    assert_eq!(
        (long.x, long.y),
        (-1.0, 0.0),
        "the overflowed d·d answers −u, silently"
    );
    // A short `d`: `d·d` underflows to zero and the image is not finite.
    let tiny = u.reflected_across(Vec2::new(1e-170, 1e-170)).get();
    println!("reflected across (1e-170, 1e-170): {tiny:?}");
    assert!(!tiny.x.is_finite() || !tiny.y.is_finite());
    assert!(
        !(tiny.x.is_nan() && tiny.y.is_nan()),
        "an infinity, not the NaN poison `normalized` answers at zero"
    );
}

/// **`from_chord_radials` reads the chord's length with no prescale**,
/// so a chord past `1e154` gives ZERO radials (a `UnitVec2` holding
/// `(0, 0)`) and one under `1e-162` gives non-finite ones;
/// `normalized` of the same chord is a unit at both.
#[test]
fn p1_from_chord_radials_on_a_long_or_short_chord() {
    let a = Point2::new(0.0, 0.0);
    for (b, what) in [
        (Point2::new(1e160, 1e160), "long"),
        (Point2::new(1e-170, 1e-170), "short"),
    ] {
        let (arc, [ra, rb]) = Arc2::from_chord_radials(a, b, 0.5, ArcSweep::Ccw);
        let n = UnitVec2::normalized(b - a).get();
        println!(
            "{what} chord: radials {:?} {:?}, radius {}, normalized(chord) {n:?}",
            ra.get(),
            rb.get(),
            arc.radius
        );
        assert!(is_unit(n), "{what}: normalized holds a unit there");
        assert!(
            !is_unit(ra.get()) && !is_unit(rb.get()),
            "{what}: the identity maker's value is no unit"
        );
    }
    let (_, [ra, _]) = Arc2::from_chord_radials(a, Point2::new(1e160, 1e160), 0.5, ArcSweep::Ccw);
    assert_eq!(
        (ra.get().x, ra.get().y),
        (0.0, 0.0),
        "a long chord's radial is the zero vector, typed a unit"
    );
    // In range, at either sign of x and of the turn, and at x = 0: units.
    for x in [0.0, 1e-9, 0.5, -0.5, 1.0, 3.0, 1e154] {
        for turn in [ArcSweep::Ccw, ArcSweep::Cw] {
            let (_, r) = Arc2::from_chord_radials(a, Point2::new(3.0, 1.0), x, turn);
            for r in r {
                assert!(is_unit(r.get()), "x = {x}, {turn:?}: {:?}", r.get());
            }
        }
    }
    // A zero chord is NaN poison, as documented.
    let (_, [z, _]) = Arc2::from_chord_radials(a, a, 0.5, ArcSweep::Ccw);
    assert!(z.get().x.is_nan());
    // A bulge past the format: 1 + x² overflows.
    let (_, [h, _]) = Arc2::from_chord_radials(a, Point2::new(3.0, 1.0), 1e160, ArcSweep::Ccw);
    println!("x = 1e160: {:?}", h.get());
    assert!(!is_unit(h.get()));
}

/// The other makers at `f64` edges.
#[test]
fn p1_the_other_makers_at_f64_edges() {
    for v in [
        Vec2::new(1e200, 1e200),
        Vec2::new(1e-200, -1e-200),
        Vec2::new(5e-324, 0.0),
        Vec2::new(1.7e308, 1.7e308),
        Vec2::new(3.0, 1.0),
    ] {
        let u = UnitVec2::normalized(v).get();
        assert!(is_unit(u), "normalized({v:?}) = {u:?}");
        let (c, len) = UnitVec2::chord(v);
        assert!(is_unit(c.get()) && len > 0.0, "chord({v:?})");
    }
    for v in [
        Vec2::new(0.0, 0.0),
        Vec2::new(f64::INFINITY, 1.0),
        Vec2::new(f64::NAN, 1.0),
    ] {
        let u = UnitVec2::normalized(v).get();
        println!("normalized({v:?}) = {u:?}");
        assert!(!is_unit(u));
    }
    // An infinite component: not all-NaN.
    let inf = UnitVec2::normalized(Vec2::new(f64::INFINITY, 1.0)).get();
    println!("normalized(inf, 1) = {inf:?}");
    for theta in [0.0, 1e300, -7.5, core::f64::consts::PI] {
        assert!(is_unit(UnitVec2::<f64>::of_angle(theta).get()), "{theta}");
    }
    assert!(UnitVec2::<f64>::of_angle(f64::INFINITY).get().x.is_nan());
    // radial_from outside [0, 1] and past a turn.
    let arc = Arc2 {
        centre: Point2::new(7.0, -3.0),
        radius: -2.5,
        sweep: 1.3,
    };
    let start = UnitVec2::normalized(Vec2::new(3.0, 1.0));
    for s in [-4.0, 0.0, 1.0, 2.5, 40.0, 1e17] {
        let r = arc.radial_from(start, s).get();
        assert!(is_unit(r), "radial_from at s = {s}: {r:?}");
        let want = start.turned_by(UnitVec2::of_angle(s * arc.sweep)).get();
        if s.abs() < 100.0 {
            assert!((r - want).norm() < 1e-13, "s = {s}: {r:?} against {want:?}");
        }
    }
    // The sensed axes keep a +0; the negated axis does not.
    let x = UnitVec2::<f64>::exact_x_sensed(ArcSweep::Cw).get();
    assert_eq!((x.x, x.y.to_bits()), (-1.0, 0.0f64.to_bits()));
    let n = (-UnitVec2::<f64>::exact_x()).get();
    assert_eq!(n.y.to_bits(), (-0.0f64).to_bits());
    // Drift: a unit turned a thousand times is still a unit to a few ulps?
    let step = UnitVec2::<f64>::of_angle(0.1);
    let mut u = UnitVec2::<f64>::exact_x();
    for _ in 0..1000 {
        u = u.turned_by(step);
    }
    println!("after 1000 turns: gram = {:e}", gram(u.get()));
    let mut r = UnitVec2::normalized(Vec2::new(3.0, 1.0));
    for k in 0..1000 {
        r = r.reflected_across(Vec2::new(1.0 + f64::from(k) * 0.01, 2.0));
    }
    println!("after 1000 reflections: gram = {:e}", gram(r.get()));
}

/// The deciding maker at edges.
#[test]
fn p1_the_deciding_maker_at_edges() {
    let band = Band::new(1e-9, 1e-6).unwrap();
    for v in [
        Vec2::new(f64::INFINITY, 0.0),
        Vec2::new(f64::NAN, 0.0),
        Vec2::new(1e-200, 0.0),
        Vec2::new(1e200, 1e200),
        Vec2::new(0.0, 0.0),
        Vec2::new(1e-8, 0.0),
    ] {
        let out = UnitVec2::new(v, "review_unit_vec2", band);
        println!("new({v:?}) = {:?}", out.as_ref().map(|u| u.get()));
        if let Ok(u) = out {
            assert!(is_unit(u.get()), "an accepted vector is a unit: {v:?}");
        }
    }
    // At Interval: a box that holds zero, a box off zero, a wide box.
    for v in [
        Vec2::new(iv(-1e-3, 1e-3), iv(-1e-3, 1e-3)),
        Vec2::new(iv(2.9, 3.1), iv(0.9, 1.1)),
        Vec2::new(iv(1e-7, 2e-7), iv(0.0, 0.0)),
    ] {
        let out = UnitVec2::new(v, "review_unit_vec2", band);
        println!("new({v:?}) = {:?}", out.as_ref().map(|u| u.get()));
        if let Ok(u) = out {
            assert!(holds_a_unit(u.get()), "an accepted box holds a unit");
        }
    }
}

/// Each maker over a box: holds a unit, and what a box holding zero
/// answers.
#[test]
fn p1_makers_over_boxes() {
    let u = UnitVec2::<Interval>::of_angle(iv(0.6, 0.8));
    assert!(holds_a_unit(u.get()));
    // normalized over a box that holds zero.
    let z = UnitVec2::normalized(Vec2::new(iv(-1.0, 1.0), iv(-1.0, 1.0))).get();
    println!("normalized over a box holding zero: {z:?}");
    // normalized over a box touching zero in one component only.
    let t = UnitVec2::normalized(Vec2::new(iv(-1.0, 1.0), iv(1.0, 2.0))).get();
    println!("normalized over x in [-1,1], y in [1,2]: {t:?}");
    assert!(holds_a_unit(t));
    // Every member's unit is inside: sample.
    for (x, y) in [(-1.0, 1.0), (1.0, 1.0), (0.0, 2.0), (1.0, 2.0), (-0.3, 1.7)] {
        let w = Vec2::new(x, y).normalize();
        assert!(
            t.x.lo() <= w.x && w.x <= t.x.hi() && t.y.lo() <= w.y && w.y <= t.y.hi(),
            "the unit of ({x}, {y}) is in the box"
        );
    }
    // reflected_across with a `d` box that holds zero.
    let r = u.reflected_across(Vec2::new(iv(-1.0, 1.0), iv(-1.0, 1.0))).get();
    println!("reflected across a box holding zero: {r:?}");
    let r = u.reflected_across(Vec2::new(iv(0.9, 1.1), iv(0.9, 1.1))).get();
    println!("reflected across a box off zero: {r:?} width {}", width(r));
    assert!(holds_a_unit(r));
    // The box is not a tight one: a reflection over a 0.2-wide box of d.
    // Members: sample the reflections and check enclosure.
    for (dx, dy, th) in [(0.9, 1.1, 0.6), (1.1, 0.9, 0.8), (1.0, 1.0, 0.7)] {
        let img = UnitVec2::<f64>::of_angle(th)
            .reflected_across(Vec2::new(dx, dy))
            .get();
        assert!(
            r.x.lo() <= img.x && img.x <= r.x.hi() && r.y.lo() <= img.y && img.y <= r.y.hi(),
            "a member's reflection is in the box"
        );
    }
    // from_chord_radials over a box on x that holds zero.
    let p = |x: f64, y: f64| Point2::new(iv(x, x), iv(y, y));
    let (_, [ra, rb]) =
        Arc2::from_chord_radials(p(0.0, 0.0), p(3.0, 1.0), iv(-0.1, 0.1), ArcSweep::Ccw);
    println!("chord radials over x in [-0.1, 0.1]: {:?} {:?}", ra.get(), rb.get());
    assert!(holds_a_unit(ra.get()) && holds_a_unit(rb.get()));
    // radial_from over a wide box on s.
    let arc = Arc2 {
        centre: p(0.0, 0.0),
        radius: iv(1.0, 1.0),
        sweep: iv(1.2, 1.4),
    };
    let r = arc.radial_from(UnitVec2::exact_x(), iv(-0.5, 2.5)).get();
    assert!(holds_a_unit(r), "{r:?}");
}

/// **`map_scalar`'s closure is taken on trust**: within a kind it
/// stores whatever the closure returns, so a caller outside
/// `geom-core` writes a `UnitVec2` of any two numbers.
#[test]
fn p2_map_scalar_stores_what_its_closure_returns() {
    let u = UnitVec2::<f64>::normalized(Vec2::new(3.0, 4.0));
    let stretched = u.map_scalar(|x| 5.0 * x).get();
    println!("map_scalar(|x| 5x): {stretched:?}");
    assert_eq!((stretched.x, stretched.y), (3.0, 4.0), "a director of length 5");
    let zero = u.map_scalar(|_| 0.0_f64).get();
    assert_eq!((zero.x, zero.y), (0.0, 0.0), "the zero vector, typed a unit");
    // Any two numbers: a stateful closure writes each component.
    let k = core::cell::Cell::new(0);
    let any = u
        .map_scalar(|_| {
            k.set(k.get() + 1);
            if k.get() == 1 { 7.0_f64 } else { -2.0 }
        })
        .get();
    assert_eq!((any.x, any.y), (7.0, -2.0), "two numbers on trust");
    // And a frame turned onto it, with no arithmetic taken on it:
    let frame = RigidMotion::<f64>::identity().spun_onto(u.map_scalar(|x| x * (1.0 + 1e-9)));
    let uu = frame.u().get();
    println!(
        "spun_onto a direction stretched by 1e-9: |u|² − 1 = {:e}",
        uu.x * uu.x + uu.y * uu.y + uu.z * uu.z - 1.0
    );
    // Interval to Interval is one kind too: a box that holds no unit.
    let b = UnitVec2::<Interval>::exact_x().map_scalar(|i| i * iv(2.0, 2.0)).get();
    assert!(!holds_a_unit(b), "a carried box that holds no unit: {b:?}");
    // Across kinds from f64 the enclosure re-normalizes a small stretch
    // (a unit, the closure's lie absorbed) and poisons a large one.
    let small = u.map_scalar(|x| Interval::from_f64(1.1 * x)).get();
    println!("f64 → Interval through |x| 1.1x: {small:?}");
    assert!(holds_a_unit(small));
    let large = u.map_scalar(|x| Interval::from_f64(5.0 * x)).get();
    println!("f64 → Interval through |x| 5x: {large:?}");
    assert!(large.x.lo().is_nan());
    // Interval to Sym<Interval> is ONE kind (both exact): carried, no
    // assertion. So is f64 to Sym<f64>, where the carried pair is two
    // literals.
    let lifted = UnitVec2::<Interval>::of_angle(iv(0.6, 0.8)).map_scalar(Sym::<Interval>::opaque);
    let _ = lifted.get();
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

/// How the tier answers `x² + y² − 1` for a direction built in a fresh
/// session.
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

/// **At `Sym<f64>`, which makers' `x² + y² = 1` is an identity the tier
/// proves, and whether a direction carried from `f64` is one.**
#[test]
fn p3_which_directions_are_units_as_forms() {
    let rows: Vec<(&str, String)> = vec![
        ("exact_x", unit_at_sym(UnitVec2::exact_x)),
        (
            "of_angle(θ)",
            unit_at_sym(|| UnitVec2::of_angle(param("theta", 0.7))),
        ),
        (
            "normalized(a, b)",
            unit_at_sym(|| UnitVec2::normalized(Vec2::new(param("a", 3.0), param("b", 1.0)))),
        ),
        (
            "normalized of literals (3, 1)",
            unit_at_sym(|| {
                UnitVec2::normalized(Vec2::new(Sym::from_f64(3.0), Sym::from_f64(1.0)))
            }),
        ),
        (
            "of_angle(θ).turned_by(of_angle(φ))",
            unit_at_sym(|| {
                UnitVec2::of_angle(param("theta", 0.7))
                    .turned_by(UnitVec2::of_angle(param("phi", 0.2)))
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
        (
            "an f64 normalized(3, 1) CARRIED to Sym<f64> by map_scalar",
            unit_at_sym(|| {
                UnitVec2::<f64>::normalized(Vec2::new(3.0, 1.0)).map_scalar(Sym::<f64>::from_f64)
            }),
        ),
        (
            "an f64 of_angle(0.7) CARRIED to Sym<f64> by map_scalar",
            unit_at_sym(|| UnitVec2::<f64>::of_angle(0.7).map_scalar(Sym::<f64>::from_f64)),
        ),
    ];
    for (what, how) in &rows {
        println!("{what}: {how}");
    }
    let carried = &rows[8].1;
    assert!(
        carried != "proven",
        "a carried f64 pair is not a unit as a form: {carried}"
    );
}

/// `f64 → Sym<Interval>` and `Sym<f64> → Sym<Interval>` have no read:
/// the debug assertion.
#[test]
#[should_panic(expected = "no read carries a direction into a lane")]
fn p3_f64_into_sym_interval_fails_the_debug_assertion() {
    let _ = UnitVec2::<f64>::normalized(Vec2::new(3.0, 1.0))
        .map_scalar(Sym::<Interval>::from_f64);
}

/// The frame `spun_onto` stores at `Interval` for a lifted direction
/// holds a rotation's first column.
#[test]
fn p5_spun_onto_a_lifted_direction_holds_a_unit_column() {
    let u = UnitVec2::<f64>::normalized(Vec2::new(3.0, 1.0)).map_scalar(Interval::from_f64);
    let frame = RigidMotion::<Interval>::identity().spun_onto(u);
    let c = frame.u().get();
    let g = c.x.powi(2) + c.y.powi(2) + c.z.powi(2);
    println!("the frame's u·u at Interval: {g:?}");
    assert!(Bounds::lo(g) <= 1.0 && 1.0 <= Bounds::hi(g));
    // And at f64 the frame's u is the direction, bit for bit.
    let v = UnitVec2::<f64>::normalized(Vec2::new(3.0, 1.0));
    let f = RigidMotion::<f64>::identity().spun_onto(v).u().get();
    assert_eq!(
        (f.x.to_bits(), f.y.to_bits()),
        (v.get().x.to_bits(), v.get().y.to_bits())
    );
}
