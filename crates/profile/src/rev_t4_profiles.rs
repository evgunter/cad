//! Review probe, PR 11866: whole profiles with the screen and without.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]
use crate::meeting::OFF;
use crate::plane_differential::in_session;
use crate::{Profile, ProfileLoop, Segment, SketchPlane};
use geom::StoresFoot;
use geom_core::*;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;
use test_utils::fuzz;

type Leg = Option<(f64, f64, f64, f64, (f64, f64))>;
/// An ellipse arc from `p` to `q`, by a similarity of a drawn one: (u, v, th, sweep, centre).
fn leg(r: &mut fuzz::Rng, p: (f64, f64), q: (f64, f64)) -> Leg {
    if r.unit() < 0.35 { return None; }
    let (u, v) = (1.0, r.log_uniform(0.1, 0.9));
    let (e0, sw) = (r.range(0.0, TAU), if r.unit() < 0.5 { -1.0 } else { 1.0 } * r.range(0.4, 2.6));
    let (x, y) = (u * ((e0 + sw).cos() - e0.cos()), v * ((e0 + sw).sin() - e0.sin()));
    let d = (q.0 - p.0, q.1 - p.1);
    let k = d.0.hypot(d.1) / x.hypot(y);
    let th = d.1.atan2(d.0) - y.atan2(x);
    let (s, c) = th.sin_cos();
    let (a, b) = (-k * u * e0.cos(), -k * v * e0.sin());
    Some((k * u, k * v, th, sw, (p.0 + c * a - s * b, p.1 + s * a + c * b)))
}
fn build<T: Real>(vs: &[(f64, f64)], legs: &[Leg], lit: &mut dyn FnMut(f64) -> T) -> Profile<T> {
    let v = vs.iter().map(|p| Point2::new(lit(p.0), lit(p.1))).collect();
    let segs = legs.iter().map(|l| match l {
        None => Segment::Line,
        Some((u, v, th, sw, c)) => Segment::Ellipse(Ellipse2 {
            centre: Point2::new(lit(c.0), lit(c.1)),
            principal: UnitVec2::chord(Vec2::new(T::from_f64(th.cos()), T::from_f64(th.sin()))).0,
            semi_u: lit(*u), semi_v: lit(*v), sweep: lit(*sw),
        }),
    }).collect();
    Profile::new(SketchPlane::xy(), vec![{ let (v, segs): (Vec<Point2<T>>, Vec<Segment<T>>) = (v, segs); ProfileLoop::rev_new(v, segs) }])
}
fn outline(r: &mut fuzz::Rng) -> (Vec<(f64, f64)>, Vec<Leg>) {
    let n = 3 + r.below(6);
    let far = if r.unit() < 0.3 { 1000.0 } else { 0.0 };
    let vs: Vec<(f64, f64)> = (0..n).map(|k| {
        let (t, m) = (TAU * (k as f64 + r.range(-0.3, 0.3)) / n as f64, r.range(0.6, 2.0));
        (far + m * t.cos(), m * t.sin())
    }).collect();
    let legs = (0..n).map(|k| leg(r, vs[k], vs[(k + 1) % n])).collect();
    (vs, legs)
}
fn same<T: StoresFoot>(name: &str, n: usize, lit: fn(&mut fuzz::Rng, f64) -> T) {
    let mut r = fuzz::start(name);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..fuzz::scaled(n) {
        let (vs, legs) = outline(&mut r);
        let mut noise = r.clone_probe();
        let p = build::<T>(&vs, &legs, &mut |x| lit(&mut noise, x));
        r.next_u64();
        let say = |off| {
            OFF.store(off, Relaxed);
            let out = p.validate(Tol::witness());
            OFF.store(false, Relaxed);
            (out.is_ok(), format!("{out:?}"))
        };
        let (with, without) = (say(false), say(true));
        let head = |s: &str| s.chars().take(45).collect::<String>();
        let key = if with.1 == without.1 {
            format!("same, {}", if with.0 { "Ok".into() } else { head(&with.1) })
        } else {
            let open = without.1.contains("MeetingUn") || without.1.contains("Escalated");
            assert!(open && (with.0 || with.1 != without.1), "{vs:?} {legs:?}\n{}\n{}", with.1, without.1);
            format!("DIFFER: with {} without {}", if with.0 { "Ok".into() } else { head(&with.1) }, head(&without.1))
        };
        *tally.entry(key).or_default() += 1;
    }
    println!("SAME {name}: {tally:#?}");
}
trait Copyish { fn clone_probe(&mut self) -> fuzz::Rng; }
impl Copyish for fuzz::Rng { fn clone_probe(&mut self) -> fuzz::Rng { fuzz::Rng::from_seed(self.next_u64()) } }
#[test]
fn rev_p_same_f64() { same::<f64>("p f64", 2_000, |_, x| x) }
#[test]
fn rev_p_same_interval() { same::<Interval>("p int", 200, |_, x| Interval::from_f64(x)) }
#[test]
fn rev_p_same_interval_box() { same::<Interval>("p int box", 200, |_, x| Interval::from_bounds(x - 1e-13, x + 1e-13)) }
#[test]
fn rev_p_same_dual() { same::<Dual<f64>>("p dual", 1_000, |r, x| Dual::new(x, r.range(-1.0, 1.0))) }
#[test]
fn rev_p_same_dual_interval() { same::<Dual<Interval>>("p dual int", 100, |r, x| Dual::new(Interval::from_f64(x), Interval::from_f64(r.range(-1.0, 1.0)))) }

/// A bar with `n` segments in its scalloped edge: half ellipses, a line between two.
fn scallop<T: Real>(n: usize) -> Profile<T> {
    let mut vs = vec![(0.0, -3.0), (n as f64, -3.0), (n as f64, 0.0)];
    let mut legs: Vec<Leg> = vec![None, None];
    for k in 0..n {
        let x = (n - k) as f64;
        if k + 1 < n { vs.push((x - 1.0, 0.0)); }
        legs.push(if k % 2 == 0 { Some((0.5, 0.3, 0.0, TAU / 2.0, (x - 0.5, 0.0))) } else { None });
    }
    vs.push((0.0, 0.0));
    legs.push(None);
    build(&vs, &legs, &mut |x| T::from_f64(x))
}
fn timed<T: StoresFoot>(name: &str, n: usize, reps: usize, base: bool) {
    let p = scallop::<T>(n);
    let run = |off, reps: usize| {
        OFF.store(off, Relaxed);
        let mut best = f64::INFINITY;
        for _ in 0..reps {
            let t = Instant::now();
            let ok = p.validate(Tol::witness());
            best = best.min(t.elapsed().as_secs_f64() * 1e3);
            assert!(ok.is_ok(), "{:?}", ok.err());
        }
        OFF.store(false, Relaxed);
        best
    };
    let with = run(false, reps);
    let without = if base { run(true, 1.max(reps / 3)) } else { f64::NAN };
    println!("TIME {name} n={n}: with {with:.3} ms, without {without:.3} ms, ratio {:.1}", without / with);
}
#[test]
fn rev_p_time() {
    timed::<f64>("f64", 6, 20, true);
    timed::<f64>("f64", 40, 9, true);
    timed::<Interval>("interval", 6, 9, true);
    timed::<Interval>("interval", 40, 6, true);
    in_session(|| timed::<Sym<Interval>>("sym", 6, 1, true));
}

/// **Two loops that cross where the second's first segment is far off**: a square, and a
/// loop whose ellipse arc runs out through the square's second side and back.
#[test]
fn rev_two_loops_that_cross_do_not_validate() {
    let lit = &mut |x: f64| x;
    let square = build(&[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)], &[None; 4], lit);
    let out = Some((1.0, 0.5, 0.0, TAU / 2.0, (2.5, 0.0)));
    let mut other = build(&[(0.0, 0.0), (2.5, -0.5), (2.5, 0.5)], &[None, out, None], lit);
    // The half on the right, from its bottom to its top.
    if let Segment::Ellipse(e) = &mut other.loops[0].segments[1] {
        e.principal = UnitVec2::exact_x();
    }
    let loops = |a: &Profile<f64>, b: &Profile<f64>| Profile::new(SketchPlane::xy(), vec![a.loops[0].clone(), b.loops[0].clone()]);
    for (name, p) in [("square first", loops(&square, &other)), ("square second", loops(&other, &square))] {
        let said = format!("{:?}", p.validate(Tol::witness()));
        println!("CROSS {name}: {}", &said[..said.len().min(200)]);
        assert!(said.contains("NonSimple"), "{said}");
    }
}
