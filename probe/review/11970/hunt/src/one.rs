use crate::common::*;
use geom_core::{Point2, Point3, Vec3, Band};
use sweep::test_support as st;
pub fn apex() {
    // the cone's outward normal along the ruling at azimuth t is (cos a cos t, -sin a, -cos a sin t), tan a = slope
    for (slope, name) in [((1.5, 0.5), "wide"), ((1.0, 1.0), "45"), ((0.5, 1.5), "narrow")] {
        for turn in [2.5, 4.0, 6.283185307179586] {
            let rev = if turn > 6.2 { sweep::Revolution::Full } else { sweep::Revolution::Partial(turn) };
            let l = vec![(Point2::new(0.0, 0.5), 0.0), (Point2::new(slope.0, 0.5 + slope.1), 0.0), (Point2::new(0.0, 0.5 + slope.1), 0.0)];
            let body = st::at_rest(&st::revolved_about_y(l, rev, tol()), tol());
            let total = volume(&body);
            for i in 0..5 {
                let t = turn * (i as f64 + 0.5) / 5.0;
                let a = (slope.0 / slope.1 as f64).atan();
                let m = Vec3::new(a.cos() * t.cos(), -a.sin(), -a.cos() * t.sin());
                let round = Vec3::new(-t.sin(), 0.0, -t.cos());
                for tilt in [0.0, 1e-10, -1e-10, 1e-9, 1e-8, 1e-6, 1e-5, 3e-5, 1e-4, 2e-4, 1e-3, 1e-2] {
                  for way in 0..2 { for s in [1.0, -1.0] {
                    // way 0: about the ruling; way 1: into the cone, about the tangent round it
                    let rul = m.cross(round);
                    let n = if way == 0 { m + round * tilt } else { m + rul * tilt } * s;
                    let o = split(&body, Point3::new(0.0, 0.5, 0.0), n);
                    let said = match o { Out::Ok(r) => { let (x, y) = (vol(&r.above), vol(&r.below)); format!("ok {:.7} {:.7} sum {} {}", x / total, y / total, if (x + y - total).abs() < 1e-7 { "good" } else { "BAD" }, valid(&r)) } Out::Err(e) => format!("err {e}"), Out::Panic(p) => format!("PANIC {p}") };
                    println!("{name} turn {turn} at {i} tilt {tilt:e} way {way} s {s} | {said}");
                  } }
                }
            }
        }
    }
}
pub fn pose() {
    let l = [(0.0, 0.5), (1.5, 1.0), (1.0, 2.0), (0.5, 3.0), (0.0, 3.0)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let b = st::at_rest(&st::revolved_about_y(l, sweep::Revolution::Partial(5.5), tol()), tol());
    let n = Vec3::new(0.22360729047502068, -0.9486830657774173, 0.22360729047502068);
    let at = Point3::new(0.0, 0.5, 0.0);
    let plane = topo::test_support::split_plane(at, n, tol());
    let v = b.vertices().find(|(_, v)| (*b.get_point(v.point).unwrap() - at).norm() < 1e-9).unwrap().0;
    let (sides, _) = topo::vertex_sides(&b, &plane, tol()).unwrap();
    println!("{:?}", topo::classify_neighborhood(&b, &plane, &sides, v, Band::linear(tol()).unwrap()));
    let a = 3f64.atan();
    println!("n against tangent: {:e}, |n| {:e}", n.dot(Vec3::new(a.sin() * 0.5f64.sqrt(), a.cos(), a.sin() * 0.5f64.sqrt())), n.norm() - 1.0);
}
pub fn least() {
    let eps = tol().eps();
    // a 46-degree-ish corner at the hinge, all of it below the plane, one side 0.1 long and steep
    let shapes: [(&str, Vec<(f64, f64)>); 5] = [
        ("A", vec![(0.0, 0.0), (-98.0, -16.0), (-39.0, -87.0), (-0.02, -0.1)]),
        ("B", vec![(0.0, 0.0), (-20.0, -4.0), (-8.0, -18.0), (-0.02, -0.1)]),
        ("steep short side", vec![(0.0, 0.0), (0.04, -0.09), (50.0, -120.0), (94.0, -34.0)]),
        ("mirrored", vec![(0.0, 0.0), (-94.0, -34.0), (-50.0, -120.0), (-0.04, -0.09)]),
        ("no short side", vec![(0.0, 0.0), (50.0, -120.0), (94.0, -34.0)]),
    ];
    for (name, p) in &shapes {
        let body = crate::flat::slab(p).unwrap();
        for k in [0.0, 1.0, 3.0, 8.0, -3.0] { for s in [1.0, -1.0] {
            let (o, n) = (Point3::new(0.0, 0.0, 1.0), Vec3::new(0.0, k * eps, 1.0) * s);
            let want = crate::flat::over(p, 0.0, k * eps, 0.0);
            let said = match split(&body, o, n) { Out::Ok(r) => format!("ok above {:.3e} below-V {:.3e} (cut off, exact: {want:.3e}) {}", vol(&r.above), vol(&r.below) - crate::flat::area(p), valid(&r)), Out::Err(e) => format!("err {e}"), Out::Panic(e) => format!("PANIC {e}") };
            println!("{name}, tilt {k} eps, normal {s}: {said}");
            if k == 3.0 && s == 1.0 {
                let plane = topo::test_support::split_plane(o, n.normalize(), tol());
                let (sides, on) = topo::vertex_sides(&body, &plane, tol()).unwrap();
                for v in on { println!("    at {:?}: {:?}", body.get_point(body.get_vertex(v).unwrap().point).unwrap(), topo::classify_neighborhood(&body, &plane, &sides, v, Band::linear(tol()).unwrap()).map(|g| g.iter().map(|e| (if e.real { "edge" } else { "between" }, e.class)).collect::<Vec<_>>()).map_err(|e| short(format!("{e:?}")))); }
            }
        } }
    }
}
pub fn coplanar(seed: u64) {
    let mut r = Rng::new(seed); let d = crate::draws::draw(&mut r);
    let at = Point3::new(1.0, 1.0, 0.0);
    for v in d.body.vertices().filter(|(_, v)| (*d.body.get_point(v.point).unwrap() - at).norm() < 1e-9).map(|x| x.0) {
        for he in d.body.vertex_orbit(d.body.get_vertex(v).unwrap().emanating.unwrap()).unwrap() {
            let f = d.body.face_of_half_edge(d.body.mate(he).unwrap()).unwrap(); let end = d.body.get_half_edge(d.body.mate(he).unwrap()).unwrap().start;
            let s = match d.body.get_surface(d.body.get_face(f).unwrap().surface).unwrap() { geom::Surface::Plane { frame, .. } => format!("{:?}", frame.axis()), _ => "curved".into() };
            println!("{v:?} edge to {:?} face after it {f:?} {s}", d.body.get_point(d.body.get_vertex(end).unwrap().point).unwrap());
        }
    }
}
pub fn milli() {
    for deg in [30.0f64, 45.0, 60.0] {
        let a = deg.to_radians(); let h = 2.0; let rr = h * a.tan();
        let l = vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(rr, 0.0), 0.0), (Point2::new(0.0, h), 0.0)];
        let body = st::at_rest(&st::revolved_about_y(l, sweep::Revolution::Full, tol()), tol());
        for t in [0.0, 0.3, 2.0, std::f64::consts::PI] { for off in [1e-3, -1e-3] { for s in [1.0, -1.0] {
            let m = Vec3::new(a.cos() * t.cos(), a.sin(), -a.cos() * t.sin()); let round = Vec3::new(-f64::sin(t), 0.0, -f64::cos(t));
            let said = match split(&body, Point3::new(0.0, h, 0.0), (m + round * off) * s) { Out::Ok(r) => format!("ok {:.4e} {:.4e} {}", vol(&r.above), vol(&r.below), valid(&r)), Out::Err(e) => format!("err {e}"), Out::Panic(p) => p };
            println!("{deg} azimuth {t:.2} turned {off:e} normal {s}: {said}");
        } } }
    }
}
