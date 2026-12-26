//! REVIEW PROBE (not for merge): the bits of sphere, cone, cylinder and torus
//! faces, their sides and doors, to diff between the base and the PR's head.
#![allow(clippy::all, warnings)]
use geom::{Curve3, Frame, Surface};
use geom_brep::FaceSense;
use geom_brep::props::*;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual64, Interval, Point3, Real, Size, Tol, Vec3};
use std::io::Write as _;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64) }
}
fn stated<T: Decide>(e: Vec<LoopEdge<T>>) -> Vec<LoopEdge<T>> { let p = e.iter().map(LoopEdge::traversal_start).collect(); state_vertex_points(e, p).unwrap() }
trait Show { fn show(&self) -> String; }
impl Show for f64 { fn show(&self) -> String { format!("{:016x}", self.to_bits()) } }
impl Show for Interval { fn show(&self) -> String { format!("[{:016x},{:016x}]", self.lo().to_bits(), self.hi().to_bits()) } }
impl Show for Dual64 { fn show(&self) -> String { format!("{:016x}'{:016x}", self.value.to_bits(), self.deriv.to_bits()) } }
fn run<T: Decide + Show + std::fmt::Debug>(w: &mut impl std::io::Write, seed: u64, vary: impl Fn(f64) -> T) {
    let f = T::from_f64;
    let mut r = Rng(seed);
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    for i in 0..1500 {
        let kind = r.next() % 4;
        let far = [0., 1., 900.][(r.next() % 3) as usize];
        let o = Point3::new(f(r.u(-1., 1.) * far), f(r.u(-1., 1.) * far), f(r.u(-1., 1.) * far));
        let ((st, ct), (sp, cp)) = (f(r.u(0., 3.)).sin_cos(), f(r.u(0., 6.)).sin_cos());
        let k = Vec3::new(st * cp, st * sp, ct); let x = Vec3::new(ct * cp, ct * sp, -st); let y = Vec3::new(-sp, cp, T::zero());
        let rr = 10f64.powf(r.u(-2., 2.)); let radius = vary(rr); let minor = vary(rr * 0.3);
        let half: f64 = r.u(0.1, 1.4);
        let surface = match kind {
            0 => Surface::Sphere { frame: Frame::new(o, k, x), radius: geom::Radius::fixture(radius, Tol::witness()) },
            1 => Surface::Cylinder { frame: Frame::new(o, k, x), radius: geom::Radius::fixture(radius, Tol::witness()) },
            2 => Surface::Cone { frame: Frame::new(o, k, x), slope: geom::ConeSlope::fixture_half_angle(f(half)) },
            _ => Surface::Torus { frame: Frame::new(o, k, x), ring: geom::RingTorus::fixture(radius, minor, Tol::witness()) },
        };
        // profile point at v: (rho, z)
        let at = |v: f64| -> (T, T) { match kind {
            0 => { let (s, c) = f(v).sin_cos(); (radius * c, radius * s) }
            1 => (radius, f(v * rr)),
            2 => { let (s, c) = f(half).sin_cos(); (f(v * rr) * s, f(v * rr) * c) }
            _ => { let (s, c) = f(v).sin_cos(); (radius + minor * c, minor * s) }
        } };
        let (lo, hi) = match kind { 0 => { let a = r.u(-1.5, 1.4); (a, r.u(a + 1e-3, 1.55)) } 2 => { let a = r.u(0.1, 3.); (a, a + r.u(1e-3, 2.)) } _ => { let a = r.u(-1.5, 1.4); (a, a + r.u(1e-3, 3.)) } };
        let rim = |v: f64, t0: T, t1: T, fw: bool, tags: (u32, u32)| { let (rho, z) = at(v); LoopEdge::hand_built(Curve3::circle(o + k * z, k, Size::fixture(rho), x), t0, t1, fw, tags.0, tags.1) };
        let mer = |u: f64, v0: f64, v1: f64, tags: (u32, u32)| {
            let (s, c) = f(u).sin_cos(); let e = x * c + y * s; let n = x * s - y * c; let up = v1 > v0; let (a, b) = if up { (v0, v1) } else { (v1, v0) };
            match kind {
                0 => LoopEdge::hand_built(Curve3::circle(o, n, Size::fixture(radius), e), f(a), f(b), up, tags.0, tags.1),
                3 => LoopEdge::hand_built(Curve3::circle(o + e * radius, n, Size::fixture(minor), e), f(a), f(b), up, tags.0, tags.1),
                _ => { let p = |v: f64| { let (rho, z) = at(v); o + e * rho + k * z }; let d = p(b) - p(a); let l = d.norm();
                    LoopEdge::hand_built(Curve3::Line(geom::Line { origin: p(a), dir: geom_core::UnitVec3::squared(d) }), T::zero(), l, up, tags.0, tags.1) }
            }
        };
        let shape = r.next() % 6;
        let (u0, w_) = (r.u(0., 6.), r.u(0.01, 6.2));
        let u1 = u0 + w_;
        let mut loops = match shape {
            0 => vec![stated(vec![rim(lo, T::zero(), T::tau(), true, (0, 0))]), stated(vec![rim(hi, T::zero(), T::tau(), false, (0, 0))])],
            1 if kind == 0 => vec![stated(vec![rim(lo, T::zero(), T::tau(), true, (0, 0))])],
            2 => { let (m, um) = ((lo + hi) / 2., u0 + w_ / 2.); vec![stated(vec![rim(lo, f(u0), f(u1), true, (0, 1)), mer(u1, lo, hi, (1, 2)), rim(hi, f(um), f(u1), false, (2, 3)), mer(um, hi, m, (3, 4)), rim(m, f(u0), f(um), false, (4, 5)), mer(u0, m, lo, (5, 0))])] }
            _ => vec![stated(vec![rim(lo, f(u0), f(u1), true, (0, 1)), mer(u1, lo, hi, (1, 2)), rim(hi, f(u0), f(u1), false, (2, 3)), mer(u0, hi, lo, (3, 0))])],
        };
        let sense = if r.next() % 5 == 0 { FaceSense::AGAINST } else { FaceSense::ALONG };
        let ls: Vec<&[_]> = loops.iter().map(Vec::as_slice).collect();
        let m = match curved_face_loops(&surface, &ls, sense, band) { Ok(m) => format!("{} {}", m.flux.show(), m.area.show()), Err(e) => format!("{e:?}") };
        writeln!(w, "{i} {kind} {shape} {m} | {:?} | {:?} | {:?}", boundary_material_sign_loops(&surface, &ls, band), iso_rectangle_sides(&surface, ls[0], band), require_one_chart_branch(&surface, ls[0], band)).unwrap();
        if kind == 0 { if let Ok(s) = seam_loops(&surface, &ls, &ls, band) {
            writeln!(w, "  seam {:?} {:?}", sphere_region_material_sign(&s, band).map_err(|_| "E"), sphere_region_cover(&s, &[(sense.same_sense(), 0..ls.len())], band).map_err(|_| "E")).unwrap(); } }
    }
}
#[test]
#[ignore = "review probe"]
fn dump_bits() {
    let mut w = std::io::BufWriter::new(std::fs::File::create(std::env::var("REVIEW_BITS").unwrap()).unwrap());
    run::<f64>(&mut w, 1, |x| x);
    run::<Interval>(&mut w, 2, Interval::from_f64);
    run::<Interval>(&mut w, 3, |x| Interval::from_bounds(x * (1. - 1e-8), x * (1. + 1e-8)));
    run::<Dual64>(&mut w, 4, Dual64::variable);
}
