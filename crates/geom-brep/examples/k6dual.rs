//! Review harness: a dual's rate of area and flux of faces of parallels and
//! meridians against an eighth-order difference quotient of the f64 reading, in every
//! parameter of the face.
#![allow(warnings, clippy::all, clippy::pedantic)]
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, PropsError, curved_face_holding, state_vertex_points};
use geom_core::interval::Interval;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual64, DualInterval, Point3, Real, Size, Tol, Vec3};

const NP: usize = 11; // a c u0 u1 u2 u3 v0 v1 v2 cx cz
struct S { x: u64 }
impl S {
    fn r(&mut self) -> f64 {
        self.x ^= self.x << 13; self.x ^= self.x >> 7; self.x ^= self.x << 17;
        (self.x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.r() }
}
fn build<T: Decide>(q: [T; NP], shape: usize, num: (f64, f64)) -> (Surface<T>, Vec<Vec<LoopEdge<T>>>, Vec<Point3<T>>) {
    let f = T::from_f64;
    let [a, c, u0, u1, u2, u3, v0, v1, v2, cx, cz] = q;
    let o = Point3::new(cx, f(0.0), cz);
    let (x, y, k) = (Vec3::new(f(1.0), f(0.0), f(0.0)), Vec3::new(f(0.0), f(1.0), f(0.0)), Vec3::new(f(0.0), f(0.0), f(1.0)));
    let surf = Surface::Spheroid { frame: Frame::new(o, k, x), radii: SpheroidRadii::fixture(a, c, Tol::witness()) };
    let surf = if std::env::var_os("SPHERE").is_some() { Surface::Sphere { frame: Frame::new(o, k, x), radius: geom::Radius::fixture(a, Tol::witness()) } } else { surf };
    let par = |v: T, ua: T, ub: T, fw: bool| {
        let car = Curve3::circle(o + k * (c * v.sin()), k, Size::fixture(a * v.cos()), x);
        if fw { (car, ua, ub, true) } else { (car, ua, ub, false) }
    };
    let pi2 = T::pi() * f(0.5);
    let mer = |u: T, va: T, vb: T, up: bool| {
        let e = x * u.cos() + y * u.sin();
        let n = e.cross(k);
        let (car, off) = if num.0 == num.1 { (Curve3::circle(o, n, Size::fixture(a), e), f(0.0)) }
        else if num.0 > num.1 { (Curve3::Ellipse(Ellipse::new(Frame::new(o, n, e), Size::fixture(a), Size::fixture(c))), f(0.0)) }
        else { (Curve3::Ellipse(Ellipse::new(Frame::new(o, n, k), Size::fixture(c), Size::fixture(a))), pi2) };
        if up { (car, va - off, vb - off, true) } else { (car, va - off, vb - off, false) }
    };
    let lp = |es: Vec<(Curve3<T>, T, T, bool)>| {
        let n = es.len() as u32;
        let es: Vec<_> = es.into_iter().enumerate().map(|(i, (car, t0, t1, fw))| LoopEdge::hand_built(car, t0, t1, fw, i as u32, (i as u32 + 1) % n)).collect();
        let p = es.iter().map(LoopEdge::traversal_start).collect();
        state_vertex_points(es, p).unwrap()
    };
    let tau = T::tau();
    let pole = |s: f64| o + k * (c * f(s));
    let (loops, held) = match shape {
        0 => (vec![lp(vec![par(v0, u0, u1, true), mer(u1, v0, v1, true), par(v1, u0, u1, false), mer(u0, v0, v1, false)])], vec![]),
        1 => (vec![lp(vec![par(v0, u0, u3, true), mer(u3, v0, v2, true), par(v2, u1, u3, false), mer(u1, v1, v2, false), par(v1, u0, u1, false), mer(u0, v0, v1, false)])], vec![]),
        2 => (vec![lp(vec![par(v0, u0, u3, true), mer(u3, v0, v2, true), par(v2, u2, u3, false), mer(u2, v1, v2, false), par(v1, u1, u2, false), mer(u1, v1, v2, true), par(v2, u0, u1, false), mer(u0, v0, v2, false)])], vec![]),
        3 => (vec![lp(vec![par(v1, f(0.0), tau, true)])], vec![pole(1.0)]),
        4 => (vec![lp(vec![par(v0, f(0.0), tau, true)]), lp(vec![par(v2, f(0.0), tau, false)])], vec![]),
        // a wedge of the north cap, and what it leaves
        5 => (vec![lp(vec![par(v1, u0, u1, true), mer(u1, v1, pi2, true), mer(u0, v1, pi2, false)])], vec![]),
        6 => (vec![lp(vec![mer(u0, v1, pi2, true), mer(u1, v1, pi2, false), par(v1, u0, u1, false)])], vec![pole(-1.0)]),
        // a window: all but a rectangle
        _ => (vec![lp(vec![mer(u0, v0, v1, true), par(v1, u0, u1, true), mer(u1, v0, v1, false), par(v0, u0, u1, false)])], vec![pole(1.0), pole(-1.0)]),
    };
    (surf, loops, held)
}
fn read<T: Decide>(q: [T; NP], shape: usize, num: (f64, f64)) -> Result<(T, T), PropsError> {
    let (s, l, h) = build(q, shape, num);
    let l: Vec<&[LoopEdge<T>]> = l.iter().map(Vec::as_slice).collect();
    curved_face_holding(&s, &l, &h, FaceSense::ALONG, Band::linear_at(Tol::witness(), 1e-9).unwrap()).map(|m| (m.area, m.flux))
}
fn main() {
    let mut g = S { x: 0x9e3779b97f4a7c15 };
    let names = ["a", "c", "u0", "u1", "u2", "u3", "v0", "v1", "v2", "cx", "cz"];
    let (mut n, mut bad, mut refused, mut worst) = (0, 0, 0, [0.0f64; 2]);
    let mut wi = 0.0f64;
    for i in 0..1600 {
        let a = [1.0, 0.2, 3.0][i % 3];
        let only_round = std::env::var_os("SPHERE").is_some();
        let kap = match i % 7 { 0 => 1.0, 1 => 10f64.powf(g.u(-0.1, 0.1)), 2 => [0.01, 100.0][i / 7 % 2], _ => 10f64.powf(g.u(-2.0, 2.0)) };
        let kap = if only_round { 1.0 } else { kap };
        let mut u = [g.u(-3.0, 0.0), 0.0, 0.0, 0.0];
        for j in 1..4 { u[j] = u[j - 1] + g.u(0.1, 1.1); }
        let mut v = [g.u(-1.4, 1.4), g.u(-1.4, 1.4), g.u(-1.4, 1.4)];
        let special = i % 5;
        if special == 1 { v[1] = 0.0; } // on the equator
        if special == 2 { v[1] = [1e-12, -1e-12, 1e-300, -1e-300, 1e-7][i / 5 % 5]; }
        if special == 3 { v[0] = 0.0; }
        v.sort_by(f64::total_cmp);
        if v[1] - v[0] < 0.05 || v[2] - v[1] < 0.05 { continue; }
        let far = if i % 2 == 0 { 0.0 } else { 50.0 };
        let q = [a, a * kap, u[0], u[1], u[2], u[3], v[0], v[1], v[2], far, -far];
        let num = (q[0], q[1]);
        let shape = i % 8;
        for p in 0..NP {
            if kap == 1.0 && p < 2 && (only_round || shape != 3 && shape != 4) { continue; } // its carrier is a circle at one ratio alone
            let d: [Dual64; NP] = core::array::from_fn(|j| if j == p { Dual64::variable(q[j]) } else { Dual64::constant(q[j]) });
            let got = match read(d, shape, num) { Ok(x) => x, Err(e) => { refused += 1; if refused < 6 { println!("refused {shape} {kap} {e:?}"); } continue; } };
            let h = 4e-3 * kap.min(1.0) * if p < 2 { q[p].abs() } else { 1.0 };
            let at = |m: f64| { let mut r = q; r[p] += m * h; read(r, shape, num).unwrap() };
            let c8 = [4.0 / 5.0, -1.0 / 5.0, 4.0 / 105.0, -1.0 / 280.0];
            let mut want = [0.0; 2];
            for (m, c) in c8.iter().enumerate() { let (hi, lo) = (at(m as f64 + 1.0), at(-(m as f64) - 1.0)); want[0] += c * (hi.0 - lo.0) / h; want[1] += c * (hi.1 - lo.1) / h; }
            let size = a * a * kap.max(1.0);
            let sizes = [size / if p == 0 { a } else if p == 1 { a * kap } else { 1.0 }, size * (a * kap.max(1.0) + far * 1.5)/ if p == 0 { a } else if p == 1 { a * kap } else { 1.0 }];
            n += 1;
            for (k, (g, w)) in [got.0.deriv, got.1.deriv].into_iter().zip(want).enumerate() {
                let off = (g - w).abs() / sizes[k];
                worst[k] = worst[k].max(off);
                if !(off < 1e-8) { bad += 1; if bad < 60 { println!("BAD {} shape {shape} kap {kap:.4} a {a} v {v:?} d/d{}: {g:e} against {w:e}, off {off:e}", ["area", "flux"][k], names[p]); } }
            }
            // the interval dual holds the same rate
            if i % 4 == 0 {
                let di: [DualInterval; NP] = core::array::from_fn(|j| if j == p { DualInterval::variable(Interval::from_f64(q[j])) } else { DualInterval::constant(Interval::from_f64(q[j])) });
                match read(di, shape, num) {
                    Ok(x) => for (k, (g, w)) in [(x.0.deriv, got.0.deriv), (x.1.deriv, got.1.deriv)].into_iter().enumerate() {
                        let miss = (g.lo() - w).max(w - g.hi()).max(0.0) / sizes[k];
                        if !(miss < 1e-13) { println!("BOXED {k} shape {shape} kap {kap} d/d{}: {g:?} against {w:e}", names[p]); }
                        if miss == miss { wi = wi.max((g.hi() - g.lo()) / sizes[k]); }
                    },
                    Err(e) => println!("boxed refused {e:?}"),
                }
            }
        }
    }
    println!("{n} rates, {bad} bad, {refused} refused, worst {worst:?}, widest boxed {wi:e}");
}
