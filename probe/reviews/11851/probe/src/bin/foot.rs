use geom::{Frame, Line, Surface, Radius};
use geom_core::*;
use geom_core::sym::with_session;
fn old<T: Decide>(s: &Surface<T>, r: T, p: Point3<T>) -> Option<Point3<T>> {
    let f = s.frame().unwrap();
    let line = Line { origin: f.origin(), dir: f.axis_unit() };
    let (t, off) = line.param_and_offset(p);
    let w = off - off.project_onto(line.dir.get());
    w.checked_direction().ok().map(|(d, _)| line.at(t) + d * r)
}
fn wall<T: Decide>(o: Point3<T>, a: Vec3<T>, u: Vec3<T>, r: T) -> Surface<T> {
    Surface::Cylinder { frame: Frame::new(o, a, u), radius: Radius::fixture(r, Tol::witness()) }
}
struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
 fn s(&mut self) -> f64 { 2.0 * self.u() - 1.0 } }
fn w3(x: Interval) -> f64 { let e = x.ends().unwrap(); e.hi() - e.lo() }
fn main() {
    let mut g = R(0x9E3779B97F4A7C15);
    let hex = |x: f64| format!("{:016x}", x.to_bits());
    // f64 table for mpmath: origin, stored axis, p, r, new, old
    for origin in [0.0, 1.0, 1e3, 1e6] { for r in [1e-6, 1e-3, 1.0, 1e3, 1e6] { for k in [1e-6, 1e-3, 0.5, 1.0, 2.0, 1e3, 1e6] { for _ in 0..40 {
        let a = Vec3::new(g.s(), g.s(), g.s()).normalize();
        let u = a.cross(Vec3::new(g.s(), g.s(), g.s())).normalize();
        let o = Point3::new(g.s(), g.s(), g.s()) ;
        let o = Point3::new(o.x * origin, o.y * origin, o.z * origin);
        let th = g.u() * 6.283185307179586;
        let v = a.cross(u);
        let p = o + (u * th.cos() + v * th.sin()) * (r * k) + a * (g.s() * r * 3.0);
        let s = wall(o, a, u, r);
        let ax = s.frame().unwrap().axis();
        let (n, d) = (s.foot(p), old(&s, r, p));
        let show = |q: Option<Point3<f64>>| q.map_or("none none none".into(), |q| format!("{} {} {}", hex(q.x), hex(q.y), hex(q.z)));
        println!("F {origin:e} {r:e} {k:e} {} {} {} {} {} {} {} {} {} {} {} {}", hex(o.x), hex(o.y), hex(o.z), hex(ax.x), hex(ax.y), hex(ax.z), hex(p.x), hex(p.y), hex(p.z), hex(r), show(n), show(d));
    }}}}
    // near the axis and far from it
    for (r, rho) in [(1.0, 1e-150), (1.0, 1e-153), (1.0, 1e-154), (1.0, 1e-155), (1.0, 1e-160), (1.0, 1e-300), (1e-6, 1e150), (1.0, 1e153), (1e-6, 1e153), (1e6, 1e-148), (1e6, 1e-149)] {
        let s = wall(Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), r);
        let p = Point3::new(rho, 0.0, 0.0);
        println!("N r {r:e} rho {rho:e}: new {:?} old {:?}", s.foot(p).map(|q| q.x), old(&s, r, p).map(|q| q.x));
    }
    // Dual: p, r, axis tilt moving
    let mut worst = (0.0f64, 0.0, 0.0);
    for k in [1e-6, 1e-3, 0.5, 1.0, 2.0, 1e3, 1e6] { for _ in 0..300 {
        let d = |v: f64, dv: f64| Dual64::new(v, dv);
        let a = Vec3::new(g.s(), g.s(), g.s()).normalize();
        let u = a.cross(Vec3::new(g.s(), g.s(), g.s())).normalize();
        let v = a.cross(u);
        let th = g.u() * 6.28;
        let rad = 0.7;
        let p = (u * th.cos() + v * th.sin()) * (rad * k) + a * g.s();
        let o = Point3::new(d(0.0, g.s()), d(0.0, g.s()), d(0.0, g.s()));
        let mut dd = |x: f64| Dual64::new(x, g.s());
        let s = wall(o, Vec3::new(dd(a.x), dd(a.y), dd(a.z)), Vec3::new(d(u.x, 0.0), d(u.y, 0.0), d(u.z, 0.0)), dd(rad));
        let p = Point3::new(dd(p.x), dd(p.y), dd(p.z));
        let (n, m) = (s.foot(p).unwrap(), old(&s, dd(rad), p));
        let _ = m;
        let Surface::Cylinder { radius, .. } = s.clone() else { unreachable!() };
        let m = old(&s, radius.get(), p).unwrap();
        for (x, y) in [(n.x, m.x), (n.y, m.y), (n.z, m.z)] {
            let e = (x.deriv - y.deriv).abs() / (1.0 + 1.0 / k);
            if !(e <= worst.0) { worst = (e, k, x.value - y.value); }
        }
    }}
    println!("D worst derivative gap new-old (relative to 1+1/k): {worst:?}");
    // Interval widths: axis, radius and point together
    let (mut n, mut wider, mut most, mut nn, mut on) = (0, 0, 0.0f64, 0, 0);
    let mut wide_ex = String::new();
    for _ in 0..40000 {
        let h = 10f64.powf(-6.0 + 5.8 * g.u());
        let i = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        let a = Vec3::new(g.s(), g.s(), g.s()).normalize();
        let u = a.cross(Vec3::new(g.s(), g.s(), g.s())).normalize();
        let v = a.cross(u);
        let k = 10f64.powf(3.0 * g.s());
        let th = g.u() * 6.28; let rad = 0.7;
        let p = (u * th.cos() + v * th.sin()) * (rad * k) + a * g.s();
        let mut c = |b: f64| if g.u() < 0.7 { b * g.u() } else { 0.0 };
        let (wa, wr, wp, wo) = (c(h), c(h * rad), c(h * k), c(h));
        let r = i(rad, wr);
        let s = wall(Point3::new(i(0.1, wo), i(0.2, wo), i(-0.1, wo)), Vec3::new(i(a.x, wa), i(a.y, wa), i(a.z, wa)), Vec3::new(i(u.x, 0.0), i(u.y, 0.0), i(u.z, 0.0)), r);
        let p = Point3::new(i(p.x + 0.1, wp), i(p.y + 0.2, wp), i(p.z - 0.1, wp));
        let (x, y) = (s.foot(p), old(&s, r, p));
        if x.is_none() != y.is_none() { if x.is_none() { nn += 1 } else { on += 1 } }
        if let (Some(x), Some(y)) = (x, y) { for (x, y) in [(x.x, y.x), (x.y, y.y), (x.z, y.z)] {
            if x.ends().is_none() || y.ends().is_none() { println!("I poison new {x:?} old {y:?}"); continue }
            n += 1; let (x, y) = (w3(x), w3(y));
            if x > y * (1.0 + 1e-6) + 1e-14 { wider += 1; if x / y > most { most = x / y; wide_ex = format!("{x:e} against {y:e}, h {h:e} k {k:e} widths {wa:e} {wr:e} {wp:e} {wo:e}"); } }
        }}
    }
    println!("I {n} coordinates, {wider} wider, worst ratio {most} ({wide_ex}); none only new {nn}, only old {on}");
    // Sym: a point the wall holds, by what is moving and posed
    type B = Sym<Interval>;
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let band = Band::new(1e-9, 1e-8).unwrap();
    for case in 0..9 {
        let (out, _) = with_session(budget, || {
            let par = |id: u64, lo: f64, hi: f64| B::param_over(ParamSymbol::new(id as _), Interval::from_bounds(lo, hi), lo, hi);
            let k = B::from_f64;
            let r = par(1, 0.24975, 0.25025);
            let z = k(0.0);
            let (o, a, u, p, what): (Point3<B>, Vec3<B>, Vec3<B>, Point3<B>, &str) = match case {
                0 => (Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), Point3::new(r, z, k(0.1)), "on the reference direction"),
                1 => (Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), Point3::new(r * k(0.6), r * k(0.8), k(0.1)), "off it, 3-4-5 in f64"),
                2 => (Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), Point3::new(r * k(0.7).cos(), r * k(0.7).sin(), k(0.1)), "off it, cos and sin of 0.7"),
                3 => (Point3::new(k(0.3), k(-0.2), k(5.0)), Vec3::unit_z(), Vec3::unit_x(), Point3::new(k(0.3) + r, k(-0.2), k(0.1)), "placed, on the direction"),
                4 => (Point3::origin(), Vec3::new(z, k(0.6), k(0.8)), Vec3::unit_x(), Point3::new(r, k(0.06), k(0.08)), "axis 0.6,0.8"),
                5 => { let t = par(2, -0.01, 0.01); let (s, c) = t.sin_cos(); (Point3::origin(), Vec3::new(z, -s, c), Vec3::unit_x(), Point3::new(z, c * r, s * r), "axis turned by a boxed angle, point off the direction") }
                6 => { let t = par(2, -0.01, 0.01); (Point3::new(t, z, z), Vec3::unit_z(), Vec3::unit_x(), Point3::new(t + r, z, k(0.1)), "origin moves") }
                7 => { let t = par(2, 0.6, 0.61); let (s, c) = t.sin_cos(); (Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), Point3::new(r * c, r * s, k(0.1)), "off it by a boxed angle") }
                _ => { let (s, c) = k(0.7).sin_cos(); (Point3::origin(), Vec3::new(z, -s, c), Vec3::unit_x(), Point3::new(z, c * r, s * r), "axis turned by 0.7, point off the direction") }
            };
            let w = wall(o, a, u, r);
            let f = w.foot(p).unwrap() - p;
            let g = old(&w, r, p).unwrap() - p;
            let say = |v: Vec3<B>| [v.x, v.y, v.z].map(|x| match x.sign_within(band) { Ok(r) => format!("{:?}{}", r.sign, if r.margin.proven() { " proved" } else { "" }), Err(_) => "open".into() });
            let wd = |v: Vec3<B>| [v.x, v.y, v.z].map(|x| x.ends().map_or(f64::NAN, |e| e.hi() - e.lo()));
            (what.to_string(), say(f), wd(f), say(g), wd(g))
        });
        println!("S {}: new {:?} {:?}\n     old {:?} {:?}", out.0, out.1, out.2, out.3, out.4);
    }
}
