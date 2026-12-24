//! Claims 5, 6: the stated floor against dense samples of exact arcs.
use geom::{NurbsCurve3, Surface};
use geom_brep::intersect::tube_bounds;
use geom_core::{Affine3, Band, KnotVector, Point3, Vec3};
use test_utils::fuzz::Rng;

fn frame(o: Point3<f64>, n: Vec3<f64>) -> geom::Frame<f64> { let n = n.normalize(); let u = if n.x.abs() < 0.9 { Vec3::unit_x() } else { Vec3::unit_y() }; geom::Frame::new(o, n, (u - n * u.dot(n)).normalize()) }
fn hom(p: [Vec3<f64>; 3], w: [f64; 3]) -> NurbsCurve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    NurbsCurve3::new(k, (0..3).map(|i| Point3::origin() + p[i] * (1.0 / w[i])).collect(), w.to_vec()).unwrap()
}
fn main() {
    let count: usize = std::env::args().nth(1).map_or(3000, |s| s.parse().unwrap());
    let seed: u64 = std::env::args().nth(2).map_or(1, |s| s.parse().unwrap());
    let (mut said, mut over) = ([0; 4], 0); let mut worst = 0.0f64; let mut ratios = vec![]; let mut most = 0.0f64;
    for case in 0..count {
        let mut r = Rng::from_seed(seed.wrapping_mul(0x9e3779b97f4a7c15) ^ case as u64);
        let class = case % 4;
        let eps = [1e-9, 1e-12, 1e-6][r.below(3)];
        let far = [0.0, 1.0, 1e3, 1e5][r.below(4)];
        let axis = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)).normalize();
        let by = Affine3::translation(axis * far) * Affine3::rotation_about_axis(Point3::origin(), axis, r.range(0.0, 6.3) * (r.below(4) != 0) as u8 as f64);
        let size = r.log_uniform(1e-2, 1e2);
        let phi0 = r.range(0.0, 6.3); let h = r.log_uniform(1e-3, 1.5);
        let (m, phi1) = (phi0 + h, phi0 + 2.0 * h);
        // homogeneous control of the unit circle's arc, and the sampled angles
        let circ = [(phi0.cos(), phi0.sin(), 1.0), (m.cos(), m.sin(), h.cos()), (phi1.cos(), phi1.sin(), 1.0)];
        let z = Vec3::unit_z();
        let (s1, s2, arc, sine): (Surface<f64>, Surface<f64>, NurbsCurve3<f64>, Box<dyn Fn(f64) -> f64>) = match class {
            0 | 1 => { // plane by cone, any plane
                let alpha = if r.below(3) == 0 { r.log_uniform(0.01, 0.2) } else { r.range(0.1, 1.4) };
                let phi = match r.below(5) { 0 => std::f64::consts::FRAC_PI_2 - alpha, 1 => std::f64::consts::FRAC_PI_2, 2 => std::f64::consts::FRAC_PI_2 - alpha + r.log_uniform(1e-8, 1e-1) * if r.below(2) == 0 { 1.0 } else { -1.0 }, _ => r.range(0.0, 3.1) };
                let n = Vec3::new(phi.sin(), 0.0, phi.cos());
                let delta = size * r.log_uniform(1e-6, 1.0);
                let g = |c: (f64, f64, f64)| Vec3::new(alpha.sin() * c.0, alpha.sin() * c.1, alpha.cos() * c.2);
                let mut w = circ.map(|c| n.dot(g(c)));
                if w[0].signum() != w[2].signum() || w[1].signum() != w[0].signum() { continue }
                let mut pts = circ.map(|c| g(c) * delta);
                if w[0] < 0.0 { w = w.map(|x| -x); pts = pts.map(|x| -x); }
                let top = w.iter().fold(0.0f64, |a, &b| a.max(b)); if w.iter().any(|&x| x < 1e-7 * top) { continue }
                if pts[0].norm() / w[0] > 1e4 || pts[2].norm() / w[2] > 1e4 { continue }
                let cone = Surface::Cone { frame: frame(by.transform_point(Point3::origin()), by.transform_vec(z)), half_angle: geom::HalfAngle::fixture(alpha) };
                let pl = Surface::Plane { frame: frame(by.transform_point(Point3::origin() + n * delta), by.transform_vec(n)) };
                (pl, cone, hom(pts, w), Box::new(move |f| { let l = Vec3::new(alpha.cos() * f.cos(), alpha.cos() * f.sin(), -alpha.sin()); l.cross(n).norm() }))
            }
            2 => { // plane by cylinder
                let tilt = if r.below(2) == 0 { r.range(0.0, 1.5) } else { std::f64::consts::FRAC_PI_2 - r.log_uniform(1e-4, 0.5) };
                let n = Vec3::new(tilt.sin(), 0.0, tilt.cos());
                let g = move |c: (f64, f64, f64)| Vec3::new(size * c.0, size * c.1, -size * c.0 * tilt.tan());
                let cyl = Surface::Cylinder { frame: frame(by.transform_point(Point3::origin()), by.transform_vec(z)), radius: geom::Radius::fixture(size, geom_core::Tol::witness()) };
                let pl = Surface::Plane { frame: frame(by.transform_point(Point3::origin()), by.transform_vec(n)) };
                (pl, cyl, hom(circ.map(g), circ.map(|c| c.2)), Box::new(move |f| Vec3::new(f.cos(), f.sin(), 0.0).cross(n).norm()))
            }
            _ => { // equal cylinders, their ellipse, a run up to the touch now and then
                let between = r.range(0.05, 1.5);
                let (a1, a2) = (Vec3::new(between.cos(), between.sin(), 0.0), Vec3::new(between.cos(), -between.sin(), 0.0));
                let (st, end) = if r.below(2) == 0 { (phi0, phi1) } else { let e = std::f64::consts::FRAC_PI_2 - [0.0, 1.0][r.below(2)] * r.log_uniform(1e-8, 1e-1); (e - 2.0 * h, e) };
                let mid = 0.5 * (st + end);
                let circ = [(st.cos(), st.sin(), 1.0), (mid.cos(), mid.sin(), h.cos()), (end.cos(), end.sin(), 1.0)];
                // the plane y = 0 holds one ellipse: (x, 0, z), x·sin(between) = R cos f
                let g = |c: (f64, f64, f64)| Vec3::new(size * c.0 / between.sin(), 0.0, size * c.1);
                let cyl = |a: Vec3<f64>| Surface::Cylinder { frame: frame(by.transform_point(Point3::origin()), by.transform_vec(a)), radius: geom::Radius::fixture(size, geom_core::Tol::witness()) };
                let nrm = move |a: Vec3<f64>, y: Vec3<f64>| (y - a * y.dot(a)).normalize();
                let sh = phi0 - st; let _ = sh; let (s0, slope) = (st, (end - st) / (phi1 - phi0));
                (cyl(a1), cyl(a2), hom(circ.map(g), circ.map(|c| c.2)), Box::new(move |f| { let f = s0 + (f - phi0) * slope; let y = Vec3::new(f.cos() / between.sin(), 0.0, f.sin()); nrm(a1, y).cross(nrm(a2, y)).norm() }))
            }
        };
        if h.cos() <= 0.02 { continue }
        let arc = NurbsCurve3::new(arc.knot_values().clone(), arc.control().iter().map(|&q| by.transform_point(q)).collect(), arc.weights().to_vec()).unwrap();
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let clock = std::time::Instant::now();
        let got = tube_bounds(&arc, arc.domain(), &s1, &s2, band);
        let ms = clock.elapsed().as_secs_f64() * 1e3; most = most.max(ms);
        let least = (0..=20000).map(|i| sine(phi0 + (phi1 - phi0) * f64::from(i) / 20000.0)).fold(f64::INFINITY, f64::min);
        match got {
            Ok(b) => { said[class] += 1; ratios.push(b.sin_floor / least); worst = worst.max(b.sin_floor / least);
                if b.sin_floor > least * (1.0 + 1e-9) + 1e-15 * (far / size.min(1.0) + 1.0) * 10.0 { over += 1; println!("OVER case {case} class {class} floor {:e} least {least:e} far {far} eps {eps:e}", b.sin_floor); }
                println!("{case} {class} ok {:e} {least:e} ms {ms:.2}", b.sin_floor); }
            Err(e) => println!("{case} {class} no least {least:e} {e} ms {ms:.2}"),
        }
    }
    ratios.sort_by(f64::total_cmp);
    eprintln!("said {said:?}, over {over}, greatest floor/least {worst}, slowest {most:.1} ms; floor/least min {:.3} p10 {:.3} p50 {:.3}", ratios[0], ratios[ratios.len() / 10], ratios[ratios.len() / 2]);
}
