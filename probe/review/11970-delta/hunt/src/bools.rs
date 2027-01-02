//! Booleans of a wall that bends both ways against a plane tangent to it at a vertex.
use crate::common::*;
use geom_core::{Point2, Point3, Vec3};
use sweep::test_support as st;
use std::f64::consts::{PI, TAU};
pub fn run(from: u64, count: u64) {
    for seed in from..from + count {
        let mut r = Rng::new(seed);
        let (big, small) = (r.pick(&[2.0, 1.6, 3.0]), r.pick(&[1.0, 0.7]));
        let k = 2 + r.n(3);
        // a vertex on the inner equator, or off it by an angle
        let from_in = r.pick(&[0.0, 0.0, 0.0, 0.3, 0.8, 1.2]);
        let l: Vec<_> = (0..k).map(|i| { let t = PI + from_in + TAU * i as f64 / k as f64; (Point2::new(big + small * t.cos(), small * t.sin()), (TAU / k as f64 / 4.0).tan()) }).collect();
        let turn = r.pick(&[TAU, TAU, 1.5, PI, 4.0, 5.0]);
        let rev = if turn > 6.0 { sweep::Revolution::Full } else { sweep::Revolution::Partial(turn) };
        let Ok(ring) = std::panic::catch_unwind(|| st::at_rest(&st::revolved_about_y(l.clone(), rev, tol()), tol())) else { println!("{seed} noring"); continue };
        let t = PI + from_in;
        let at = Point3::new(big + small * t.cos(), small * t.sin(), 0.0);
        let tilt = r.pick(&[0.0, 0.0, 1e-10, 3e-10, 1e-9, 1e-8, 1e-7, 1e-4]);
        let ang = r.f() * TAU;
        let m0 = Vec3::new(t.cos(), t.sin(), 0.0);
        let (a, b) = (Vec3::new(-t.sin(), t.cos(), 0.0), Vec3::unit_z());
        let m = (m0 + (a * ang.cos() + b * ang.sin()) * tilt).normalize();
        // a plate with one face in the tangent plane through the vertex, on either side of it
        let side = if r.f() < 0.5 { 1.0 } else { -1.0 };
        let spin = r.pick(&[0.0, 0.4, 0.9]);
        let u = (a * f64::cos(spin) + b * f64::sin(spin)); let u = (u - m * u.dot(m)).normalize(); let w = m.cross(u);
        let (h, wd, off) = (r.pick(&[0.2, 0.5]), r.pick(&[0.3, 0.6]), r.pick(&[0.0, 0.1]));
        let poly = [(-wd + off, -h), (wd + off, -h), (wd + off, h), (-wd + off, h)];
        let map = move |x: f64, y: f64, z: f64| at + u * x + w * y + m * z;
        let Ok(plate) = std::panic::catch_unwind(|| { let mut body = topo::Body::<f64>::new();
            let zs = if side > 0.0 { (0.0, 0.4) } else { (-0.4, 0.0) };
            topo::test_support::prism_ops(&mut body, &poly, zs, map, topo::test_support::FaceGeometry::Certified, tol());
            topo::test_support::describe_as_intersections(&mut body, tol()); topo::test_support::finished("plate", body, tol()) }) else { println!("{seed} noplate"); continue };
        let (vr, vp) = (volume(&ring), volume(&plate));
        // the common volume, by points
        let n = 120000; let mut c = 0;
        let hal = |mut i: usize, b: usize| { let (mut f, mut x) = (1.0, 0.0); while i > 0 { f /= b as f64; x += f * (i % b) as f64; i /= b } x };
        for i in 1..=n { let (x, y, z) = (-wd + off + 2.0 * wd * hal(i, 2), -h + 2.0 * h * hal(i, 3), 0.4 * hal(i, 5) * side); let p = map(x, y, z);
            let phi = (-p.z).atan2(p.x).rem_euclid(TAU); if phi < turn && (p.x.hypot(p.z) - big).hypot(p.y) < small { c += 1 } }
        let common = vp * c as f64 / n as f64;
        for (name, op, want) in [("union", 0, vr + vp - common), ("a-b", 1, vr - common), ("b-a", 2, vp - common), ("meet", 3, common), ("meet2", 4, common)] {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op { 0 => topo::union(&ring, &plate, tol()), 1 => topo::subtract(&ring, &plate, tol()), 2 => topo::subtract(&plate, &ring, tol()), 3 => topo::intersect(&ring, &plate, tol()), _ => topo::intersect(&plate, &ring, tol()) }));
            let line = match got { Ok(Ok(topo::BooleanResult::Body(b))) => { let v = volume(&b.body); format!("ok {v:.5} want {want:.4} {}", if (v - want).abs() < 0.004 { "right" } else { "WRONG" }) }
                Ok(Ok(_)) => format!("empty want {want:.4} {}", if want < 0.003 { "right" } else { "WRONG" }), Ok(Err(e)) => format!("err {}", short(format!("{e:?}"))), Err(p) => format!("PANIC {}", panic_text(p).chars().take(120).collect::<String>()) };
            println!("{seed}.{name} R {big} r {small} k {k} in {from_in} turn {turn:.3} tilt {tilt:e} ang {ang:.2} side {side} spin {spin} | {line}");
        }
    }
}
