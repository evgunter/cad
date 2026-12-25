//! Review probe, PR 11017: `Period::step`/`beside` against members and against `near`.
#![allow(clippy::unwrap_used, clippy::pedantic, missing_docs)]
use geom::{Circle, Curve3, Frame};
use geom_core::period::Period;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real, Size, Vec3};
use geom_core::sym::Sym;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
}
const PI: f64 = core::f64::consts::PI;

#[test]
fn points_are_nears_bits() {
    let p = Period::<f64>::angle();
    let mut r = Rng(0x9e3779b97f4a7c15);
    let (mut moved, mut n, mut show) = (0u64, 0u64, 0);
    let (mut twice, mut stepdiff) = (0u64, 0u64);
    for i in 0..3_000_000u64 {
        let from = if i % 3 == 0 { (r.r(-8.0, 8.0) * 4.0).round() * PI / 4.0 } else { r.r(-20.0, 20.0) };
        let to = match i % 4 {
            0 => r.r(-20.0, 20.0),
            1 => from + PI,
            2 => from - PI,
            _ => { let mut t = from + PI * (2.0 * (r.r(-3.0, 3.0)).round() + 1.0); if r.u() < 0.5 { t = t.next_up() }; t }
        };
        let near = p.near(to, from);
        n += 1;
        if p.beside(to, from).to_bits() != near.to_bits() || p.step(from, to).to_bits() != (near - from).to_bits() { moved += 1; }
        // param_beside, ruling and winds rename twice
        let again = p.beside(near, from);
        if again.to_bits() != near.to_bits() {
            twice += 1;
            if show < 8 { show += 1; println!("  twice moves: from {from:?} to {to:?} near {near:?} again {again:?}"); }
        }
        if p.step(from, near).to_bits() != (near - from).to_bits() { stepdiff += 1; }
    }
    println!("points {n}: one rename differs {moved}; a second rename moves {twice}; step of a named copy differs {stepdiff}");
    for (f, t) in [(f64::NAN, 1.0), (1.0, f64::NAN), (f64::INFINITY, 1.0), (0.0, f64::INFINITY), (0.0, 1e300), (0.0, -0.0), (-0.0, 0.0)] {
        let near = p.near(t, f);
        println!("special {f:?}->{t:?}: near {near:?} beside {:?} step {:?}", p.beside(t, f), p.step(f, t));
    }
}

#[test]
fn param_beside_is_param_near_at_f64() {
    let mut r = Rng(0xdeadbeefcafef00d);
    let (mut moved, mut n, mut show) = (0u64, 0u64, 0);
    for i in 0..400_000u64 {
        let c = Point3::new(r.r(-3.0, 3.0), r.r(-3.0, 3.0), 0.0);
        let c = if i % 2 == 0 { Point3::origin() } else { c };
        let rad = if i % 2 == 0 { 1.0 } else { r.r(0.1, 9.0) };
        let circle = Curve3::Circle(Circle::new(Frame::new(c, Vec3::unit_z(), Vec3::unit_x()), Size::given(rad).unwrap()));
        // the from is a parameter as read, the point the antipode evaluated
        let a = if i % 4 < 2 { r.r(-3.1, 3.1) } else { (r.r(-4.0, 4.0)).round() * PI / 4.0 };
        let from = circle.param_near(circle.eval(a), r.r(-12.0, 12.0)).unwrap();
        for q in [circle.eval(from + PI), circle.eval(from - PI)] {
            n += 1;
            let (x, y) = (circle.param_near(q, from).unwrap(), circle.param_beside(q, from).unwrap());
            if x.to_bits() != y.to_bits() { moved += 1; if show < 8 { show += 1; println!("  from {from:?}: near {x:?} beside {y:?}  c={c:?} r={rad}"); } }
        }
    }
    println!("half-turn circle points {n}: param_beside != param_near at {moved}");
}

fn f_sym(f: Interval) -> Sym<Interval> { Sym::param_over(geom_core::ParamSymbol::new(1), f, f.lo(), f.hi()) }
trait Steps<T> { fn step(self, from: T, to: T) -> T; }
impl<T: geom_core::Decide> Steps<T> for Period<T> { fn step(self, from: T, to: T) -> T { self.beside(to, from) - from } }
fn inside(b: Interval, x: f64) -> bool { b.lo() <= x && x <= b.hi() }

#[test]
fn boxes_hold_members() {
    let (pf, pi) = (Period::<f64>::angle(), Period::<Interval>::angle());
    let mut r = Rng(0x123456789abcdef1);
    let (mut n, mut bad, mut nan, mut wide_short, mut hulls, mut show) = (0u64, 0u64, 0u64, 0u64, 0u64, 0);
    for _ in 0..60_000u64 {
        let w = |r: &mut Rng| 10f64.powf(r.r(-16.0, 1.2)) * if r.u() < 0.2 { 0.0 } else { 1.0 };
        let (wf, wt) = (w(&mut r), w(&mut r));
        let f0 = r.r(-30.0, 30.0);
        let t0 = if r.u() < 0.6 { f0 + PI * (2.0 * r.r(-3.0, 3.0).round() + 1.0) + r.r(-1.0, 1.0) * (wf + wt) } else { r.r(-30.0, 30.0) };
        let (f, t) = (Interval::from_bounds(f0 - wf, f0 + wf), Interval::from_bounds(t0 - wt, t0 + wt));
        let (s, b) = (pi.step(f, t), pi.beside(t, f));
        if s.lo().is_nan() || b.lo().is_nan() { nan += 1; continue; }
        if s.hi() - s.lo() > 6.28 { hulls += 1; }
        else if s.hi() - s.lo() > 2.0 * (wf + wt) + 1e-12 { wide_short += 1; }
        for _ in 0..12 {
            let (mf, mt) = ((f0 - wf + 2.0 * wf * r.u()).clamp(f.lo(), f.hi()), (t0 - wt + 2.0 * wt * r.u()).clamp(t.lo(), t.hi()));
            let (ms, mb) = (pf.step(mf, mt), pf.beside(mt, mf));
            n += 1;
            // f64 noise near the tie: judge only members clear of it by 1e-13
            if (PI - ms.abs()).abs() < 1e-12 { continue; }
            let pad = 1e-13;
            let ok = (s.lo() - pad <= ms && ms <= s.hi() + pad) && (b.lo() - pad <= mb && mb <= b.hi() + pad);
            if !ok { bad += 1; if show < 6 { show += 1; println!("  MISS f {f:?} t {t:?} member {mf} {mt}: step {ms} in {s:?}; end {mb} in {b:?}"); } }
        }
    }
    println!("boxes: members {n} missed {bad}; NaN boxes {nan}; hulls {hulls}; wide though not a hull {wide_short}");
    // a degenerate box a hair past half a turn, whose real step runs back
    for x in [PI, PI.next_up(), PI.next_down(), -PI, (-PI).next_down(), (-PI).next_up()] {
        for f in [0.0, 1.0] {
            let s = pi.step(Interval::from_f64(f), Interval::from_f64(x + f));
            println!("point box {f}->{:?}: Interval {:?}  f64 {:?}", x + f, (s.lo(), s.hi()), pf.step(f, x + f));
        }
    }
    let _ = inside;
}

#[test]
fn sym_boxes_and_correlated() {
    let ps = Period::<Sym<Interval>>::angle();
    let pf = Period::<f64>::angle();
    // correlated: to = from + c, from a wide box
    for c in [0.5, 3.0, PI - 0.01, PI, PI + 0.01, 7.0] {
        for w in [0.0, 0.1, 1.0, 5.0] {
            let f = Interval::from_bounds(1.0 - w, 1.0 + w);
            let fi: Sym<Interval> = f_sym(f);
            let s = ps.step(fi, fi + Sym::from_f64(c));
            let b = ps.beside(fi + Sym::from_f64(c), fi);
            let pi = Period::<Interval>::angle();
            let si = pi.step(f, f + Interval::from_f64(c));
            println!("c {c:.3} w {w}: sym step [{}, {}] end [{}, {}]; interval step [{}, {}]; member {}", s.lo(), s.hi(), b.lo(), b.hi(), si.lo(), si.hi(), pf.step(1.0, 1.0 + c));
        }
    }
}

/// `arc_window`'s two reads with no `via`, on half circles at f64: does the window's direction move?
#[test]
fn half_circle_windows_turn_round() {
    let mut r = Rng(0xabcdef0123456789);
    let (mut n, mut flips, mut show) = (0u64, 0u64, 0);
    for _ in 0..300_000u64 {
        let c = Point3::new(r.r(-3.0, 3.0), r.r(-3.0, 3.0), 0.0);
        let circle = Curve3::Circle(Circle::new(Frame::new(c, Vec3::unit_z(), Vec3::unit_x()), Size::given(r.r(0.1, 9.0)).unwrap()));
        let a = r.r(-3.1, 3.1);
        let (p0, p1) = (circle.eval(a), circle.eval(a + PI));
        let t0 = circle.param_near(p0, 0.0).unwrap();
        let (was, is) = (circle.param_near(p1, t0).unwrap(), circle.param_beside(p1, t0).unwrap());
        n += 1;
        if (was - t0 > 0.0) != (is - t0 > 0.0) { flips += 1; if show < 3 { show += 1; println!("  t0 {t0}: main t1-t0 {} here {}", was - t0, is - t0); } }
    }
    println!("half circles {n}: window runs the other way on {flips}");
}

/// Two readings the fix pass moved, at f64: a corner on a seam named about the end that moves (main)
/// and about the middle (head); and the stretch's gap over a boxed span.
#[test]
fn a_seam_corner_named_about_the_middle() {
    let mut r = Rng(0x77aa55cc33ee1122);
    let (mut n, mut same, mut main_out, mut head_out, mut near_end_differs) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for _ in 0..500_000u64 {
        let circle = Curve3::Circle(Circle::new(Frame::new(Point3::new(r.r(-3.0, 3.0), 0.4, 0.0), Vec3::unit_z(), Vec3::unit_x()), Size::given(r.r(0.1, 9.0)).unwrap()));
        let t0 = r.r(-7.0, 7.0);
        let t1 = t0 + r.r(0.01, 2.0 * PI - 0.01);
        let t = t0 + (t1 - t0) * r.r(0.001, 0.999);
        let q = circle.eval(t);
        for end in [t0, t1] {
            let main = circle.param_near(q, end).unwrap();
            let head = circle.param_near(q, 0.5 * (t0 + t1)).unwrap();
            n += 1;
            if main.to_bits() == head.to_bits() { same += 1; } else if (t - end).abs() < PI - 1e-9 { near_end_differs += 1; }
            if !(t0 < main && main < t1) { main_out += 1; }
            if !(t0 < head && head < t1) { head_out += 1; }
        }
    }
    println!("seam corners {n}: same bits {same}; differ though short of half a turn from the end {near_end_differs}; outside the seam: main {main_out}, head {head_out}");
    for w in [0.0, 0.04, 0.06, 0.2] {
        let circle = Curve3::Circle(Circle::new(Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()), Size::one()));
        let ar = |t: f64| Interval::from_bounds(t - w, t + w);
        let near = geom::mid_param(ar(-1.5), ar(1.5));
        let at = |t: f64| circle.param_beside(circle.eval(Interval::from_f64(t)), near).unwrap();
        let gap = at(0.05) - at(-0.05);
        println!("stretch w {w}: gap [{}, {}]", gap.lo(), gap.hi());
    }
}

/// `run_between`'s two windows against main's `placed`, at f64 on arcs of any sweep and exact half circles.
#[test]
fn a_run_back_is_forward() {
    let mut r = Rng(0x5151515151515151);
    for half in [false, true] {
        let (mut n, mut neither, mut show) = (0u64, 0u64, 0);
        for _ in 0..500_000u64 {
            let circle = Curve3::Circle(Circle::new(Frame::new(Point3::new(r.r(-3.0, 3.0), 0.4, 0.0), Vec3::unit_z(), Vec3::unit_x()), Size::given(r.r(0.1, 9.0)).unwrap()));
            let a = r.r(-3.1, 3.1);
            let s = if r.u() < 0.5 { 1.0 } else { -1.0 };
            let sweep = s * if half { PI } else { r.r(1e-6, PI - 1e-9) };
            let (p0, p1) = (circle.eval(a), circle.eval(a + sweep));
            let run = |c: &Curve3<f64>| { let t0 = c.param_near(p0, 0.0).unwrap(); c.param_beside(p1, t0).unwrap() - t0 };
            n += 1;
            let (f, b) = (run(&circle), run(&circle.reversed()));
            if !(f > 0.0) && !(b > 0.0) { neither += 1; if show < 2 { show += 1; println!("  run neither: forward {f} back {b}"); } }
        }
        println!("run arcs, half {half}: {n}, placed neither way {neither}");
    }
}
