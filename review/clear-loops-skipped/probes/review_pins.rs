//! Review figure: a cylinder of radius 0.5 united with a comb of n pins of radius 0.2 through it.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used)]
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::test_support::{extruded, finished, sketch_at};
use topo::Body;

fn rod(r: f64, h: f64) -> Body<f64> {
    let t = Tol::witness();
    extruded(sketch_at(0.0), vec![profile::circle(Point2::new(0.0, 0.0), r, t).unwrap().into()], h, t)
}

fn main() {
    let t = Tol::witness();
    for n in std::env::args().skip(1).map(|n| n.parse::<usize>().unwrap()) {
        let mut comb: Option<topo::AtRestBody<f64>> = None;
        let tall = 0.7 * n as f64 + 0.3;
        let plate: Body<f64> = topo::test_support::brick((-2.0, -1.5), (-0.4, 0.4), (0.05, tall - 0.05), t);
        comb.replace(finished("plate", plate, t));
        for i in 0..n {
            let m = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::unit_y(), core::f64::consts::FRAC_PI_2)
                .and_then(|m| m.translated(Vec3::new(-1.7, 0.0, 0.5 + 0.7 * i as f64))).unwrap();
            let pin = finished("pin", topo::transform_rigid(&rod(0.2, 2.7), &m).unwrap(), t);
            let next = topo::union(comb.as_ref().unwrap(), &pin, t).unwrap();
            comb = Some(finished("comb", next.body().unwrap().body.clone().into_body(), t));
        }
        let post = {
            let turn = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::unit_z(), core::f64::consts::FRAC_PI_2).unwrap();
            finished("post", topo::transform_rigid(&rod(0.5, tall), &turn).unwrap(), t)
        };
        let _ = topo::review_counts();
        let from = std::time::Instant::now();
        let out = topo::union(&post, comb.as_ref().unwrap(), t).unwrap();
        let took = from.elapsed();
        let _whole = finished("united", out.body().unwrap().body.clone().into_body(), t);
        let [asked, crossed, nanos] = topo::review_counts();
        let body = &out.body().unwrap().body;
        if n == 1 { for (k, fc) in body.faces() { println!("  {k:?} {:?} rings {}", body.get_surface(fc.surface).map(|s| s.kind()).ok(), fc.rings.len()); } }
        println!("pins {n}: {} faces, readings {asked}, edges crossed {crossed}, in the readings {:.3} s of {:.3} s", body.faces().count(), nanos as f64 / 1e9, took.as_secs_f64());
    }
}
