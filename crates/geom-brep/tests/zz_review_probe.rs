//! REVIEW PROBE (not for merge): dumps spheroid faces' measures for
//! `review/probes/oracle.py`, which holds them to a 50-digit oracle.
#![allow(clippy::all, warnings)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::*;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual64, Interval, ParamSymbol, Point3, Real, Size, Sym, SymBudget, Tol, Vec3};
use std::io::Write as _;

pub fn band() -> Band { Band::linear_at(Tol::witness(), 1e-9).unwrap() }
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64) }
}
#[derive(Clone, Copy, Debug)]
pub struct P { pub a: f64, pub c: f64, pub o: [f64; 3], pub th: f64, pub ph: f64 }
/// latitude: f64, +-inf = pole
#[derive(Clone, Copy)]
pub struct S<T: Real> { pub a: T, pub c: T, pub p: P, pub o: Point3<T>, pub x: Vec3<T>, pub y: Vec3<T>, pub k: Vec3<T> }
fn f<T: Real>(x: f64) -> T { T::from_f64(x) }
impl<T: Decide> S<T> {
    pub fn new(p: P, a: T, c: T) -> Self {
        let ((st, ct), (sp, cp)) = (f::<T>(p.th).sin_cos(), f::<T>(p.ph).sin_cos());
        let z = T::zero();
        S { a, c, p, o: Point3::new(f(p.o[0]), f(p.o[1]), f(p.o[2])),
            k: Vec3::new(st * cp, st * sp, ct), x: Vec3::new(ct * cp, ct * sp, -st), y: Vec3::new(-sp, cp, z) }
    }
    pub fn surface(&self) -> Surface<T> {
        Surface::Spheroid { frame: Frame::new(self.o, self.k, self.x), radii: SpheroidRadii::fixture(self.a, self.c, Tol::witness()) }
    }
    fn sc(v: f64) -> (T, T) {
        if v == f64::INFINITY { (T::one(), T::zero()) } else if v == f64::NEG_INFINITY { (-T::one(), T::zero()) } else { f::<T>(v).sin_cos() }
    }
    fn ang(v: f64) -> T {
        if v == f64::INFINITY { T::pi() * f(0.5) } else if v == f64::NEG_INFINITY { -(T::pi() * f(0.5)) } else { f(v) }
    }
    pub fn rim(&self, v: f64, t0: T, t1: T, forward: bool, tags: (u32, u32)) -> LoopEdge<T> {
        let (s, c) = Self::sc(v);
        LoopEdge::hand_built(Curve3::circle(self.o + self.k * (self.c * s), self.k, Size::fixture(self.a * c), self.x), t0, t1, forward, tags.0, tags.1)
    }
    pub fn mer(&self, u: f64, v0: f64, v1: f64, tags: (u32, u32)) -> LoopEdge<T> {
        let (s, c) = f::<T>(u).sin_cos();
        let e = self.x * c + self.y * s;
        let n = self.x * s - self.y * c;
        let (wide, tall) = (Size::fixture(self.a), Size::fixture(self.c));
        let (car, off) = if self.p.a == self.p.c { (Curve3::circle(self.o, n, wide, e), T::zero()) }
            else if self.p.a > self.p.c { (Curve3::Ellipse(Ellipse::new(Frame::new(self.o, n, e), wide, tall)), T::zero()) }
            else { (Curve3::Ellipse(Ellipse::new(Frame::new(self.o, n, self.k), tall, wide)), T::pi() * f(0.5)) };
        let up = v1 > v0;
        let (lo, hi) = if up { (v0, v1) } else { (v1, v0) };
        LoopEdge::hand_built(car, Self::ang(lo) - off, Self::ang(hi) - off, up, tags.0, tags.1)
    }
    pub fn polygon(&self, corners: &[(f64, f64)]) -> Vec<LoopEdge<T>> {
        let sides: Vec<_> = corners.iter().copied().zip(corners.iter().copied().cycle().skip(1))
            .filter(|((_, a), (_, b))| !(a == b && a.is_infinite())).collect();
        let n = sides.len() as u32;
        stated(sides.into_iter().zip(0..n).map(|(((u0, v0), (u1, v1)), i)| {
            let tags = (i, (i + 1) % n);
            if v0 == v1 { if u1 > u0 { self.rim(v0, f(u0), f(u1), true, tags) } else { self.rim(v0, f(u1), f(u0), false, tags) } }
            else { self.mer(u0, v0, v1, tags) }
        }).collect())
    }
    pub fn face(&self, lo: f64, hi: f64, u0: f64, turn: Option<f64>) -> Vec<Vec<LoopEdge<T>>> {
        match turn {
            Some(w) => vec![self.polygon(&[(u0, lo), (u0 + w, lo), (u0 + w, hi), (u0, hi)])],
            None => {
                let mut r = vec![];
                if lo.is_finite() { r.push(stated(vec![self.rim(lo, T::zero(), T::tau(), true, (0, 0))])) }
                if hi.is_finite() { r.push(stated(vec![self.rim(hi, T::zero(), T::tau(), false, (0, 0))])) }
                r
            }
        }
    }
    pub fn measure(&self, loops: &[Vec<LoopEdge<T>>], sense: FaceSense) -> Result<FaceContribution<T>, PropsError> {
        let l: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
        curved_face_loops(&self.surface(), &l, sense, band())
    }
}
pub fn stated<T: Decide>(e: Vec<LoopEdge<T>>) -> Vec<LoopEdge<T>> {
    let p = e.iter().map(LoopEdge::traversal_start).collect();
    state_vertex_points(e, p).unwrap()
}
pub fn backwards<T: Real>(loops: &[Vec<LoopEdge<T>>]) -> Vec<Vec<LoopEdge<T>>> {
    loops.iter().map(|lp| lp.iter().rev().map(|e| LoopEdge { forward: !e.forward, start: e.end, end: e.start, ..e.clone() }).collect()).collect()
}
/// name, lo, hi, turn
pub fn shape(r: &mut Rng) -> (f64, f64, f64, Option<f64>) {
    let (n, s) = (f64::INFINITY, f64::NEG_INFINITY);
    let (lo, hi) = match r.next() % 6 {
        0 => (s, n),
        1 => (r.u(-1.5, 1.55), n),
        2 => (s, r.u(-1.55, 1.5)),
        3 => { let a = r.u(-1.5, 1.4); (a, a + 10f64.powf(r.u(-4., -1.5))) }
        _ => { let a = r.u(-1.5, 1.4); (a, r.u(a + 0.02, 1.55)) }
    };
    let turn = match r.next() % 5 { 0 => None, 1 => Some(10f64.powf(r.u(-3., 0.))), 2 => Some(TAU - 10f64.powf(r.u(-3., 0.))), _ => Some(r.u(0.05, 6.2)) };
    (lo, hi, r.u(0., 6.), turn)
}
pub fn place(r: &mut Rng) -> P {
    loop {
        let ratio = 10f64.powf(r.u(-2., 2.));
        let a = 10f64.powf(r.u(-3., 3.));
        let c = a * ratio;
        if c < 1e-3 || c > 1e3 { continue; }
        let far = [0., 1., 1000.][(r.next() % 3) as usize];
        return P { a, c, o: [r.u(-1., 1.) * far, r.u(-1., 1.) * far, r.u(-1., 1.) * far], th: r.u(0., 3.), ph: r.u(0., 6.) };
    }
}
fn out(name: &str) -> std::io::BufWriter<std::fs::File> {
    let d = std::env::var("REVIEW_OUT").unwrap_or("/tmp".into());
    std::io::BufWriter::new(std::fs::File::create(format!("{d}/{name}")).unwrap())
}
fn head(p: P, lo: f64, hi: f64, u0: f64, turn: Option<f64>) -> String {
    format!("{:e} {:e} {:e} {:e} {:e} {:e} {:e} {:e} {:e} {:e} {:e}", p.a, p.c, p.o[0], p.o[1], p.o[2], p.th, p.ph, lo, hi, u0, turn.unwrap_or(-1.))
}
fn err(e: PropsError) -> String { format!("ERR {}", format!("{e:?}").replace('\n', " ").chars().take(300).collect::<String>()) }

#[test]
#[ignore = "review probe"]
fn dump_population() {
    let mut r = Rng(11566);
    let (mut w, n) = (out("pop.txt"), std::env::var("REVIEW_N").map(|s| s.parse().unwrap()).unwrap_or(3000));
    for _ in 0..n {
        let p = place(&mut r);
        let (lo, hi, u0, turn) = shape(&mut r);
        let h = head(p, lo, hi, u0, turn);
        let back = r.next() % 2 == 0;
        macro_rules! go { ($s:expr, $T:ty) => {{ let s = $s; let l = s.face(lo, hi, u0, turn);
            if back { s.measure(&backwards(&l), FaceSense::AGAINST).map(|m| (-m.flux, m.area)) } else { s.measure(&l, FaceSense::ALONG).map(|m| (m.flux, m.area)) } }} }
        match go!(S::<f64>::new(p, p.a, p.c), f64) { Ok((x, y)) => writeln!(w, "F {h} | {x:e} {y:e}"), Err(e) => writeln!(w, "F {h} | {}", err(e)) }.unwrap();
        match go!(S::<Interval>::new(p, Interval::from_f64(p.a), Interval::from_f64(p.c)), Interval) {
            Ok((x, y)) => writeln!(w, "I {h} | {:e} {:e} {:e} {:e}", x.lo(), x.hi(), y.lo(), y.hi()), Err(e) => writeln!(w, "I {h} | {}", err(e)) }.unwrap();
        for wrt in 0..2 {
            let (a, c) = if wrt == 0 { (Dual64::variable(p.a), Dual64::constant(p.c)) } else { (Dual64::constant(p.a), Dual64::variable(p.c)) };
            match go!(S::<Dual64>::new(p, a, c), Dual64) { Ok((x, y)) => writeln!(w, "D{wrt} {h} | {:e} {:e}", x.deriv, y.deriv), Err(e) => writeln!(w, "D{wrt} {h} | {}", err(e)) }.unwrap();
        }
    }
}

/// boxes of radii, at Interval and at Sym<Interval>
#[test]
#[ignore = "review probe"]
fn dump_boxes() {
    let mut r = Rng(77);
    let mut w = out("box.txt");
    let mut time = [0f64; 4];
    for i in 0..240 {
        let mut p = place(&mut r);
        if i % 3 == 0 { p.a = r.u(0.5, 2.); p.c = p.a * r.u(0.3, 3.); }
        if i % 7 == 0 { p.c = p.a; }
        let (lo, hi, u0, turn) = shape(&mut r);
        // The meridian's form is the class of the box's middle, so equal radii keep to whole rims.
        let turn = if p.a == p.c { None } else { turn };
        let rel = [1e-3, 1e-6, 1e-9][i % 3];
        let (ha, hc) = (p.a * rel, p.c * rel);
        let h = format!("{} {rel:e}", head(p, lo, hi, u0, turn));
        let (ia, ic) = (Interval::from_bounds(p.a - ha, p.a + ha), Interval::from_bounds(p.c - hc, p.c + hc));
        let t = std::time::Instant::now();
        let s = S::<Interval>::new(p, ia, ic);
        let got = s.measure(&s.face(lo, hi, u0, turn), FaceSense::ALONG);
        time[0] += t.elapsed().as_secs_f64();
        match got { Ok(m) => writeln!(w, "BI {h} | {:e} {:e} {:e} {:e}", m.flux.lo(), m.flux.hi(), m.area.lo(), m.area.hi()), Err(e) => writeln!(w, "BI {h} | {}", err(e)) }.unwrap();
        type Q = Sym<Interval>;
        let budget = SymBudget { max_terms: 512, max_degree: 24 };
        let t = std::time::Instant::now();
        let (got, _) = geom_core::sym::with_session(budget, || {
            let over = |n: &str, x: f64, d: f64| Q::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(x - d, x + d), x - d, x + d);
            let s = S::<Q>::new(p, over("ra", p.a, ha), over("rc", p.c, hc));
            s.measure(&s.face(lo, hi, u0, turn), FaceSense::ALONG).map(|m| (m.flux.value(), m.area.value()))
        });
        let dt = t.elapsed().as_secs_f64();
        time[1] += dt; time[2] = time[2].max(dt);
        match got { Ok((x, y)) => writeln!(w, "BS {h} | {:e} {:e} {:e} {:e} {dt:e}", x.lo(), x.hi(), y.lo(), y.hi()), Err(e) => writeln!(w, "BS {h} | {} T{dt:e}", err(e)) }.unwrap();
    }
    eprintln!("interval {} sym {} sym-max {}", time[0], time[1], time[2]);
}

/// Near-equal radii beside the sphere's answer, and the derivative there.
#[test]
#[ignore = "review probe"]
fn dump_near_equal() {
    let mut r = Rng(5);
    let mut w = out("near.txt");
    for _ in 0..400 {
        let mut p = place(&mut r);
        p.a = 10f64.powf(r.u(-3., 3.));
        let e = r.u(-16., -4.);
        p.c = match r.next() % 4 { 0 => p.a, 1 => f64::from_bits(p.a.to_bits() + 1), 2 => f64::from_bits(p.a.to_bits() - 1), _ => p.a * (1. + 10f64.powf(e) * if r.next() % 2 == 0 { 1. } else { -1. }) };
        let (lo, hi, u0, turn) = shape(&mut r);
        let h = head(p, lo, hi, u0, turn);
        let s = S::<f64>::new(p, p.a, p.c);
        let l = s.face(lo, hi, u0, turn);
        match s.measure(&l, FaceSense::ALONG) { Ok(m) => writeln!(w, "F {h} | {:e} {:e}", m.flux, m.area), Err(e) => writeln!(w, "F {h} | {}", err(e)) }.unwrap();
        let s = S::<Interval>::new(p, Interval::from_f64(p.a), Interval::from_f64(p.c));
        let l = s.face(lo, hi, u0, turn);
        match s.measure(&l, FaceSense::ALONG) { Ok(m) => writeln!(w, "I {h} | {:e} {:e} {:e} {:e}", m.flux.lo(), m.flux.hi(), m.area.lo(), m.area.hi()), Err(e) => writeln!(w, "I {h} | {}", err(e)) }.unwrap();
        if p.a == p.c {
            let sp = Surface::Sphere { frame: Frame::new(s.o, s.k, s.x), radius: geom::Radius::fixture(s.a, Tol::witness()) };
            let ls: Vec<&[_]> = l.iter().map(Vec::as_slice).collect();
            match curved_face_loops(&sp, &ls, FaceSense::ALONG, band()) { Ok(m) => writeln!(w, "Is {h} | {:e} {:e} {:e} {:e}", m.flux.lo(), m.flux.hi(), m.area.lo(), m.area.hi()), Err(e) => writeln!(w, "Is {h} | {}", err(e)) }.unwrap();
        }
        let s = S::<Dual64>::new(p, Dual64::constant(p.a), Dual64::variable(p.c));
        let l = s.face(lo, hi, u0, turn);
        match s.measure(&l, FaceSense::ALONG) { Ok(m) => writeln!(w, "D1 {h} | {:e} {:e}", m.flux.deriv, m.area.deriv), Err(e) => writeln!(w, "D1 {h} | {}", err(e)) }.unwrap();
    }
}
