#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at};
#[test]
fn zz_tilt() {
    let t = Tol::witness();
    let eps = t.eps();
    let arcs = |n: usize, r: f64| { let a = std::f64::consts::TAU / n as f64; vec![bulge_loop((0..n).map(|i| { let p = a * i as f64; (Point2::new(r * p.cos(), r * p.sin()), (a / 4.0).tan()) }).collect())] };
    let say = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r { Err(e) => format!("ERR {e:?}"), Ok(b) => { let b = b.body().unwrap(); format!("t3 {} {:?}", topo::validate_geometric(&b.body, t).is_ok(), topo::mass_properties(&b.body, t, topo::test_support::pinned_resolution(t)).ok().map(|m| (m.enclosure.volume, m.enclosure.volume_pad))) } };
    let s: Vec<_> = [1.0, 1.4, 1.4, 1.0].iter().map(|&r| arcs(4, r)).collect();
    let a = finished("w", sweep::loft_body::<f64>(&s, &stacked_at(&[0.0, 1.0, 2.0, 3.0]), 2, t).unwrap().body.into_body(), t);
    if std::env::var("POCKET").is_ok() {
        for cuts in [(0.2, 0.7)] {
        let barrel = finished("s", topo::test_support::barrel_solid(&topo::test_support::straight_barrel(), cuts, t), t);
        for y in [0.0, -0.01, 0.02] { for k in [0, 1, 2] {
            let th = std::f64::consts::PI / 8.0 * f64::from(k);
            let m = sweep::test_support::sketch_from_axes(Point3::new(0.0, 0.0, 0.0), Vec3::new(th.cos(), th.sin(), 0.0), Vec3::new(-th.sin(), th.cos(), 0.0), t).frame();
            let b = finished("b", topo::transform_rigid(&brick::<f64>((0.7, 3.0), (y, 0.3), (0.3, 0.7), t), &m).unwrap(), t);
            println!("PK {eps:e} knot {k} y {y}: sub {:.260}", say(topo::subtract(&barrel, &b, t)));
            println!("PK {eps:e} knot {k} y {y}: meet {:.260}", say(topo::intersect(&barrel, &b, t)));
        }
        } }
        return;
    }
    for (z, nx) in [(1.5, 0.3_f64), (1.5, 0.2), (1.5, 0.4), (1.4, 0.3), (1.3, 0.3), (1.45, 0.2), (1.2, 0.05)] {
        let m = sweep::test_support::sketch_from_axes(Point3::new(0.0, 0.0, z), Vec3::new(1.0, 0.0, -nx), Vec3::new(0.0, 1.0, 0.0), t).frame();
        let b = finished("b", topo::transform_rigid(&brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (0.0, 12.0), t), &m).unwrap(), t);
        println!("TL {eps:e} z {z} nx {nx}: {}", say(topo::intersect(&a, &b, t)));
    }
}
