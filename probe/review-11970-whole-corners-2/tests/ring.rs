//! Claim 8: a ring touched on its inner side (a wall that bends both ways) by a
//! brick's face tangent there, at the ring's own vertex; both orders.
#![allow(clippy::all)]
use geom_core::{Point2, Tol};
use std::fmt::Write as _;
use topo::BooleanResult;

fn lcg(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((*s >> 11) as f64) / ((1u64 << 53) as f64) }

#[test]
fn a_ring_touched_on_its_inner_side() {
    let tol = Tol::witness();
    let mut log = String::new();
    // a tube of radius 0.5 about the circle of radius 2 round y: two half circles
    let ring = || {
        let verts = vec![(Point2::new(1.5, 0.0), 1.0), (Point2::new(2.5, 0.0), 1.0)];
        let b = sweep::test_support::revolved_about_y(verts, sweep::Revolution::Full, tol);
        sweep::test_support::finished("ring", b, tol)
    };
    let in_ring = |q: [f64; 3]| { let r = (q[0] * q[0] + q[2] * q[2]).sqrt(); (r - 2.0).powi(2) + q[1] * q[1] < 0.25 };
    let r0 = ring();
    for (k, p) in r0.vertex_points() { writeln!(log, "ring vertex {k:?} {:?}", [p.x, p.y, p.z]).unwrap(); }
    let vol = |b: &topo::AtRestBody<f64>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume("p", b, tol).volume)).unwrap_or(f64::NAN);
    writeln!(log, "ring volume {:.6} (closed form {:.6})", vol(&r0), 2.0 * std::f64::consts::PI.powi(2) * 2.0 * 0.25).unwrap();
    // bricks whose +x face lies in the plane x = 1.5 + off, tangent at (1.5, 0, 0) where off is 0
    let bricks: Vec<(&str, [(f64, f64); 3])> = vec![
        ("about the point", [(0.9, 1.5), (-0.3, 0.4), (-0.35, 0.3)]),
        ("corner at the point", [(0.9, 1.5), (0.0, 0.4), (0.0, 0.3)]),
        ("edge through the point", [(0.9, 1.5), (-0.3, 0.4), (0.0, 0.3)]),
        ("edge through the point, other way", [(0.9, 1.5), (0.0, 0.4), (-0.35, 0.3)]),
        ("thin about the point", [(1.4, 1.5), (-0.05, 0.06), (-0.07, 0.05)]),
        ("from outside: about the outer point", [(2.5, 3.0), (-0.3, 0.4), (-0.35, 0.3)]),
    ];
    for (name, [x, y, z]) in bricks {
        for off in [0.0, 3e-10, -3e-10, 5e-9, 1e-4, -1e-4] {
            let x = if x.1 == 1.5 { (x.0, x.1 + off) } else { (x.0 + off, x.1) };
            let brick = || sweep::test_support::finished("brick", sweep::test_support::brick::<f64>(x, y, z, tol), tol);
            let in_brick = |q: [f64; 3]| q[0] > x.0 && q[0] < x.1 && q[1] > y.0 && q[1] < y.1 && q[2] > z.0 && q[2] < z.1;
            // the shared volume, Monte Carlo over the brick
            let mut s = 7u64;
            let n = 400_000;
            let bv = (x.1 - x.0) * (y.1 - y.0) * (z.1 - z.0);
            let hits = (0..n).filter(|_| { let q = [x.0 + (x.1 - x.0) * lcg(&mut s), y.0 + (y.1 - y.0) * lcg(&mut s), z.0 + (z.1 - z.0) * lcg(&mut s)]; in_brick(q) && in_ring(q) }).count();
            let shared = bv * hits as f64 / n as f64;
            let ringv = 2.0 * std::f64::consts::PI.powi(2) * 2.0 * 0.25;
            let ops: Vec<(&str, Box<dyn Fn() -> Result<BooleanResult<f64>, topo::BooleanError>>, f64)> = vec![
                ("ring ∪ brick", Box::new(|| topo::union(&ring(), &brick(), tol)), ringv + bv - shared),
                ("brick ∪ ring", Box::new(|| topo::union(&brick(), &ring(), tol)), ringv + bv - shared),
                ("ring ∖ brick", Box::new(|| topo::subtract(&ring(), &brick(), tol)), ringv - shared),
                ("brick ∖ ring", Box::new(|| topo::subtract(&brick(), &ring(), tol)), bv - shared),
                ("ring ∩ brick", Box::new(|| topo::intersect(&ring(), &brick(), tol)), shared),
                ("brick ∩ ring", Box::new(|| topo::intersect(&brick(), &ring(), tol)), shared),
            ];
            for (op, run, want) in ops {
                let label = format!("{name} off {off:e} {op}");
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run())) {
                    Err(_) => writeln!(log, "{label}: PANIC").unwrap(),
                    Ok(Err(e)) => writeln!(log, "{label}: ERR {}", format!("{e:?}").chars().take(110).filter(|c| !c.is_ascii_digit()).collect::<String>()).unwrap(),
                    Ok(Ok(BooleanResult::Body(b))) => { let v = vol(&b.body); let flag = if (v - want).abs() > 0.01 * want.max(bv) { " VOLBAD" } else { "" }; writeln!(log, "{label}: OK {v:.5} (want {want:.4}){flag}").unwrap() }
                    Ok(Ok(other)) => writeln!(log, "{label}: {} (want {want:.5})", format!("{other:?}").chars().take(40).collect::<String>()).unwrap(),
                }
            }
        }
    }
    let path = std::env::var("PROBE_OUT").unwrap_or_else(|_| "ring.out".into());
    std::fs::write(&path, &log).unwrap();
    println!("log at {path}");
}
