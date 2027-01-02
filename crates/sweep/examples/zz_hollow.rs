//! Probe: hollow rings at R/r 1e4..1e5, built and read.
use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve};
use test_utils::fuzz::Rng;
use topo::{SolidContainment as S, point_in_solid};
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut rng = Rng::from_seed(a[3] as u64);
    for i in 0..a[0] as usize {
        let big = rng.log_uniform(1.0, 300.0);
        let r = big / rng.log_uniform(a[1], a[2]);
        let wall = band.escalate() * rng.log_uniform(1.1, 10.0);
        let y = rng.range(-300.0, 300.0) * rng.unit();
        let pts: Vec<(f64, f64, f64)> = (0..4).map(|_| (rng.range(0.0, 6.28), rng.range(0.0, 6.28), rng.log_uniform(1.5, 30.0))).collect();
        if wall > 0.3 * r { continue; }
        let circle = |r: f64, b: f64| bulge_loop(vec![(Point2::new(big, y - b * r), b), (Point2::new(big, y + b * r), b)]);
        let made = [1.0, -1.0].iter().find_map(|&b| Profile::new(SketchPlane::xy(), vec![circle(r, 1.0), circle(r - wall, b)]).validate(tol).ok());
        let Some(made) = made else { println!("H {i} PROFILE"); continue };
        let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
        let body = match revolve(&made, axis, Revolution::Full, tol) {
            Ok(b) => b.body.into_body(),
            Err(e) => { println!("H {i} REVOLVE {}", format!("{e:?}").chars().take(60).collect::<String>()); continue }
        };
        let body = match topo::finish(topo::Built::of(body), tol) {
            Ok(b) => b,
            Err(e) => { println!("H {i} FINISH {}", format!("{e:?}").chars().take(160).collect::<String>()); continue }
        };
        let mut said = String::new();
        for (u, v, far) in pts {
            let out = Vec3::new(u.cos(), 0.0, u.sin());
            for rho in [0.5 * r, r * far] {
                let q = Point3::new(0.0, y, 0.0) + out * (big + rho * v.cos()) + Vec3::unit_y() * (rho * v.sin());
                said.push(match point_in_solid(&body, q, band, tol) { Ok(S::Out) => '.', Ok(_) => 'W', Err(_) => '?' });
            }
        }
        println!("H {i} BUILT {said}");
    }
}
