//! Review probe for PR 10743, claim 6: the answers of profiles with no
//! ellipse, written out so that base and head can be compared.
#![allow(warnings, clippy::all, clippy::pedantic)]
use core::f64::consts::*;
use geom_core::{Arc2, Point2, Tol, Vec2};
use profile::*;
use std::io::Write;
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn pick<T: Copy>(&mut self, s: &[T]) -> T { s[(self.u() * s.len() as f64) as usize] }
}
fn off(r: &mut Rng, e: f64) -> f64 { r.pick(&[0.0, 0.0, 0.0, 0.5, -0.5, 1.5, -3.0, 6.0, 12.0, -30.0]) * e }
fn one(r: &mut Rng, e: f64) -> Vec<(Point2<f64>, Segment<f64>)> {
    let n = 2 + (r.u() * 5.0) as usize;
    let (cx, cy, s) = (r.pick(&[0.0, 0.0, 0.7, 3.0]), r.pick(&[0.0, 0.0, 0.4]), r.pick(&[1.0, 1.0, 0.3, 2.0]));
    let kind = (r.u() * 4.0) as i32;
    let mut p: Vec<Point2<f64>> = (0..n).map(|i| {
        let t = TAU * i as f64 / n as f64 + if kind == 3 { r.r(-0.6, 0.6) } else { 0.0 };
        let q = if kind == 3 { s * r.r(0.4, 1.2) } else { s };
        Point2::new(cx + q * t.cos() + off(r, e), cy + q * t.sin() + off(r, e))
    }).collect();
    if r.u() < 0.3 { p.reverse(); }
    if r.u() < 0.2 { // a station on a side
        let m = p[0].mid(p[1]);
        p.insert(1, Point2::new(m.x + off(r, e), m.y + off(r, e)));
    }
    let n = p.len();
    (0..n).map(|i| {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let what = r.u();
        let seg = if what < 0.45 { Segment::Line } else {
            // arc through a, b about the common centre, or of a drawn bulge
            let chord = b - a; let len = chord.norm();
            let sweep = if what < 0.75 { let t = 2.0 * (len / (2.0 * s)).min(1.0).asin(); if r.u() < 0.1 { -t } else { t } } else { r.r(-3.0, 3.0) } + off(r, e);
            let h = len * 0.5 / (sweep * 0.5).tan();
            let u = chord * (1.0 / len);
            let c = a.mid(b) + Vec2::new(-u.y, u.x) * h;
            Segment::Arc(Arc2 { centre: c, radius: (a - c).norm() + off(r, e) * 0.3, sweep })
        };
        (a, seg)
    }).collect()
}
#[test]
fn write_answers() {
    let out = std::env::var("ANSWERS").expect("ANSWERS names the file");
    let n: usize = std::env::var("DRAWS").ok().and_then(|s| s.parse().ok()).unwrap_or(60000);
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let tol = Tol::witness();
    let mut r = Rng(0x1234567887654321);
    for i in 0..n {
        let k = r.pick(&[1usize, 1, 1, 2, 2, 3]);
        let loops: Vec<ProfileLoop<f64>> = (0..k).map(|_| RawLoop::new(one(&mut r, tol.eps()))).collect();
        let p = Profile::new(SketchPlane::xy(), loops);
        match p.validate_recording(tol) {
            Ok((v, s)) => { writeln!(f, "{i} OK {v:?} {s:?}").unwrap();
                let g = p.validate_guided(tol, &s); writeln!(f, "{i} GUIDED {:?}", g.map(|_| ()).map_err(|e| e.to_string())).unwrap(); }
            Err(e) => writeln!(f, "{i} ERR {e:?} // {e}").unwrap(),
        }
    }
}

/// The derivative of a leg's length in the semi-axis along x, where the leg
/// was recorded as a circle's arc at `a = b = 1` from E = 0 to π/4.
#[test]
fn probe_the_derivative_at_the_circle() {
    use geom_core::{Decide, Dual, Ellipse2, Point2, Tol, UnitVec2, Vec2};
    use profile::{Profile, RawLoop, Segment, SegmentKind, SketchPlane};
    fn prof<T: Decide>(a: T) -> Profile<T> {
        let v = T::from_f64;
        let e = v(core::f64::consts::FRAC_PI_4);
        let el = Ellipse2 { centre: Point2::new(v(0.0), v(0.0)), principal: UnitVec2::exact_x(), semi_u: a, semi_v: v(1.0), sweep: e };
        let (from, to) = (el.on_phase(UnitVec2::of_angle(v(0.0))), el.on_phase(UnitVec2::of_angle(e)));
        let _ = Vec2::<T>::new(e, e);
        Profile::new(SketchPlane::xy(), vec![RawLoop::new([(from, Segment::Ellipse(el)), (to, Segment::Line), (Point2::new(v(0.0), v(0.0)), Segment::Line)])])
    }
    let tol = Tol::witness();
    let (_, rec) = prof(1.0_f64).validate_recording(tol).expect("records");
    let v = prof(Dual::new(1.0, 1.0)).validate_guided(tol, &rec).expect("replays");
    let SegmentKind::Arc { arc, .. } = v.loops()[0].segments()[0].kind else { panic!("ellipse") };
    let len = arc.radius * arc.sweep;
    let start = v.loops()[0].vertices()[0];
    let n = 100_000;
    let long = |a: f64| (0..n).map(|i| { let t = (i as f64 + 0.5) / n as f64 * core::f64::consts::FRAC_PI_4; (a * a * t.sin().powi(2) + t.cos().powi(2)).sqrt() }).sum::<f64>() * core::f64::consts::FRAC_PI_4 / n as f64;
    println!("the circle's: radius {:?}, length {:?}; first vertex {:?}", arc.radius, len, start);
    println!("the ellipse's length moves by {}", (long(1.0 + 1e-5) - long(1.0 - 1e-5)) / 2e-5);
}
