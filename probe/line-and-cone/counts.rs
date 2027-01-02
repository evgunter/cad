use geom_brep::curve_face::line_quadric::line_cone_roots;
use geom_core::{Affine3, Band, Point2, Point3, Tol, UnitVec3, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult};
type F = AtRestBody<f64>;
struct R(u64);
impl R { fn u(&mut self, a: f64, b: f64) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); a + (b - a) * ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 } fn k(&mut self, n: usize) -> usize { (self.u(0., n as f64) as usize).min(n - 1) } }
fn tol() -> Tol { Tol::witness() }
fn ring(pts: &[(f64, f64)], rev: Revolution<f64>) -> F { finished("ring", revolved_about_y(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), rev, tol()), tol()) }
fn moved(b: &F, m: &Affine3<f64>) -> F { finished("t", topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol())).unwrap(), tol()) }
fn nums(s: &str) -> Vec<f64> { s.split(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c))).filter_map(|t| t.parse().ok()).collect() }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect(); let n: usize = a[2].parse().unwrap(); let mut r = R(77);
    match a[1].as_str() {
        "roots" => for i in 0..n {
            let e = [1e-6, 1e-9, 1.37e-12][i % 3]; let size = 10f64.powf(r.u(-3., 3.)); let slope = 10f64.powf(r.u(-2., 2.));
            let axis = UnitVec3::along(Vec3::new(r.u(-1., 1.), r.u(-1., 1.), r.u(0.1, 1.))); let apex = Point3::new(r.u(-1., 1.), r.u(-1., 1.), r.u(-1., 1.));
            let mut p = |s: f64| Vec3::new(r.u(-s, s), r.u(-s, s), r.u(-s, s)); let (from, to) = (p(size), p(size));
            let line = geom::Line { origin: apex + from, dir: UnitVec3::along(to - from) }; let run = (0., (to - from).norm());
            let cone = geom::Line { origin: apex, dir: axis };
            let got = std::panic::catch_unwind(|| line_cone_roots(line, (cone, geom::ConeSlope::fixture(slope)), run, Band::new(e, 10. * e).unwrap()));
            let s = match got { Err(_) => "panic".into(), Ok(Err(_)) => "in band".to_string(), Ok(Ok(Err(e))) => format!("{e:?}"), Ok(Ok(Ok(x))) => { let v = nums(&format!("{x:?}")); let mut ts: Vec<f64> = v.chunks(2).map(|c| c[0]).filter(|&t| t >= 0. && t <= run.1).collect(); ts.sort_by(f64::total_cmp); format!("roots {}", ts.iter().map(|t| format!("{t:e}")).collect::<Vec<_>>().join(" ")) } };
            println!("{i} {e:e} {} {s}", run.1);
        },
        "rays" => {
            let mut bodies: Vec<F> = vec![];
            for k in 0..12 { let (h, r0, r1) = (r.u(0.3, 3.), r.u(0., 1.5), r.u(0.2, 2.)); let pts = if k % 4 == 0 { vec![(0., 0.), (r1, h), (0., h)] } else if k % 4 == 1 { let t = 0.4 * r0.min(r1); vec![(r0 - t, 0.), (r0, 0.), (r1, h), (r1 - t, h)] } else { vec![(0., 0.), (r0.max(0.1), 0.), (r1, h), (0., h)] };
                let b = ring(&pts, if k % 3 == 0 { Revolution::Partial(1.9) } else { Revolution::Full });
                // An axis at the half-angle off a schedule ray: its generators run along x.
                let half = ((r1 - pts[if k % 4 == 1 { 1 } else if k % 4 == 0 { 0 } else { 1 }].0) / h).atan();
                let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0., 0., 1.), if k % 2 == 0 { std::f64::consts::FRAC_PI_2 - half } else { r.u(0., 3.) }); bodies.push(moved(&b, &m)); }
            for i in 0..n { let b = &bodies[i % 12]; let p = Point3::new(r.u(-2.5, 2.5), r.u(-2.5, 2.5), r.u(-2.5, 2.5)); let s = std::panic::catch_unwind(|| format!("{:?}", topo::point_in_solid(b, p, Band::linear(tol()).unwrap(), tol()))).unwrap_or("panic".into()); println!("{i} {}", s.chars().take(60).collect::<String>()); }
        }
        _ => for i in 0..n { // tubes
            let (r0, h) = (r.u(0.1, 0.6), r.u(0.3, 1.2)); let (t, s) = (r.u(0.04, 0.2), if i % 4 == 0 { 0. } else { r.u(-0.4, 0.6) }); let r1 = (r0 + s * h).max(0.05); let tube = ring(&[(r0, 0.), (r0 + t, 0.), (r1 + t, h), (r1, h)], Revolution::Full);
            let tilt = if i % 3 == 0 { 0. } else { r.u(0., 1.3) }; let at = h * r.u(0.3, 0.7); let up = finished("b", brick::<f64>((-9., 9.), (at, 9.), (-9., 9.), tol()), tol());
            let m = Affine3::rotation_about_axis(Point3::new(0., at, 0.), Vec3::new(r.u(-1., 1.), 0., 1.).normalize(), tilt); let block = moved(&up, &m);
            let vol = |b: &F| topo::test_support::pinned_volume("v", b, tol()).volume;
            let s = std::panic::catch_unwind(|| { let (Ok(BooleanResult::Body(lo)), Ok(BooleanResult::Body(hi))) = (topo::subtract(&tube, &block, tol()), topo::intersect(&tube, &block, tol())) else { return "no halves".to_string() };
                let one = |x: &F, y: &F| match topo::union(x, y, tol()) { Ok(BooleanResult::Body(u)) => { let ok = (vol(&u.body) - vol(&tube)).abs() < 1e-7 && u.body.solids().count() == 1 && topo::validate_pseudomanifold(&u.body, u.contacts(), tol()).is_ok(); if ok { "right".to_string() } else { format!("WRONG {} solids V {} of {}", u.body.solids().count(), vol(&u.body), vol(&tube)) } } Ok(_) => "empty".into(), Err(e) => format!("{e:?}").chars().take(40).collect() };
                format!("{} / {}", one(&lo.body, &hi.body), one(&hi.body, &lo.body)) }).unwrap_or("panic".into());
            println!("{i} straight {} level {} : {s}", r1 == r0, tilt == 0.);
        },
    }
}
