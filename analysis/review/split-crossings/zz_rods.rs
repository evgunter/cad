//! Review probe: two round rods whose axes cross at right angles, `RODS=r1,r2;..`.
#![allow(clippy::all, clippy::unwrap_used, clippy::panic, unused, unreachable_pub)]
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, extruded, sketch_from_axes};
#[test]
fn rods() {
    let t = Tol::witness();
    let rod = |o: Point3<f64>, u: Vec3<f64>, v: Vec3<f64>, r: f64, h: f64| at_rest(&extruded(sketch_from_axes(o, u, v, t), vec![bulge_loop(vec![(Point2::new(r, 0.), 1.0), (Point2::new(-r, 0.), 1.0)])], h, t), t);
    for s in std::env::var("RODS").unwrap().split(';') {
        let q: Vec<f64> = s.split(',').map(|x| x.parse().unwrap()).collect();
        let z0 = std::env::var("Z0").map_or(-1., |z| z.parse::<f64>().unwrap());
        let a = rod(Point3::new(0., 0., z0), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.), q[0], 4.);
        let b = rod(Point3::new(0., -3., z0 + 2.), Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.), q[1], 6.);
        let home = |r: f64, h: f64| rod(Point3::origin(), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.), r, h);
        let put = |b: &topo::AtRestBody<f64>, m: geom_core::Affine3<f64>| sweep::test_support::finished("put", topo::transform_rigid(b, &geom_core::test_support::rigid(&m, t)).unwrap(), t);
        let (pa, pb) = (put(&home(q[0], 4.), geom_core::Affine3::translation(Vec3::new(0., 0., -1.))), put(&home(q[1], 6.), geom_core::Affine3::from_parts(geom_core::Mat3::from_cols(Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.)), Vec3::new(0., -3., 1.))));
        for (what, a, b) in [("drawn in place", &a, &b)] { let _ = (&pa, &pb);
        let ms: [topo::NaryMember<f64>; 2] = [topo::NaryMember { body: a, rank: 0 }, topo::NaryMember { body: b, rank: 1 }];
        let n = topo::nary_boolean(topo::NaryOp::Union, &ms, topo::SweepStrategy::Realized, t);
        println!("{s} {what}, nary: {}", match &n.end { topo::NaryEnd::Refused(e) => e.error().map_or("?".into(), |e| e.to_string().chars().take(110).collect::<String>()), _ => "ok".into() });
        let r = match topo::boolean_op_with(topo::BooleanOp::Union, a, b, topo::SweepStrategy::Realized, t) { Ok(r) => format!("ok {:.6}", topo::test_support::pinned_volume("x", &r.body().unwrap().body, t).volume), Err(e) => format!("REFUSES {}", e.to_string().replace('\n', " ").chars().take(170).collect::<String>()) };
        println!("{s} {what}, pair: {r}"); }
    }
}
