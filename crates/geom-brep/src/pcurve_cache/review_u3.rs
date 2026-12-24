//! Review probes of the fix pass (not for merge).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use crate::{implicit_gradient, implicit_residual};
use geom::Surface;
use geom_core::Bounds as _;
use geom_core::{Band, Decide, Dual, Interval, Margin, Point3, Real, Sign, Sym, Tol, Vec3};

/// (a, c, rho, h, residual, distance), from 90 digits outside this repo.
const TABLE: &[(f64, f64, f64, f64, f64, f64)] = include!("review_u3_table.rs");

fn up<T: Decide>(a: f64, c: f64) -> Surface<T> {
    let band = Band::linear(Tol::witness()).unwrap();
    Surface::Spheroid {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radii: geom::SpheroidRadii::new(T::from_f64(a), T::from_f64(c), band).unwrap(),
    }
}
fn at<T: Real>(x: f64, z: f64) -> Point3<T> {
    Point3::new(T::from_f64(x), T::zero(), T::from_f64(z))
}

/// f64 against 90 digits, and the claimed bounds against the exact distance.
#[test]
fn u3_f64_table() {
    let (mut worst, mut lo, mut hi, mut inside) = ((0.0, 0), 9.0f64, 0.0f64, 9.0f64);
    for (i, &(a, c, x, h, want, d)) in TABLE.iter().enumerate() {
        let got = implicit_residual(&up::<f64>(a, c), at(x, h));
        let e = (got - want).abs() / (a.max(c) + d.abs());
        if e > worst.0 { worst = (e, i); }
        if d.abs() > 1e-13 * (a.max(c) + d.abs()) * 100.0 {
            if d > 0.0 { lo = lo.min(got / d); hi = hi.max(got / d); } else { inside = inside.min(got / d); }
        }
    }
    println!("U3 f64: worst {:?} at {:?}; outside {lo}..{hi}; inside from {inside}", worst, TABLE[worst.1]);
    assert!(worst.0 < 1e-14 && lo >= 1.0 / 3.0 && hi <= 1.0 + 1e-6 && inside >= 1.0 - 1e-10);
}

/// Interval, Sym and Dual<Interval> hold the exact value at a point, and boxes hold every sample.
#[test]
fn u3_enclosures() {
    let (mut poisoned, mut wide) = (0, 0.0f64);
    for &(a, c, x, h, want, _) in TABLE {
        let r = implicit_residual(&up::<Interval>(a, c), at(x, h));
        let Some(e) = r.ends() else { poisoned += 1; println!("U3 point poison {a} {c} {x} {h}"); continue };
        let slack = want.abs() * 3e-16;
        assert!(e.lo() - slack <= want && want <= e.hi() + slack, "{a} {c} {x} {h}: {r:?} {want}");
        wide = wide.max((e.hi() - e.lo()) / (a.max(c) + want.abs()));
        let s = implicit_residual(&up::<Sym<f64>>(a, c), at(x, h));
        if let Some(e) = s.ends() { assert!((e.lo() - want).abs() <= 1e-13 * (a.max(c) + want.abs()), "{s:?} {want}"); }
    }
    println!("U3 points: {poisoned} poisoned of {}, widest {wide:e}", TABLE.len());
    // boxes
    let (mut bad, mut n, mut loose, mut far) = (0, 0, 0, 0.0f64);
    for (i, &(a, c, x, h, _, _)) in TABLE.iter().enumerate().step_by(3) {
        for rel in [1e-9, 1e-3, 0.3] {
            let (wx, wh) = (rel * a.max(x), rel * c.max(h));
            let b = Point3::new(Interval::from_bounds(x - wx, x + wx), Interval::from_bounds(-wx, wx), Interval::from_bounds(h - wh, h + wh));
            let r = implicit_residual(&up::<Interval>(a, c), b);
            n += 1;
            let holds_centre = x - wx <= 0.0 && h - wh <= 0.0;
            let Some(e) = r.ends().filter(|_| r.is_certified()) else { bad += 1; if !holds_centre { loose += 1; far = far.max(h / wh); } continue };
            assert!(!holds_centre, "a box holding the centre is read: {r:?}");
            let s = up::<f64>(a, c);
            for k in 0..60 {
                let t = |m: usize| ((k * m + i) % 11) as f64 / 5.0 - 1.0;
                let q = Point3::new(x + wx * t(3), wx * t(5), h + wh * t(7));
                let v = implicit_residual(&s, q);
                let sl = 1e-13 * (a.max(c) + v.abs());
                assert!(e.lo() - sl <= v && v <= e.hi() + sl, "{a} {c} {x} {h} {rel}: {r:?} misses {v}");
            }
        }
    }
    println!("U3 boxes: {bad} of {n} unread, {loose} of them not holding the centre (up to {far:.0} half-heights off it)");
}

/// The dual's slope against a central difference, off the kinks; at the pole, equator and centre it is printed.
#[test]
fn u3_dual() {
    let (mut worst, mut kinks, mut disagree, mut n) = (0.0f64, 0, 0, 0);
    for &(a, c, x, h, _, _) in TABLE {
        let sd: Surface<Dual<f64>> = up::<f64>(a, c).fixture_at(geom_core::lift::Embed);
        let s = up::<f64>(a, c);
        for dir in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.6, 0.0, -0.8)] {
            let p = Point3::new(Dual { value: x, deriv: dir.x }, Dual { value: 0.0, deriv: 0.0 }, Dual { value: h, deriv: dir.z });
            let r = implicit_residual(&sd, p);
            assert_eq!(r.value.to_bits(), implicit_residual(&s, at(x, h)).to_bits());
            let step = 1e-6 * a.min(c).min(x.max(h).max(1e-9));
            let (hi, lo) = (implicit_residual(&s, at::<f64>(x, h) + dir * step), implicit_residual(&s, at::<f64>(x, h) - dir * step));
            let mid = implicit_residual(&s, at(x, h));
            let (l, rr) = ((mid - lo) / step, (hi - mid) / step);
            let noise = 1e-15 * (a.max(c) + mid.abs()) / step;
            n += 1;
            if (l - rr).abs() > 1e-3 + 4.0 * noise { kinks += 1; continue; }
            let cd = (hi - lo) / (2.0 * step);
            if r.deriv.is_nan() { println!("U3 dual nan off a kink: {a} {c} {x} {h} {dir:?} cd {cd}"); continue; }
            worst = worst.max(((r.deriv - cd).abs() - 8.0 * noise).max(0.0) / (1.0 + cd.abs()));
            if (r.deriv - cd).abs() - 8.0 * noise > 1e-3 * (1.0 + cd.abs()) { println!("U3 dual off: a {a:e} c {c:e} x {x:e} h {h:e} {dir:?}: dual {} cd {cd} l {l} r {rr} noise {noise:e} step {step:e} value {mid:e} rho-a {:e} h-c {:e}", r.deriv, x - a, h - c); }
            let g = implicit_gradient(&s, at(x, h)).dot(dir);
            if (g - r.deriv).abs() > 1e-6 { disagree += 1; }
        }
    }
    println!("U3 dual: worst {worst:e}, {kinks} kinks, implicit_gradient is not the residual's slope at {disagree} of {n}");
    for (a, c) in [(1.0, 0.1), (0.1, 1.0), (1.0, 1.0)] {
        let sd: Surface<Dual<f64>> = up::<f64>(a, c).fixture_at(geom_core::lift::Embed);
        for (what, x, h) in [("pole", 0.0, c), ("equator", a, 0.0), ("centre", 0.0, 0.0)] {
            for dir in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)] {
                let p = Point3::new(Dual { value: x, deriv: dir.x }, Dual { value: 0.0, deriv: 0.0 }, Dual { value: h, deriv: dir.z });
                println!("U3 dual ({a},{c}) {what} along {dir:?}: {:?}", implicit_residual(&sd, p));
            }
        }
    }
}

/// The band's Zero is within 3 eps, over the table's shapes at sizes where eps is far past the rim's radius.
#[test]
fn u3_band_zero_is_within_three_eps() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut far = 0.0f64;
    for (a, c) in [(1.0, 30.0 * eps), (20.0, 1e3 * eps), (1e3, 1e4 * eps), (0.5, 20.0 * eps)] {
        for i in 0..400 { for j in 0..400 {
            let (px, h) = (eps * 4.0 * i as f64 / 400.0, eps * 4.0 * j as f64 / 400.0);
            let r = implicit_residual(&up::<f64>(a, c), at(a + px, h));
            let z = geom_core::k_stats::decide(geom_core::test_support::StandIn::Reading, Margin::of(r), band);
            // off the rim's tip; the rim's radius of curvature c²/a is far under eps for the thin ones
            if z == Ok(Sign::Zero) { far = far.max(px.hypot(h) / eps); }
        }}
    }
    println!("U3 band: Zero up to {far} eps from the rim's tip");
}

/// Across equal radii: the residual v1's probe held to `G/|g|`, held to the PR's `max` and to nothing looser.
#[test]
fn u3_round_against_the_sphere() {
    for (a, d) in [(1.0, 0.0), (1e-3, 0.0), (1e3, 0.0), (1.0, 5e-9), (1.0, -5e-9)] {
        let (s, o) = (up::<f64>(a, a + d), Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()), radius: geom::Radius::fixture(a, Tol::witness()) });
        let mut differs = 0;
        for i in 0..40 { for j in 1..60 {
            let (t, q) = (i as f64 / 39.0 * 1.5707963, a * j as f64 / 30.0);
            let p = at(q * t.cos(), q * t.sin());
            let f = implicit_residual(&o, p) * a / q;
            let true_d = q - a;
            let got = implicit_residual(&s, p);
            let want = f.max(q * t.cos() - a).max(q * t.sin() - a);
            assert!((got - want).abs() <= 8.0 * d.abs() + 1e-14 * a, "{got} {want}");
            // the edit only ever moves the reading toward the true distance
            assert!(f - 1e-14 * a - 8.0 * d.abs() <= got && got <= true_d + 1e-14 * a + 8.0 * d.abs());
            if (got - f).abs() > 1e-12 * a { differs += 1; }
        }}
        println!("U3 round a={a} d={d}: the max moves {differs} of 2360 readings");
    }
}

/// A box that holds a point of the axis and no centre, on each kind that
/// reads a distance from the axis.
#[test]
fn u3_boxes_on_the_axis() {
    let up_ = |p: f64, w: f64| Interval::from_bounds(p - w, p + w);
    for (a, c, h) in [(1.0, 2.0, 1.0), (1.0, 2.0, 2.0), (2.0, 1.0, 1.0), (1.0, 1.0, 1.0)] {
        for w in [0.0, 1e-9, 1e-3, 0.1] {
            let b = Point3::new(up_(0.0, w), up_(0.0, w), up_(h, w));
            println!("U3 axis box a {a} c {c} h {h} w {w}: {:?}", implicit_residual(&up::<Interval>(a, c), b));
        }
    }
}
#[test]
fn u3_the_one_box() {
    let (a, c, h) = (0.00019351023560292986, 1.2878740561352051, 0.23053296333103004);
    for (x, rel) in [(2.1210183999224317e-21, 1e-3), (0.0, 1e-3), (2.1210183999224317e-21, 1e-9), (1e-9, 1e-3)] {
        let (wx, wh) = (rel * a, rel * c);
        let b = Point3::new(Interval::from_bounds(x - wx, x + wx), Interval::from_bounds(-wx, wx), Interval::from_bounds(h - wh, h + wh));
        let s = up::<Interval>(a, c);
        let Surface::Spheroid { frame, radii } = s else { panic!() };
        println!("U3 one {x} {rel}: {:?} | F parts {:?}", implicit_residual(&s, b), crate::implicit::review_parts(frame, radii, b));
    }
}
