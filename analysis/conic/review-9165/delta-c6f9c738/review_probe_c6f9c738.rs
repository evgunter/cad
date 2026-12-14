//! REVIEW PROBE (review-9165): reviewer probes for PR 9165, printing, not asserting. `review_fuzz_dump` writes cases for `analysis/conic/review-9165/oracle.py` (mpmath). T5's REVIEW_GAP / REVIEW_NONOISE knobs and the old-vs-new call log need `analysis/conic/review-9165/instrument.patch`.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, clippy::expect_used, clippy::unwrap_used, dead_code)]

use super::{SectionFrame, SectionShape, conic_off_segment};
use crate::blend::surgery::piece_distance;
use geom::{Conic, Curve3, Frame};
use geom_core::{Point3, Size, UnitVec3, Vec3};
use std::io::Write;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        (self.range(lo.ln(), hi.ln())).exp()
    }
    fn sign(&mut self) -> f64 {
        if self.next() & 1 == 0 { 1.0 } else { -1.0 }
    }
}

fn h(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn hv(v: Vec3<f64>) -> String {
    format!("{} {} {}", h(v.x), h(v.y), h(v.z))
}
fn hp(v: Point3<f64>) -> String {
    format!("{} {} {}", h(v.x), h(v.y), h(v.z))
}

fn sections() -> [(SectionShape<f64>, (f64, f64)); 2] {
    let origin = Point3::new(0.0, 0.0, 0.0);
    let frame = Frame::new(origin, Vec3::unit_z(), Vec3::unit_x());
    [
        (SectionShape::Circle(geom::Circle::new(frame, Size::fixture(1.0))), (1.0, 1.0)),
        (
            SectionShape::Ellipse(geom::Ellipse::new(frame, Size::fixture(2.0), Size::fixture(1.0))),
            (2.0, 1.0),
        ),
    ]
}

fn make(arc: bool, s: Point3<f64>, phi: f64, a: f64, b: f64) -> Curve3<f64> {
    let z = Vec3::unit_z();
    let toward = Vec3::new(phi.cos(), phi.sin(), 0.0);
    let semi = (Size::fixture(a), Size::fixture(b));
    if arc {
        Curve3::ellipse_anchored(s, z, toward, semi).expect("anchored")
    } else {
        Curve3::ellipse(s, z, semi.0, semi.1, toward).expect("ellipse")
    }
}

/// Fuzz dump: REVIEW_DUMP=<path> REVIEW_N=<count> REVIEW_SEED=<seed>
#[test]
fn review_fuzz_dump() {
    let Ok(path) = std::env::var("REVIEW_DUMP") else { return };
    let n: usize = std::env::var("REVIEW_N").ok().and_then(|s| s.parse().ok()).unwrap_or(500);
    let seed: u64 = std::env::var("REVIEW_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9165_1234_5678);
    let maxa: f64 = std::env::var("REVIEW_MAXA").ok().and_then(|s| s.parse().ok()).unwrap_or(1.7e6);
    let mut out = std::fs::File::create(path).unwrap();
    let mut r = Rng(seed);
    let _nz: Vec3<f64> = Vec3::unit_z();
    for i in 0..n {
        let arc = r.next() & 1 == 0;
        let a = r.log(1e-2, maxa);
        let b = a * r.range(0.2, 1.0);
        let sbox = if r.next() & 1 == 0 { 1.0 } else { 1.0e3 };
        let s = Point3::new(r.range(-sbox, sbox), r.range(-sbox, sbox), 0.125);
        let phi = if r.next() % 4 == 0 { 0.0 } else { r.range(-3.2, 3.2) };
        let curve = make(arc, s, phi, a, b);
        let k = curve.conic().unwrap();
        // window: arc length from 1e-3 m to whole turns, positioned near the anchor (arc) or anywhere
        let arclen = r.log(1e-3, 6.0 * a);
        let width = (arclen / a).min(7.0);
        let t_mid = if arc && r.next() % 3 != 0 { r.range(-2.0, 2.0) * width } else { r.range(-3.2, 3.2) };
        let frac = r.unit();
        let (mut t0, mut t1) = (t_mid - width * frac, t_mid + width * (1.0 - frac));
        if r.next() % 5 == 0 {
            core::mem::swap(&mut t0, &mut t1);
        }
        // point: off the curve at a parameter near/in the window, along the outward-ish direction
        let ts = if r.next() % 4 == 0 { r.range(-3.2, 3.2) } else { r.range(t0.min(t1) - 0.2 * width, t0.max(t1) + 0.2 * width) };
        let p = k.point_at(ts);
        let delta = if r.next() % 10 == 0 { 0.0 } else { r.sign() * r.log(1e-9, 10.0) };
        let (u, v) = (k.u_ref(), k.v_ref());
        // outward normal direction (b cos, a sin) in (u, v)
        let nrm = (u * (b * ts.cos()) + v * (a * ts.sin())).normalize();
        let c = p + nrm * delta;
        let (near, far) = piece_distance(&curve, (t0, t1), c).unwrap();
        let mut line = format!(
            "F {i} arc={} a={} b={} S={} u={} v={} t0={} t1={} c={} near={} far={}",
            arc as u8, h(a), h(b), hp(s), hv(u), hv(v), h(t0), h(t1), hp(c), h(near), h(far)
        );
        for (shape, _) in sections() {
            let section = SectionFrame { shape };
            let (lo, hi) = section.scaled_over(k, (t0, t1), c);
            line += &format!(" sc={} {}", h(lo), h(hi));
        }
        // a segment near c
        let psi = if r.next() % 3 == 0 {
            // tangent direction at ts
            let t = u * (-a * ts.sin()) + v * (b * ts.cos());
            t.y.atan2(t.x)
        } else {
            r.range(-3.2, 3.2)
        };
        let dir = Vec3::new(psi.cos(), psi.sin(), 0.0);
        let len = r.log(1e-3, 10.0);
        let s0 = if r.next() % 3 == 0 { 0.0 } else { -len * r.unit() };
        let seg = geom::Line { origin: c, dir: UnitVec3::held(dir) };
        let got = conic_off_segment(k, (t0, t1), (&Curve3::Line(seg), (s0, s0 + len))).unwrap();
        line += &format!(" dir={} s0={} s1={} seg={}", hv(seg.dir.get()), h(s0), h(s0 + len), h(got));
        writeln!(out, "{line}").unwrap();
    }
}

fn anchored(a: f64, s: Point3<f64>) -> Curve3<f64> {
    make(true, s, 0.0, a, 0.6 * a)
}

/// T1: the minimum off the expansion points (asymmetric window), arc-held.
#[test]
fn review_t1_asymmetric_window() {
    let near_pt = Point3::new(0.25, -0.5, 0.125);
    for a in [1.0e2, 1.0e4, 1.0e5, 1.0e6, 1.7e6] {
        for arclen in [1.0, 10.0, 100.0, 1000.0] {
            for (f0, f1) in [(-1.0, 1.0), (-0.3, 1.0), (-0.011, 1.0), (-1.0, 0.37)] {
                let b = 0.6 * a;
                let curve = anchored(a, near_pt);
                let w = arclen / b;
                for delta in [1.0e-3, -1.0e-3, 1.0e-6] {
                    let c = Point3::new(near_pt.x + delta, near_pt.y, near_pt.z);
                    let d = c.x - near_pt.x;
                    let (near, _far) = piece_distance(&curve, (f0 * w, f1 * w), c).unwrap();
                    let k = curve.conic().unwrap();
                    let sec = SectionFrame { shape: sections()[0].0 };
                    let (lo, _) = sec.scaled_over(k, (f0 * w, f1 * w), c);
                    println!(
                        "T1 a={a:e} arc={arclen} win=({f0},{f1}) delta={d:e}: near err {:e} rho_lo err {:e}",
                        d.abs() - near,
                        d.abs() - lo
                    );
                }
            }
        }
    }
}

/// T2: the old centre reading on an arc-held ellipse.
#[test]
fn review_t2_old_reading_arc_held() {
    let near_pt = Point3::new(0.25, -0.5, 0.125);
    for a in [1.0e2, 1.0e4, 1.0e5, 1.0e6, 1.7e6] {
        for delta in [1.0e-3, -1.0e-3] {
            let curve = anchored(a, near_pt);
            let k = curve.conic().unwrap();
            let c = Point3::new(near_pt.x + delta, near_pt.y, near_pt.z);
            let d = c.x - near_pt.x;
            let dist = (k.frame().origin() - c).norm();
            let old_near = (dist - k.speed_hi()).max(0.0);
            println!("T2 a={a:e} delta={d:e}: old near {old_near:e} overstates by {:e}", old_near - d.abs());
        }
    }
}

fn old_apart_seg(k: &dyn Conic<f64>, seg: &Curve3<f64>, span: (f64, f64)) -> f64 {
    let (o, outer, inner) = (k.frame().origin(), k.speed_hi(), k.speed_lo());
    let (near, far) = piece_distance(seg, span, o).unwrap();
    (near - outer).max(inner - far)
}

/// T3: centre-held, in-box: what the head loses that the base's reading gave.
#[test]
fn review_t3_centre_held_in_box() {
    let _nz: Vec3<f64> = Vec3::unit_z();
    // (a) end-on segment against a centre-held circle / ellipse at the origin
    for a in [0.5, 1.0, 10.0, 100.0, 500.0] {
        for delta in [1.0e-5, 1.0e-6, 1.0e-7, 3.0e-8, 1.0e-8, 1.0e-9, 1.0e-10] {
            for ell in [false, true] {
                let o = Point3::new(0.0, 0.0, 0.0);
                let curve = if ell {
                    Curve3::ellipse(o, Vec3::unit_z(), Size::fixture(a), Size::fixture(0.6 * a), Vec3::unit_x()).unwrap()
                } else {
                    Curve3::circle(o, Vec3::unit_z(), Size::fixture(a), Vec3::unit_x())
                };
                let k = curve.conic().unwrap();
                let c = Point3::new(a + delta, 0.0, 0.0);
                let d = c.x - a;
                let seg = Curve3::Line(geom::Line { origin: c, dir: UnitVec3::exact_x() });
                let span = (0.0, 0.25);
                let win = (-0.5, 0.5);
                let new = conic_off_segment(k, win, (&seg, span)).unwrap();
                let old = old_apart_seg(k, &seg, span);
                // tangent segment beside: across reading
                let segt = Curve3::Line(geom::Line { origin: c, dir: UnitVec3::exact_y() });
                let newt = conic_off_segment(k, win, (&segt, (-0.1, 0.1))).unwrap();
                let oldt = old_apart_seg(k, &segt, (-0.1, 0.1));
                println!(
                    "T3a {} a={a} delta={d:e}: end-on old {old:e} new {new:e} | beside old {oldt:e} new {newt:e}",
                    if ell { "ellipse" } else { "circle" }
                );
            }
        }
    }
    // (b) scaled_over: small section, the carrier a circle whose centre is R away
    for (minor, a) in [(2.0e-3, 0.5), (2.0e-3, 10.0), (2.0e-3, 500.0), (0.5, 500.0), (1.0e-2, 100.0)] {
        for delta in [1.0e-6, 1.0e-8, 1.0e-10] {
            let origin = Point3::new(0.0, 0.0, 0.0);
            let frame = Frame::new(origin, Vec3::unit_z(), Vec3::unit_x());
            let sec = SectionFrame { shape: SectionShape::Circle(geom::Circle::new(frame, Size::fixture(minor))) };
            // section centred at `center`; carrier circle radius a centred so its nearest point is minor+delta from center
            let center = Point3::new(0.0, 0.0, 0.0);
            let cc = Point3::new(minor + delta + a, 0.0, 0.0);
            let curve = Curve3::circle(cc, Vec3::unit_z(), Size::fixture(a), Vec3::unit_x());
            let k = curve.conic().unwrap();
            let truth = (cc.x - a) - minor;
            let win = (core::f64::consts::PI - 0.3, core::f64::consts::PI + 0.3);
            let new = sec.outside(&curve, win, center).unwrap();
            let old = minor * (sec.scaled(k.frame().origin() - center) - k.speed_hi() / minor - 1.0);
            println!("T3b minor={minor} a={a} truth={truth:e}: outside old {old:e} new {new:e}");
        }
    }
    // (c) lane's own measure: smallest a at which a centre-held ellipse near (delta 1e-3..) is below half
    for delta in [1.0e-3, 1.0e-5, 1.0e-7] {
        let mut a = 1.0e-2;
        let mut lost = None;
        let mut half = None;
        while a < 2.0e6 {
            let o = Point3::new(0.25, -0.5, 0.125);
            let curve = Curve3::ellipse(o, Vec3::unit_z(), Size::fixture(a), Size::fixture(0.6 * a), Vec3::unit_x()).unwrap();
            let c = Point3::new(o.x + a + delta, o.y, o.z);
            let d = (c.x - o.x) - a;
            let w = (1.0 / (0.6 * a)).min(0.5);
            let (near, _) = piece_distance(&curve, (-w, w), c).unwrap();
            if half.is_none() && near < 0.5 * d {
                half = Some(a);
            }
            if lost.is_none() && near == 0.0 {
                lost = Some(a);
            }
            a *= 1.2589254117941673;
        }
        println!("T3c delta={delta:e}: centre-held ellipse near first below half at a={half:?}, first zero at a={lost:?}");
    }
}

/// T4: straddle, end-on touch, crest-aligned end (timing).
#[test]
fn review_t4_segment_cases() {
    let _nz: Vec3<f64> = Vec3::unit_z();
    let o = Point3::new(0.0, 0.0, 0.0);
    let circle = Curve3::circle(o, Vec3::unit_z(), Size::fixture(1.0), Vec3::unit_x());
    let k = circle.conic().unwrap();
    // end-on touch: segment along x starting exactly on the circle at (1,0)
    let seg = Curve3::Line(geom::Line { origin: Point3::new(1.0, 0.0, 0.0), dir: UnitVec3::exact_x() });
    let t = std::time::Instant::now();
    let got = conic_off_segment(k, (-1.0, 1.0), (&seg, (0.0, 1.0))).unwrap();
    println!("T4 end-on touch: {got:e} (truth 0) in {:?}", t.elapsed());
    // segment crossing the circle
    let got = conic_off_segment(k, (-1.0, 1.0), (&seg, (-0.5, 0.5))).unwrap();
    println!("T4 crossing: {got:e} (truth 0)");
    // segment ending at the arc's own end point's foot (straddle at the window end)
    // crest-aligned: line y = 2, x from -3 to 1: the circle's reach along x ends exactly at the segment's end
    let seg2 = Curve3::Line(geom::Line { origin: Point3::new(0.0, 2.0, 0.0), dir: UnitVec3::exact_x() });
    for (name, span, win) in [
        ("crest at end s1=1", (-3.0, 1.0), (-1.0, 1.0)),
        ("crest at end s1=1 whole turn", (-3.0, 1.0), (0.0, core::f64::consts::TAU)),
        ("crest at start s0=1", (1.0, 3.0), (-1.0, 1.0)),
        ("generic", (-3.0, 0.3), (-1.0, 1.0)),
        ("tiny segment at crest", (1.0, 1.0 + 1e-9), (-1.0, 1.0)),
        ("point segment", (0.5, 0.5), (-1.0, 1.0)),
    ] {
        let t = std::time::Instant::now();
        let got = conic_off_segment(k, win, (&seg2, span)).unwrap();
        println!("T4 {name}: {got:e} in {:?}", t.elapsed());
    }
    // segment just past the end, diagonal: truth = distance from end to circle
    let dir = UnitVec3::held(Vec3::new(0.6, 0.8, 0.0));
    let e = Point3::new(1.3, 0.4, 0.0);
    let seg3 = Curve3::Line(geom::Line { origin: e, dir });
    let truth = (1.3f64 * 1.3 + 0.16).sqrt() - 1.0;
    let got = conic_off_segment(k, (-1.0, 1.0), (&seg3, (0.0, 2.0))).unwrap();
    println!("T4 diagonal from end: {got:e} truth {truth:e} err {:e}", truth - got);
    // reversed window / reversed span
    let got_r = conic_off_segment(k, (1.0, -1.0), (&seg3, (2.0, 0.0))).unwrap();
    println!("T4 reversed: {got_r:e}");
}

/// T5: does LEAST_GAP decide? unit-scale geometry, asymmetric windows, tiny clearances.
#[test]
fn review_t5_gap_decides() {
    let origin = Point3::new(0.0, 0.0, 0.0);
    let frame = Frame::new(origin, Vec3::unit_z(), Vec3::unit_x());
    let mut worst = 0.0f64;
    let mut lost = [0usize; 3];
    let mut total = 0usize;
    let mut r = Rng(0x55aa_1234);
    for _ in 0..400 {
        let minor = r.log(0.05, 0.5);
        let a = r.log(0.05, 0.5);
        let sec = SectionFrame { shape: SectionShape::Circle(geom::Circle::new(frame, Size::fixture(minor))) };
        for (j, truth_want) in [1.4e-11, 3.0e-11, 1.0e-8].into_iter().enumerate() {
            // carrier circle outside the section, nearest point at angle pi from its centre direction
            let cc = Point3::new(minor + truth_want + a, 0.0, 0.0);
            let truth = (cc.x - a) - minor;
            let curve = Curve3::circle(cc, Vec3::unit_z(), Size::fixture(a), Vec3::unit_x());
            let pi = core::f64::consts::PI;
            let win = (pi - r.range(0.01, 1.0), pi + r.range(0.01, 1.0));
            let new = sec.outside(&curve, win, origin).unwrap();
            worst = worst.max(truth - new);
            let escalate = if j == 2 { 1.0e-8 } else { 1.0e-11 };
            if truth >= escalate * 1.0000001 && new < escalate {
                lost[j] += 1;
            }
            total += 1;
            assert!(new <= truth + 1e-15, "overstated: {new:e} > {truth:e}");
        }
    }
    println!("T5 gap={:?} nonoise={}: worst shortfall {worst:e}; lost at truth 1e-10/3e-11 (esc 1e-11), 1e-8+ (esc 1e-8): {lost:?} of {} each", std::env::var("REVIEW_GAP").ok(), std::env::var("REVIEW_NONOISE").is_ok(), total / 3);
}

/// T6: Interval smoke and NaN window.
#[test]
fn review_t6_interval() {
    use geom_core::{Bounds, Interval, Real};
    let f = Interval::from_f64;
    let p = |x: f64, y: f64, z: f64| Point3::new(f(x), f(y), f(z));
    let near_pt = (0.25, -0.5, 0.125);
    for a in [1.0, 1.0e2, 1.0e4, 1.0e6] {
        for arc in [true, false] {
            let semi = (Size::fixture(f(a)), Size::fixture(f(0.6 * a)));
            let (z, x) = (Vec3::<Interval>::unit_z(), Vec3::<Interval>::unit_x());
            let s = p(near_pt.0, near_pt.1, near_pt.2);
            let (curve, vertex) = if arc {
                (Curve3::ellipse_anchored(s, z, x, semi).unwrap(), 0.0)
            } else {
                (Curve3::ellipse(s, z, semi.0, semi.1, x).unwrap(), a)
            };
            let delta = 1.0e-3;
            let cx = near_pt.0 + vertex + delta;
            let d = (cx - near_pt.0) - vertex;
            let c = p(cx, near_pt.1, near_pt.2);
            let w = (1.0 / (0.6 * a)).min(0.4);
            for (f0, f1) in [(-1.0, 1.0), (-0.3, 1.0)] {
                let (near, far) = piece_distance(&curve, (f(f0 * w), f(f1 * w)), c).unwrap();
                println!(
                    "T6 a={a:e} arc={arc} win=({f0},{f1}) truth {d:e}: near [{:e}, {:e}] (lo err {:e}) far [{:e}, {:e}]",
                    near.lo(), near.hi(), d - near.lo(), far.lo(), far.hi()
                );
            }
        }
    }
}

#[test]
fn review_t6_nan_window() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let curve = Curve3::ellipse(o, Vec3::unit_z(), Size::fixture(2.0), Size::fixture(1.0), Vec3::unit_x()).unwrap();
    let r = std::panic::catch_unwind(|| piece_distance(&curve, (f64::NAN, 1.0), Point3::new(3.0, 0.0, 0.0)));
    println!("T6 nan window: {:?}", r.as_ref().map_err(|_| "PANIC"));
    let r = std::panic::catch_unwind(|| piece_distance(&curve, (0.0, 1.0), Point3::new(f64::NAN, 0.0, 0.0)));
    println!("T6 nan point: {:?}", r.as_ref().map_err(|_| "PANIC"));
}

/// T7: the centre-held in-box table at Interval, old formula beside the new.
#[test]
fn review_t7_interval_centre_held_in_box() {
    use geom_core::{Bounds, Interval, Real};
    let f = Interval::from_f64;
    let p = |x: f64, y: f64, z: f64| Point3::new(f(x), f(y), f(z));
    for a in [0.5, 1.0, 10.0, 100.0, 500.0] {
        for delta in [1.0e-6, 1.0e-8, 1.0e-10] {
            let (z, x) = (Vec3::<Interval>::unit_z(), Vec3::<Interval>::unit_x());
            let o = p(0.0, 0.0, 0.0);
            let ell = Curve3::ellipse(o, z, Size::fixture(f(a)), Size::fixture(f(0.6 * a)), x).unwrap();
            let cir = Curve3::circle(o, z, Size::fixture(f(a)), x);
            let cx = a + delta;
            let d = cx - a;
            let c = p(cx, 0.0, 0.0);
            let win = (f(-0.5), f(0.5));
            let (near, _) = piece_distance(&ell, win, c).unwrap();
            let k = ell.conic().unwrap();
            let old_near = (k.frame().origin() - c).norm() - k.speed_hi();
            let mut line = format!("T7 a={a} delta={d:e}: ellipse near old.lo {:e} new.lo {:e}", old_near.lo(), near.lo());
            for (name, curve) in [("circle", &cir), ("ellipse", &ell)] {
                let k = curve.conic().unwrap();
                for (how, dir, span) in [("end-on", UnitVec3::<Interval>::exact_x(), (f(0.0), f(0.25))), ("beside", UnitVec3::<Interval>::exact_y(), (f(-0.1), f(0.1)))] {
                    let seg = Curve3::Line(geom::Line { origin: c, dir });
                    let new = conic_off_segment(k, win, (&seg, span)).unwrap();
                    let (ko, outer, inner) = (k.frame().origin(), k.speed_hi(), k.speed_lo());
                    let (n2, f2) = piece_distance(&seg, span, ko).unwrap();
                    let old = (n2 - outer).max(inner - f2);
                    line += &format!(" | {name} {how} old.lo {:e} new.lo {:e}", old.lo(), new.lo());
                }
            }
            println!("{line}");
        }
    }
}

/// T8: degenerate and huge windows terminate and read soundly.
#[test]
fn review_t8_degenerate_windows() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let curve = Curve3::ellipse(o, Vec3::unit_z(), Size::fixture(2.0), Size::fixture(1.0), Vec3::unit_x()).unwrap();
    let k = curve.conic().unwrap();
    let c = Point3::new(3.0, 0.5, 0.0);
    let seg = Curve3::Line(geom::Line { origin: c, dir: UnitVec3::exact_y() });
    for win in [(0.3, 0.3), (0.3, 0.3 + 1e-300), (1.0, -1.0), (0.0, 700.0), (-1e9, 1e9), (0.0, f64::INFINITY), (0.2, 0.2 + 4e-16)] {
        let t = std::time::Instant::now();
        let d = piece_distance(&curve, win, c);
        let s = conic_off_segment(k, win, (&seg, (-1.0, 1.0)));
        let p = k.point_at(win.0);
        let truth_pt = (p - c).norm();
        println!("T8 win {win:?}: distance {d:?} segment {s:?} (point at t0: {truth_pt:e}) in {:?}", t.elapsed());
    }
}
