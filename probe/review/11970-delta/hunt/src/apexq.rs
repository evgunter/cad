#![allow(clippy::all)]
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use sweep::test_support as st;
fn run(b: &topo::AtRestBody<f64>, at: Point3<f64>, n: Vec3<f64>, what: &str) {
    let tol = Tol::witness(); let plane = topo::test_support::split_plane(at, n, tol);
    let r = topo::split(b, &plane, tol);
    let s = match &r { Ok(r) => { let v = |p: &topo::splitting::SplitPart<f64>| match p { topo::splitting::SplitPart::Body(b) => topo::mass_properties_structural(b, tol).unwrap().volume, _ => 0.0 }; format!("ok {:.5} {:.5}", v(&r.above), v(&r.below)) } Err(e) => format!("{e:?}").chars().take(110).collect() };
    let e = topo::vertex_sides(b, &plane, tol).ok().map(|(sides, _)| { let v = b.vertices().find(|(_, v)| (*b.get_point(v.point).unwrap() - at).norm() < 1e-12).unwrap().0;
        topo::classify_neighborhood(b, &plane, &sides, v, Band::linear(tol).unwrap()).map(|g| g.iter().map(|e| (e.real, e.class)).collect::<Vec<_>>()).map_err(|e| format!("{e:?}").chars().take(60).collect::<String>()) });
    println!("{what}: {s} | {e:?}");
}
#[test]
fn q() {
    let tol = Tol::witness(); let p = |x, y| (Point2::new(x, y), 0.0);
    let a = 30f64.to_radians();
    let cone = st::at_rest(&st::revolved_about_y(vec![p(0.0, 0.0), p(a.tan(), 0.0), p(0.0, 1.0)], sweep::Revolution::Full, tol), tol);
    for t in [0.0f64, 0.3, 3.14159265358979] { let m = Vec3::new(a.cos() * t.cos(), a.sin(), -a.cos() * t.sin()); run(&cone, Point3::new(0.0, 1.0, 0.0), m + Vec3::new(-t.sin(), 0.0, -t.cos()) * 1e-3, &format!("cone azimuth {t:.2} turned 1e-3")); }
    // a pit, whole and in a wedge, grazed along its rulings
    for turn in [7.0, 2.5, 4.0] { let rev = if turn > 6.2 { sweep::Revolution::Full } else { sweep::Revolution::Partial(turn) };
        let pit = st::at_rest(&st::revolved_about_y(vec![p(0.0, 0.0), p(2.0, 0.0), p(2.0, 3.0), p(1.0, 3.0), p(0.0, 1.0)], rev, tol), tol);
        let a = 0.5f64.atan();
        for t in [0.0f64, 0.3, 1.2, 2.0] { for s in [1.0, -1.0] { run(&pit, Point3::new(0.0, 1.0, 0.0), Vec3::new(-a.cos() * t.cos(), a.sin(), a.cos() * t.sin()) * s, &format!("pit {turn} grazed at {t} {s}")); } } }
}
