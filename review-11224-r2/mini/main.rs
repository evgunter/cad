//! The section alone, through the ssi doors: `mini <family> <first> <n> [near]`.
//! family: ct cylinder-torus, st sphere-torus, kt cone-torus, tt torus-torus, cs cylinder-sphere.
use geom::Surface;
use geom_brep::{SsiDomain, ssi};
use geom_core::{Band, Point3, Tol, Vec3};
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn u(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64) }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.u(-1., 1.), self.u(-1., 1.), self.u(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v * (1.0 / n); }
        }
    }
}
fn frame(o: Point3<f64>, a: Vec3<f64>) -> geom::Frame<f64> { let a = a.normalize(); geom::Frame::new(o, a, a.orthonormal_basis().0) }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (f, n): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let near = a.get(3).is_some();
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    for k in f..f + n {
        let mut g = Rng(k.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ 0x77);
        let r = g.u(0.08, 0.45);
        let big = r + g.u(0.15, 1.1);
        let torus = Surface::Torus { frame: frame(Point3::origin(), Vec3::unit_z()), ring: geom::RingTorus::fixture(big, r, t) };
        // a point on the torus and its normal
        let (s, c) = g.u(0., 6.283).sin_cos();
        let (sv, cv) = g.u(0., 6.283).sin_cos();
        let nrm = Vec3::new(cv * c, cv * s, sv);
        let p = Point3::new(big * c, big * s, 0.) + nrm * r;
        let rad = g.u(0.08, 0.8);
        // the partner's normal at the point it shares: `near` tilts it off the first's by little
        let nb = if near { (nrm * (if g.next() % 2 == 0 { 1. } else { -1. }) + g.unit() * 10f64.powf(-g.u(0.5, 3.5))).normalize() } else { g.unit() };
        let ax = nb.cross(g.unit()).normalize();
        let p = p + nrm * if near { 10f64.powf(-g.u(1.5, 4.5)) * (if g.next() % 2 == 0 { 1. } else { -1. }) } else { 0. };
        let radius = geom::Radius::fixture(rad, t);
        let cyl = Surface::Cylinder { frame: frame(p - nb * rad, ax), radius };
        let sph = Surface::Sphere { frame: frame(p - nb * rad, ax), radius };
        let r2 = g.u(0.08, 0.3);
        let tor2 = Surface::Torus { frame: frame(p - nb * r2 - nb.cross(ax) * 0. - nb * (r2 + 0.3), ax), ring: geom::RingTorus::fixture(r2 + 0.3 , r2, t) };
        let half = g.u(0.15, 1.2);
        // the cone whose wall passes p with normal nb: its axis nb·sin + ax·cos turned, its apex up the generator
        let gen_ = ax; // the generator's direction at p
        let axis = (gen_ * half.cos() - nb * half.sin()).normalize();
        let cone = Surface::Cone { frame: frame(p - gen_ * g.u(0.5, 2.0), axis), slope: geom::ConeSlope::fixture_half_angle(half) };
        let d = |h: f64| SsiDomain { center: Point3::origin(), half_extent: h, extent: h, floor_scale: 1.0 };
        let clock = std::time::Instant::now();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match a[0].as_str() {
            "ct" => ssi::cylinder_torus_ssi(&cyl, &torus, d(big + 0.5), band),
            "st" => ssi::sphere_torus_ssi(&sph, &torus, d(big + 0.5), band),
            "kt" => ssi::cone_torus_ssi(&cone, &torus, d(big + 0.5), band),
            "tt" => ssi::torus_torus_ssi(&torus, &tor2, d(big + 0.5), band),
            _ => {
                let c = Surface::Cylinder { frame: frame(Point3::origin(), Vec3::unit_z()), radius: geom::Radius::fixture(big, t) };
                let nrm = Vec3::new(c_(k).0, c_(k).1, 0.);
                let p = Point3::origin() + nrm * big;
                let nb = if near { (nrm + g.unit() * 10f64.powf(-g.u(0.5, 3.5))).normalize() } else { g.unit() };
                let off = if near { 10f64.powf(-g.u(1.5, 5.0)) } else { 0. };
                let s = Surface::Sphere { frame: frame(p + nrm * off - nb * rad, Vec3::unit_y()), radius };
                ssi::cylinder_sphere_ssi(&c, &s, d(big + 2. * rad + 0.5), band)
            }
        }));
        let dt = clock.elapsed().as_secs_f64();
        let line = match r {
            Err(_) => "PANIC".into(),
            Ok(Err(e)) => format!("ERR {}", format!("{e:?}").replace('\n', " ").chars().take(110).collect::<String>()),
            Ok(Ok(o)) => {
                let mut b: Vec<_> = o.branches.iter().map(|b| {
                    let c = b.certificate();
                    let rad = match c.tube { ssi::SsiTube::Spatial { radius, .. } => radius, _ => f64::NAN };
                    let n = b.net().knot_values().breakpoints().count() - 1;
                    (rad, format!("r={rad:.2e}/b={}/s={n}/tv={:.1e}/h={:.1e}", c.tube_boxes, c.tube_transversality, c.hull_sup))
                }).collect();
                b.sort_by(|x, y| x.0.total_cmp(&y.0));
                format!("OK n={} cells={} {}", b.len(), o.exhaustiveness.examined, b.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(" "))
            }
        };
        println!("{k}\t{dt:.3}\t{line}");
    }
}
fn c_(k: u64) -> (f64, f64) { let a = k as f64 * 0.7; (a.cos(), a.sin()) }
