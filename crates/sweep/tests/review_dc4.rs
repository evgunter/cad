//! Round 4: an offset that carries a face through one whose carrier is a
//! spline, by public doors alone, so that it also builds on main. It never merges.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::all)]
use geom_core::{Band, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{extruded, finished, lofted_cylinder, sketch_from_axes};
use topo::{AtRestBody, Body, FaceKey, SolidContainment};

type V = [f64; 3];
fn tol() -> Tol { Tol::witness() }
fn vec(a: V) -> Vec3<f64> { Vec3::new(a[0], a[1], a[2]) }
fn add(a: V, b: V, t: f64) -> V { [a[0] + t * b[0], a[1] + t * b[1], a[2] + t * b[2]] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn unit(a: V) -> V { let n = dot(a, a).sqrt(); [a[0] / n, a[1] / n, a[2] / n] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn prism(pts: Vec<(f64, f64, f64)>, at: V, u: V, v: V, h: f64) -> Body<f64> {
    let pts = pts.into_iter().map(|(x, y, b)| (geom_core::Point2::new(x, y), b)).collect();
    let unit = |a: V| vec(a);
    extruded(sketch_from_axes(Point3::new(at[0], at[1], at[2]), unit(u), unit(v), tol()), vec![profile::test_support::bulge_loop(pts)], h, tol())
}
fn boxed(lo: V, hi: V) -> Body<f64> {
    prism(vec![(lo[0], lo[1], 0.0), (hi[0], lo[1], 0.0), (hi[0], hi[1], 0.0), (lo[0], hi[1], 0.0)], [0.0, 0.0, lo[2]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], hi[2] - lo[2])
}
fn rod(from: V, w: V, r: f64, h: f64) -> Body<f64> {
    let w = unit(w);
    let u = unit(if w[2].abs() > 0.9 { cross([1.0, 0.0, 0.0], w) } else { cross([0.0, 0.0, 1.0], w) });
    prism(vec![(-r, 0.0, 1.0), (r, 0.0, 1.0)], from, u, cross(w, u), h)
}
fn done(b: Body<f64>) -> AtRestBody<f64> { finished("a review's body", b, tol()) }
fn less(a: Body<f64>, b: Body<f64>) -> Body<f64> {
    let out = topo::subtract(&done(a), &done(b), tol()).unwrap();
    let b: &Body<f64> = &out.body().unwrap().body;
    b.clone()
}
/// A round hole of splines, radius 1, along x at y = z = 2, from -0.5 to 5.5.
fn splined() -> Body<f64> {
    let turn = geom_core::Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), core::f64::consts::FRAC_PI_2);
    let raw = topo::transform_rigid(&lofted_cylinder(6.0, tol()), &geom_core::test_support::rigid(&turn, tol())).unwrap();
    topo::transform_rigid(&raw, &geom_core::RigidMotion::translation(Vec3::new(-0.5, 2.0, 2.0)).unwrap()).unwrap()
}
fn on_plane(b: &Body<f64>, n: V, d: f64) -> Vec<FaceKey> {
    b.faces().filter(|&(f, _)| matches!(b.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if {
        let (o, a) = (frame.origin(), frame.axis());
        (a.x * n[0] + a.y * n[1] + a.z * n[2]).abs() > 1.0 - 1e-9 && (o.x * n[0] + o.y * n[1] + o.z * n[2] - d).abs() < 1e-9
    })).map(|(f, _)| f).collect()
}
fn judge(name: &str, moved: Body<f64>, out: &dyn Fn(V) -> f64, span: (V, V)) -> String {
    let Ok(done) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| done(moved))) else { return format!("{name}: SERVED, the finish refuses") };
    let b: &Body<f64> = &done;
    let (mut wrong, mut asked) = (0, 0);
    let k = 12;
    for i in 0..k * k * k {
        let f = |j: usize, a: usize| span.0[a] + (span.1[a] - span.0[a]) * ((j as f64 + 0.37) / k as f64);
        let q = [f(i % k, 0), f(i / k % k, 1), f(i / k / k, 2)];
        if out(q).abs() < 1e-3 { continue; }
        if let Ok(c) = topo::point_in_solid(b, Point3::new(q[0], q[1], q[2]), Band::linear(tol()).unwrap(), tol()) {
            asked += 1;
            if (c == SolidContainment::In) != (out(q) < 0.0) { wrong += 1; }
        }
    }
    format!("{name}: SERVED AND FINISHED, {wrong} of {asked} points wrong")
}
fn short(s: String) -> String { s.chars().take(90).collect() }

#[test]
#[ignore = "a review probe"]
fn through_a_spline() {
    let hole = |q: V| (q[1] - 2.0).hypot(q[2] - 2.0) - 1.0;
    let round = || rod([-0.5, 2.0, 2.0], [1.0, 0.0, 0.0], 1.0, 6.0);
    for (what, tool) in [("splines", splined()), ("a cylinder", round())] {
        // A pocket's floor sunk through the hole.
        let body = less(less(boxed([0.0; 3], [4.0; 3]), tool.clone()), rod([2.0, 2.0, 3.5], [0.0, 0.0, 1.0], 0.5, 2.0));
        let operand = done(body);
        let floor = on_plane(&operand, [0.0, 0.0, 1.0], 3.5);
        for down in [0.3, 0.7, 1.5, 2.5, 3.2] {
            let mut moved: Body<f64> = { let b: &Body<f64> = &operand; b.clone() };
            let name = format!("a pocket sunk {down} over {what}");
            println!("{}", match topo::replace_faces_offset(&mut moved, &floor, -down, tol(), WorkAllowance::ONE) {
                Err(e) => short(format!("{name}: {e:?}")),
                Ok(_) => judge(&name, moved, &|q| -hole(q).min(((q[0] - 2.0).hypot(q[1] - 2.0) - 0.5).max(3.5 - down - q[2])), ([1.0, 1.0, 0.1], [3.0, 3.0, 3.9])),
            });
        }
        // A leaning bore whose mouth comes over the hole's as their wall moves out.
        let (at, w) = ([3.7, 3.35 + 0.3 * 1.2, 2.0], unit([1.0, -1.2, 0.0]));
        let body = less(less(boxed([0.0; 3], [4.0, 5.0, 4.0]), tool.clone()), rod(at, w, 0.2, 6.0));
        let operand = done(body);
        let wall = on_plane(&operand, [1.0, 0.0, 0.0], 4.0);
        let bore = move |q: V| { let p = add(q, at, -1.0); let t = dot(p, w); add(p, w, -t).iter().map(|c| c * c).sum::<f64>().sqrt().max(0.2 - 0.2 - 1e9) - 0.2 + if t < 0.0 { 1e9 } else { 0.0 } };
        for d in [0.02, 0.3, 0.7, 0.9, 1.1, 1.3] {
            let mut moved: Body<f64> = { let b: &Body<f64> = &operand; b.clone() };
            let name = format!("a wall out by {d}, its bore over {what}");
            println!("{}", match topo::replace_faces_offset(&mut moved, &wall, d, tol(), WorkAllowance::ONE) {
                Err(e) => short(format!("{name}: {e:?}")),
                Ok(_) => judge(&name, moved, &|q| -hole(q).min(bore(q)).min(4.0 + d - q[0]), ([3.5, 1.0, 1.0], [4.0 + d + 0.1, 4.0, 3.0])),
            });
            let mut moved: Body<f64> = { let b: &Body<f64> = &operand; b.clone() };
            if wall.len() == 1 {
                println!("  by `replace_face_offset`: {}", match topo::replace_face_offset(&mut moved, wall[0], d, tol(), WorkAllowance::ONE) { Err(e) => short(format!("{e:?}")), Ok(_) => "Ok".into() });
            }
        }
    }
}
