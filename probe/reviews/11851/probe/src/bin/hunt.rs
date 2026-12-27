//! Boxes that hold a member the first reading does not show clear, against their members, on an
//! ellipse's, a circle's, a spiric's and a line's edge.
use geom_core::*;
use rvprobe::*;
use geom::{Curve3, Ellipse, Frame, Line, Ray, StoresFoot};
struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
 fn s(&mut self) -> f64 { 2.0 * self.u() - 1.0 }
 fn log(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(a + (b - a) * self.u()) } }
fn pt<T: Real>(p: Point3<f64>) -> Point3<T> { p.map(T::from_f64) }
fn edge<T: StoresFoot>(kind: usize, s: (f64, f64)) -> Edge<T> {
    let k = T::from_f64; let z = k(0.0);
    let frame = || Frame::new(Point3::new(z, z, z), Vec3::new(z, z, k(1.0)), Vec3::new(k(1.0), z, z));
    let c = match kind {
        0 => Curve3::Ellipse(Ellipse::new(frame(), Size::fixture(k(0.35)), Size::fixture(k(0.25)))),
        1 => Curve3::circle(Point3::new(z, z, z), Vec3::new(z, z, k(1.0)), Size::fixture(k(0.25)), Vec3::new(k(1.0), z, z)),
        2 => Curve3::Spiric { frame: frame(), ring: geom::RingTorus::fixture(k(2.0), k(0.5), Tol::witness()), offset: k(0.5) },
        _ => Curve3::Line(Line { origin: Point3::new(z, z, z), dir: UnitVec3::along(Vec3::new(k(1.0), z, z)) }),
    };
    Edge { c, s: (k(s.0), k(s.1)) }
}
fn main() {
    let n: usize = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(20000);
    let mut g = R(std::env::args().nth(2).and_then(|x| x.parse().ok()).unwrap_or(0xDEADBEEFCAFE));
    let sym = std::env::args().nth(3).is_some();
    let kinds: Vec<usize> = std::env::args().nth(4).map_or(vec![0, 1, 2, 3], |k| vec![k.parse().unwrap()]);
    for kind in kinds {
        let mut hist = std::collections::BTreeMap::<(i32, bool), usize>::new();
        let mut least = (f64::INFINITY, String::new());
        let mut t = std::collections::BTreeMap::<String, usize>::new();
        let mut shown = 0;
        for _ in 0..n {
            let s0 = g.s() * 1.5; let s1 = s0 + 0.4 + 2.0 * g.u();
            let e = edge::<f64>(kind, (s0, s1));
            // a place on the span, near an end one time in three
            let f = if g.u() < 0.33 { g.log(-10.0, -1.0) } else { g.u() };
            let ta = if g.u() < 0.5 { s0 + f * (s1 - s0) } else { s1 - f * (s1 - s0) };
            let a = e.c.eval(ta); let tan = e.c.deriv(ta).normalize();
            let m = tan.cross(Vec3::new(g.s(), g.s(), g.s())).normalize();
            let off = tan.cross(m);
            // the ray at an angle alpha to the tangent, passing the point at a gap
            let alpha = if g.u() < 0.6 { g.log(-4.0, -0.5) } else { 1.5 * g.u() };
            let d = (tan * alpha.cos() + m * alpha.sin()).normalize();
            let gap = if g.u() < 0.5 { 0.0 } else { g.u() * 12.0 * EPS };
            // the seed box runs over an offset around the band's edge, along the ray, from s_lo to s_hi
            let wide = g.u() < 0.3;
            let half = if wide { g.log(-1.5, 0.3) } else if g.u() < 0.6 { g.log(-10.0, -8.0) } else { g.log(-9.0, -2.0) };
            let mid = if wide { half * g.s() } else if g.u() < 0.7 { 10.0 * EPS / alpha.sin() * (1.0 + g.s() * g.log(-5.0, 0.0)) } else { half * g.u() };
            let q = a + off * gap - d * 1.0;
            let ray_f = Ray::new(q, UnitVec3::along(d));
            // what moves: the seed along the ray alone, or the whole ray with it
            let mv = if g.u() < 0.5 { Vec3::new(0.0, 0.0, 0.0) } else { Vec3::new(g.s(), g.s(), g.s()) * g.u() };
            let first = |x: f64| { // member at x in -1..1
                let q = q + mv * (x * half);
                let r = Ray::new(q, UnitVec3::along(d));
                let p = q + r.line().dir.get() * (1.0 + mid + x * half);
                passes(&e, &r, p)
            };
            let _ = ray_f;
            // where the seed itself is on the ray's meeting, the member that meets
            let on = if mid.abs() < half { -mid / half } else { 0.0 };
            let ms: Vec<_> = [on, -1.0, -0.6, -0.2, 0.0, 0.3, 0.7, 1.0].iter().map(|&x| (x, first(x))).collect();
            if ms.iter().all(|m| m.1.1) { continue } // every member shown clear at once
            fn boxed<T: StoresFoot>(x: T, kind: usize, sp: (f64, f64), q: Point3<f64>, mv: Vec3<f64>, d: Vec3<f64>, (mid, half): (f64, f64)) -> (P, bool, usize, usize) {
                let i = T::from_f64;
                let h = x * i(half);
                let qb = Point3::new(i(q.x) + i(mv.x) * h, i(q.y) + i(mv.y) * h, i(q.z) + i(mv.z) * h);
                let r = Ray::new(qb, UnitVec3::along(d.map(i)));
                let p = qb + r.line().dir.get() * (i(1.0) + i(mid) + h);
                passes(&edge::<T>(kind, sp), &r, p)
            }
            let iv = Interval::from_bounds(-1.0, 1.0);
            let b = if sym {
                geom_core::sym::with_session(SymBudget { max_terms: 512, max_degree: 32 }, || boxed(Sym::param_over(ParamSymbol::new(7), iv, -1.0, 1.0), kind, (s0, s1), q, mv, d, (mid, half))).0
            } else { boxed(iv, kind, (s0, s1), q, mv, d, (mid, half)) };
            let met = ms.iter().any(|m| m.1.0 != P::Clear);
            let key = format!("box {:?} first {} left head {} main {}; members {}", b.0, b.1, b.2.min(1), b.3.min(1), if met { "some not clear" } else { "all clear" });
            *t.entry(key).or_default() += 1;
            if b.0 == P::Clear && b.2 == 0 && met { *hist.entry((half.log10().floor() as i32, mv.x != 0.0)).or_default() += 1;
                let say = format!("span ({s0},{s1}) ta {ta} alpha {alpha:e} gap {gap:e} mid {mid:e} half {half:e} q {q:?} d {d:?} mv {mv:?} box {b:?} members {:?}", ms.iter().map(|m| (m.0, m.1.0, m.1.1)).collect::<Vec<_>>());
                if half < least.0 { least = (half, say); } }
            if false {
                println!("kind {kind} span ({s0},{s1}) ta {ta} alpha {alpha:e} gap {gap:e} mid {mid:e} half {half:e} mv {mv:?}\n   box {b:?} members {:?}", ms.iter().map(|m| (m.0, m.1.0, m.1.1)).collect::<Vec<_>>()); }
        }
        println!("kind {kind} (0 ellipse, 1 circle, 2 spiric, 3 line), sym {sym}: {t:#?}\n   silent by (decade of half width, ray moves too): {hist:?}\n   narrowest: {}", least.1);
    }
}
