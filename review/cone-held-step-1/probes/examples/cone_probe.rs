#![allow(clippy::all, clippy::pedantic, clippy::restriction, unreachable_pub, missing_docs)]
use geom::{Cone, ConeSlope, Frame, Radius, Surface};
use geom::cover::{Meridian, ParamWindow};
use geom_core::{Band, Interval, Point3, Tol, Vec3, Real as _};
use geom_core::test_support::RawEnds as _;
struct R(u64);
impl R { fn n(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
 fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n() } }
fn hx(v: &[f64]) -> String { v.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(" ") }
fn p3(p: Point3<f64>) -> [f64; 3] { [p.x, p.y, p.z] }
fn v3(p: Vec3<f64>) -> [f64; 3] { [p.x, p.y, p.z] }
fn main() {
    let mut g = R(0x9E3779B97F4A7C15);
    let band = Band::linear(Tol::witness()).unwrap();
    for i in 0..4000 {
        let k = match i % 5 { 0 => g.r(0.05, 20.0), 1 => 10f64.powf(g.r(-4.0, -1.0)), 2 => 10f64.powf(g.r(-7.0, -4.0)), 3 => 10f64.powf(g.r(-9.0, -7.0)), _ => 10f64.powf(g.r(0.0, 3.0)) };
        let r = match (i / 5) % 4 { 0 => 0.0, 1 => 10f64.powf(g.r(-6.0, -2.0)), 2 => g.r(0.5, 3.0), _ => 10f64.powf(g.r(1.0, 3.0)) };
        let ax = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
        let re = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
        let (ax, re) = if (i / 20) % 2 == 0 { (Vec3::unit_z(), Vec3::unit_x()) } else { let a = ax.normalize(); (a, (re - a * re.dot(a)).normalize()) };
        let o = Point3::new(g.r(-2.0, 2.0), g.r(-2.0, 2.0), g.r(-2.0, 2.0));
        let f = Frame::new(o, ax, re);
        let s = ConeSlope::fixture(k);
        let c = if r == 0.0 { Cone::at_apex(f, s) } else { Cone::at_circle(f, Radius::fixture(r, Tol::witness()), s) };
        let surf = Surface::Cone(c);
        let vf = f.v_ref();
        let head = format!("{} {}", hx(&p3(f.origin())), hx(&[f.axis().x, f.axis().y, f.axis().z, f.u_ref().x, f.u_ref().y, f.u_ref().z, vf.x, vf.y, vf.z, r, k]));
        let mut out = |m: &str, a: &[f64], v: &[f64]| println!("{m}|{head}|{}|{}", hx(a), hx(v));
        out("apex", &[], &p3(c.apex())); out("apex_v", &[], &[c.apex_v()]);
        for _ in 0..3 {
            let u = g.r(0.0, 6.2); let v = match i % 3 { 0 => g.r(-3.0, 3.0), 1 => g.r(-1.0, 1.0) * (1e-3 + r / k.min(1.0)), _ => -r / s.sin() + g.r(-0.1, 0.1) };
            if !v.is_finite() || v.abs() > 1e7 { continue; }
            let j = surf.jet(u, v);
            out("eval", &[u, v], &p3(surf.eval(u, v))); out("jet", &[u, v], &[p3(j.point), v3(j.du), v3(j.dv), v3(j.duu), v3(j.duv), v3(j.dvv)].concat());
            out("normal", &[u, v], &v3(surf.normal(u, v)));
            let q = surf.eval(u, v) + surf.normal(u, v) * g.r(-0.01, 0.01);
            let cp = surf.chart_point(q, band).unwrap();
            out("chart", &p3(q), &[cp.uv.x, cp.uv.y]);
            if let Some(ft) = surf.foot(q) { out("foot", &p3(q), &p3(ft)); }
            out("elev", &p3(q), &[geom_brep::implicit::cone_elevation(&c, None, q)]);
            out("elevO", &p3(q), &[geom_brep::implicit::cone_elevation(&c, Some(geom_brep::Nappe::Opening), q)]);
            out("elevM", &p3(q), &[geom_brep::implicit::cone_elevation(&c, Some(geom_brep::Nappe::Mirror), q)]);
            out("grad", &p3(q), &v3(geom_brep::implicit::cone_gradient(&c, None, q)));
            out("minrad", &p3(q), &[geom_brep::implicit::min_radius_of_curvature(&surf, q)]);
            let hh = v * s.cos();
            out("above", &[hh], &[c.above_apex(hh)]);
            let (rho, m) = (g.r(0.0, 3.0), Meridian::of(&surf).unwrap());
            let (a, b) = m.signed(rho, hh); out("signed", &[rho, hh], &[a, b.unwrap()]);
            let d = g.r(-0.2, 0.2); let of = geom_brep::offset::ConeOffset::new(c, d);
            out("offset", &[d, u, v], &p3(Surface::Cone(of.cone()).eval(u, v + of.shift())));
            // cover
            let ic = surf.fixture_at(geom_core::lift::Certified);
            let iv = Interval::from_f64; let (u1, v1) = (u + g.r(0.0, 1.5), v + g.r(0.0, 1.0));
            let bx = ic.cover_over(ParamWindow { lo: iv(u), hi: iv(u1) }, ParamWindow { lo: iv(v), hi: iv(v1) }).unwrap().aabb(0.0);
            use bvh::Axis::{X, Y, Z};
            let (tu, tv) = (g.n(), g.n());
            out("cover", &[u + (u1 - u) * tu, v + (v1 - v) * tv, u, u1, v, v1], &[bx.min(X), bx.max(X), bx.min(Y), bx.max(Y), bx.min(Z), bx.max(Z)]);
            // interval eval encloses
            let e = ic.eval(iv(u), iv(v)); out("ieval", &[u, v], &[e.x.lo(), e.x.hi(), e.y.lo(), e.y.hi(), e.z.lo(), e.z.hi()]);
            let ab = match ic { Surface::Cone(c) => (c.above_apex(iv(hh)), c.apex_v()), _ => panic!() };
            out("iabove", &[hh], &[ab.0.lo(), ab.0.hi()]); out("iapexv", &[], &[ab.1.lo(), ab.1.hi()]);
        }
    }
    // C2: a negative zero
    for (axis, p) in [(-Vec3::unit_z(), Point3::new(-1.0, -1.0, 0.0)), (-Vec3::unit_z(), Point3::new(1.0, 1.0, 0.0)), (-Vec3::unit_z(), Point3::new(0.0, 1.0, 0.0)), (Vec3::unit_z(), Point3::new(1.0, 1.0, -0.0)),(Vec3::unit_z(), Point3::new(-1.0, -1.0, -0.0))] {
        let s = Surface::Cone(Cone::at_apex(Frame::new(Point3::new(0.0, 0.0, 0.0), axis, Vec3::unit_x()), ConeSlope::fixture(1.0f64)));
        eprintln!("NEGZERO axis {axis:?} p {p:?} h {:?} foot {:?} grad {:?}", axis.dot(p - Point3::new(0.0, 0.0, 0.0)), s.foot(p), geom_brep::implicit::implicit_gradient(&s, p));
    }
    // C7: the margin at the apex against h itself
    let (mut n, mut diff) = (0, 0); let mut w = 0.0f64;
    for i in 0..200000 { let k = 10f64.powf(g.r(-6.0, 1.0)); let h = g.r(-2.0, 2.0);
        let c = Cone::at_apex(Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()), ConeSlope::fixture(k));
        n += 1; if c.above_apex(h) != h { diff += 1; }
        if i < 2000 { let c = Surface::Cone(c).fixture_at(geom_core::lift::Certified); if let Surface::Cone(c) = c { let a = c.above_apex(Interval::from_f64(h)); w = w.max((a.hi() - a.lo()) / h.abs()); } } }
    eprintln!("ABOVE differs from h in {diff} of {n}; widest interval relative {w:e} from a point");
}
