//! Reviewer probes for `UnitVec2` (BOXFINISH unit-vec2 review 2): each
//! row states what it shows; a row that passes demonstrates a finding.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::print_stdout)]

use geom_core::{Arc2, Bounds, Interval, Point2, Real, RigidMotion, UnitVec2, Vec2};

/// **`map_scalar`'s closure is any closure**: within one witness kind
/// it is carried verbatim, so a caller outside `geom-core` writes a
/// direction of length two, or zero, from a unit.
#[test]
fn p1_map_scalar_within_a_kind_carries_a_stretch() {
    let u = UnitVec2::<f64>::exact_x();
    let stretched = u.map_scalar(|x| 2.0 * x);
    let zeroed = u.map_scalar(|_| 0.0);
    println!("stretched {:?} zeroed {:?}", stretched.get(), zeroed.get());
    assert_eq!(stretched.get().norm(), 2.0, "a UnitVec2 of length two");
    assert_eq!(zeroed.get().norm(), 0.0, "a UnitVec2 of length zero");
    // Interval -> Interval is the same kind: carried.
    let ui = UnitVec2::<Interval>::exact_y();
    let si = ui.map_scalar(|x| x * Interval::from_f64(3.0));
    println!("interval stretched {:?}", si.get());
    assert!(si.get().y.lo() >= 3.0, "a UnitVec2<Interval> holding no unit");
    // What the doors make of it.
    let arc = Arc2 {
        centre: Point2::new(0.0, 0.0),
        radius: 1.0,
        sweep: 1.0,
    };
    let landed = arc.on_radial(stretched);
    println!("on_radial of the stretched radial: {landed:?}");
    let frame = RigidMotion::<f64>::identity().spun_onto(stretched);
    println!("spun_onto f64: u = {:?}", frame.u().get());
    let framei = RigidMotion::<Interval>::identity().spun_onto(si);
    println!(
        "spun_onto Interval: u = {:?} rounding = {:?}",
        framei.u().get(),
        framei.rounding()
    );
}

/// **`f64` into `Sym<f64>` and `Dual` is carried, not refused**: the
/// module docs say there is no read; the code carries the rounded pair,
/// whose squared length is not one.
#[test]
fn p2_map_scalar_carries_f64_into_sym_and_dual() {
    use geom_core::{Dual64, Sym};
    let v = UnitVec2::<f64>::normalized(Vec2::new(3.0, 1.0));
    let s = v.map_scalar(<Sym<f64> as Real>::from_f64);
    let d = v.map_scalar(<Dual64 as Real>::from_f64);
    let g = v.get().x * v.get().x + v.get().y * v.get().y - 1.0;
    println!("gram at f64 (plain) {g:e}; sym {:?}; dual {:?}", s.get().x, d.get().x);
}

/// **`reflected_across` at a short but nonzero `d`**: `d·d` underflows
/// and the image is not a unit; at a long `d` it overflows and the image
/// is `−u`, a unit pointing the wrong way.
#[test]
fn p3_reflected_across_at_the_format_edges() {
    let u = UnitVec2::<f64>::exact_x();
    let short = u.reflected_across(Vec2::new(1e-170, 1e-170)).get();
    let long = u.reflected_across(Vec2::new(1e170, 1e170)).get();
    let mid = u.reflected_across(Vec2::new(1.0, 1.0)).get();
    println!("short {short:?} long {long:?} mid {mid:?}");
    assert!(!(short.norm() - 1.0).abs().lt(&1e-12), "short d: not a unit");
    assert!((long.x + 1.0).abs() < 1e-12, "long d: -u, not the reflection (0, 1)");
}

/// **`normalized` at the format edges** and **`new` over a box that
/// holds zero**.
#[test]
fn p4_normalized_and_new_at_the_edges() {
    for v in [
        Vec2::new(1e-310, 0.0),
        Vec2::new(1e300, 1e300),
        Vec2::new(f64::MAX, f64::MAX),
        Vec2::new(5e-324, 5e-324),
    ] {
        let u = UnitVec2::normalized(v).get();
        println!("normalized {v:?} -> {u:?} |u|-1 = {:e}", u.norm() - 1.0);
        assert!((u.norm() - 1.0).abs() < 1e-15, "{v:?}");
    }
    let band = geom_core::Band::new(1e-9, 1e-6).expect("band");
    let z = Vec2::new(Interval::from_bounds(-1.0, 1.0), Interval::from_f64(0.0));
    let r = UnitVec2::new(z, "review_probe", band);
    println!("new over a box holding zero: {:?}", r.map(|u| u.get()));
    assert!(r.is_err(), "a box holding zero is refused");
    let ok = UnitVec2::new(Vec2::new(Interval::from_bounds(2.9, 3.1), Interval::from_f64(4.0)), "review_probe", band);
    println!("new over a box off zero: {:?}", ok.map(|u| u.get()));
}

/// **`from_chord_radials` (through `Arc2::from_chord`'s public twin) at
/// the edges of `x`**: zero, both turns, huge.
#[test]
fn p5_chord_radials_at_the_edges() {
    use geom_core::ArcSweep;
    let (a, b) = (Point2::new(0.0, 0.0), Point2::new(2.0, 0.0));
    for x in [0.0, 1e-300, 0.5, -0.5, 1.0, 1e150, 1e160, f64::NAN] {
        for turn in [ArcSweep::Ccw, ArcSweep::Cw] {
            let (_, [ra, rb]) = Arc2::from_chord_radials(a, b, x, turn);
            println!(
                "x {x:e} {turn:?}: |ra|-1 {:e} |rb|-1 {:e}",
                ra.get().norm() - 1.0,
                rb.get().norm() - 1.0
            );
        }
    }
}

/// **`radial_from` outside `[0, 1]` and past a turn.**
#[test]
fn p6_radial_from_outside_the_unit_fraction() {
    let arc = Arc2 {
        centre: Point2::new(0.0, 0.0),
        radius: 1.0,
        sweep: 7.0,
    };
    let r0 = UnitVec2::<f64>::of_angle(0.3);
    for s in [-3.0, -1.0, 0.5, 2.0, 1e6] {
        let r = arc.radial_from(r0, s).get();
        let want = 0.3 + s * 7.0;
        println!("s {s}: |r|-1 {:e}  angle err {:e}", r.norm() - 1.0, (r.y.atan2(r.x) - want.sin().atan2(want.cos())).abs());
    }
}

/// **A small stretch through `map_scalar` reaches a stored frame**: at
/// `Interval` the frame mint's rounding reads zero (an enclosure scalar),
/// so a `u` that holds no unit is stored as a rotation.
#[test]
fn p1b_a_small_stretch_is_stored_as_a_frame() {
    for k in [1e-15, 1e-12, 1e-9] {
        let s = UnitVec2::<Interval>::exact_x().map_scalar(|x| x * Interval::from_f64(1.0 + k));
        let f = RigidMotion::<Interval>::identity().spun_onto(s);
        let u = f.u().get();
        println!("Interval k {k:e}: u.x {:?} rounding {:?}", u.x, f.rounding());
        let s64 = UnitVec2::<f64>::exact_x().map_scalar(|x| x * (1.0 + k));
        let f64f = RigidMotion::<f64>::identity().spun_onto(s64);
        println!("f64 k {k:e}: u.x {:e} rounding {:?}", f64f.u().get().x - 1.0, f64f.rounding());
    }
}
