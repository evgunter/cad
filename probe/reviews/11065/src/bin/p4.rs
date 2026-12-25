//! Claims 2 and 4: a randomized set of cuts, re-cuts, moves and Booleans; `REV_PROBE=1`
//! makes the instrumented `joined_spec` print each join's far parameter by statement, bits, walk.
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support as ts;
use topo::AtRestBody;
struct R(u64);
impl R {
    fn n(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n() }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.u(-1.0, 1.0), self.u(-1.0, 1.0), self.u(-1.0, 1.0));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v / n; }
        }
    }
}
type B = AtRestBody<f64>;
fn fin(b: topo::Body<f64>, tol: Tol) -> Option<B> { topo::finish(topo::Built::of(b), tol).ok() }
fn cyl(r: f64, h: f64, tol: Tol) -> topo::Body<f64> {
    ts::prism(vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)], h, tol)
}
fn turned(b: &topo::Body<f64>, r: &mut R, tol: Tol) -> topo::Body<f64> {
    let t = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), r.dir(), r.u(-3.0, 3.0));
    topo::transform_rigid(b, &geom_core::test_support::rigid(&t, tol)).unwrap()
}
fn cut(b: &B, at: Point3<f64>, n: Vec3<f64>, tol: Tol) -> Vec<B> {
    let plane = topo::test_support::split_plane(at, n, tol);
    match topo::splitting::split(b, &plane, tol) {
        Ok(p) => [p.above.body().cloned(), p.below.body().cloned()].into_iter().flatten().collect(),
        Err(e) => { eprintln!("REFUSED|cut|{}", format!("{e:?}").chars().take(60).collect::<String>()); vec![] }
    }
}
fn one(seed: u64) {
    let tol = Tol::witness();
    let mut r = R(seed.wrapping_mul(0x1234_5678_9ABC_DEF1));
    let (rad, h) = (r.u(0.5, 2.0), r.u(0.5, 2.0));
    let mode = seed % 6;
    let pts = |r: &mut R| Point3::new(r.u(-0.7, 0.7) * rad, r.u(-0.7, 0.7) * rad, r.u(0.1, 0.9) * h);
    match mode {
        // A plane that touches the rim, exactly or near it.
        0 | 1 => {
            let Some(b) = fin(cyl(rad, h, tol), tol) else { return };
            let psi = 10f64.powf(r.u(-4.0, 0.0));
            let phi = r.u(-3.1, 3.1);
            let l = if mode == 0 { 0.0 } else { r.u(-0.4, 0.4) };
            let (c, s) = (phi.cos(), phi.sin());
            let at = Point3::new(c * rad, s * rad, 0.0) + Vec3::new(-s, c, 0.0) * (l * rad);
            let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
            for p in cut(&b, at, n, tol) {
                let (at, n) = (pts(&mut r), r.dir());
                cut(&p, at, n, tol);
            }
        }
        2 => {
            let c = cyl(rad, h, tol);
            let Some(b) = fin(turned(&c, &mut r, tol), tol) else { return };
            for _ in 0..2 {
                let Some((_, v)) = b.vertices().next().map(|(k, v)| (k, v.point)) else { return };
                let base = *b.get_point(v).unwrap();
                let at = base + r.dir() * r.u(0.0, rad);
                for p in cut(&b, at, r.dir(), tol) { cut(&p, base + r.dir() * r.u(0.0, rad), r.dir(), tol); }
            }
        }
        3 => {
            let c = Vec3::new(r.u(-0.3, 0.3), r.u(-0.3, 0.3), r.u(-0.3, 0.3));
            let Some(b) = fin(ts::ball_poled_z(rad, c, tol), tol) else { return };
            let q = |r: &mut R| Point3::origin() + c + r.dir() * (r.u(0.0, 0.8) * rad);
            for p in cut(&b, q(&mut r), r.dir(), tol) { cut(&p, q(&mut r), r.dir(), tol); }
        }
        _ => {
            let (Some(a), b) = (fin(cyl(rad, h, tol), tol), cyl(r.u(0.2, 0.9) * rad, r.u(0.5, 3.0), tol)) else { return };
            let b = if mode == 4 { turned(&b, &mut r, tol) } else {
                let m = r.u(0.1, 1.0);
                ts::brick((r.u(-2.0, -0.1), r.u(0.1, 2.0)), (r.u(-2.0, -0.1), r.u(0.1, 2.0)), (-0.5, m), tol)
            };
            let b = if mode == 5 && r.n() < 0.7 { turned(&b, &mut r, tol) } else { b };
            let Some(b) = fin(b, tol) else { return };
            for (i, got) in [topo::union(&a, &b, tol), topo::subtract(&a, &b, tol), topo::intersect(&a, &b, tol)].into_iter().enumerate() {
                match got {
                    Ok(g) => if let Some(g) = g.body() { cut(&g.body, pts(&mut r), r.dir(), tol); },
                    Err(e) => eprintln!("REFUSED|bool{i}|{}", format!("{e:?}").chars().take(60).collect::<String>()),
                }
            }
        }
    }
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (from, secs) = (a[0], a[1]);
    let t0 = std::time::Instant::now();
    let mut seed = from;
    while t0.elapsed().as_secs() < secs {
        eprintln!("SEED|{seed}");
        if std::panic::catch_unwind(|| one(seed)).is_err() { eprintln!("PANIC|{seed}"); }
        seed += 1;
    }
    eprintln!("DONE|{}", seed - from);
}
